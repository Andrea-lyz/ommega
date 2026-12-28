//! HTTP handlers for all relay endpoints.
//!
//! Mirrors `relay_server/apps/relay_api/views.py`. Two fulfilment modes:
//!   - physical (default): A-side creates a task, B-side polls & returns result
//!   - server_keybox:      A-side requests are intercepted and fulfilled locally

use axum::extract::{Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::auth::{AuthState, DeviceBinding, TokenCheck};
use crate::config::Config;
use crate::db::Db;
use crate::fulfill::Fulfill;
use crate::queue::{Completion, TaskStore, TaskWindow};

#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<Config>,
    pub auth: Arc<AuthState>,
    pub store: Arc<TaskStore>,
    pub fulfill: Arc<Fulfill>,
    pub db: Option<Arc<Db>>,
    pub geo: Option<Arc<crate::geo::Ip2Region>>,
}

fn token_from_headers(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("x-relay-token")
        .and_then(|v| v.to_str().ok())
        .or_else(|| headers.get("x-api-token").and_then(|v| v.to_str().ok()))
}

pub(crate) fn client_ip(headers: &HeaderMap) -> String {
    // Prefer X-Real-IP injected by the inject_client_ip middleware, which is the
    // actual TCP socket address. X-Forwarded-For is client-supplied and trivially
    // spoofable, so it must never take precedence — otherwise anyone can claim a
    // whitelisted IP and bypass the IP allow/deny filter. It is kept only as a
    // fallback for reverse-proxy deployments that do not propagate X-Real-IP.
    if let Some(v) = headers
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        return v;
    }
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

/// Package name inside the tag 709 value, for logs only. The AAID is DER and
/// the package is one OCTET STRING in it; the signature digest is binary and
/// gets filtered out. Undecodable input just yields an empty string.
fn aaid_package(b64: &str) -> String {
    use base64::Engine;
    let Ok(der) = base64::engine::general_purpose::STANDARD.decode(b64) else {
        return String::new();
    };
    let mut best = String::new();
    let mut cur = String::new();
    for b in der.iter().chain(std::iter::once(&0u8)) {
        if (0x20..0x7f).contains(b) {
            cur.push(*b as char);
            continue;
        }
        if cur.len() > best.len() && cur.contains('.') {
            best = std::mem::take(&mut cur);
        }
        cur.clear();
    }
    best
}

fn json_err(status: StatusCode, msg: &str) -> Response {
    (status, Json(json!({ "error": msg }))).into_response()
}

fn keymint_error_code(result: &Value) -> Option<i32> {
    result.get("error")?.as_str()?;
    let code = i32::try_from(result.get("keymint_error_code")?.as_i64()?).ok()?;
    (code < 0).then_some(code)
}

fn task_error_response(message: &str, code: Option<i32>) -> Response {
    let mut result = json!({ "error": message });
    if let Some(code) = code {
        result["keymint_error_code"] = json!(code);
    }
    (StatusCode::INTERNAL_SERVER_ERROR, Json(result)).into_response()
}

/// Presence is enough to forbid software fulfilment: malformed/partial native
/// expectations must not silently downgrade to the legacy keybox path. The
/// physical relay owns validation of these fields and its cached HAL revision.
fn has_native_version_request(body: &Value) -> bool {
    [
        "version_policy",
        "expected_version_tags",
        "expected_version_revision",
    ]
    .iter()
    .any(|field| {
        body.get(*field).is_some()
            || body
                .get("device_attest_context")
                .and_then(|context| context.get(*field))
                .is_some()
    })
}

fn auth_fail() -> Response {
    json_err(
        StatusCode::UNAUTHORIZED,
        "unauthorized: missing or invalid X-Relay-Token",
    )
}

/// A 4xx/5xx response carrying `Retry-After`, so a client can back off by the
/// server's own estimate instead of guessing (or hammering at a fixed 1s).
fn json_err_retry_after(status: StatusCode, msg: &str, retry_after_secs: u64) -> Response {
    let mut response = json_err(status, msg);
    if let Ok(value) = HeaderValue::from_str(&retry_after_secs.to_string()) {
        response.headers_mut().insert("retry-after", value);
    }
    response
}

/// Which rate-limit budget an endpoint draws from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RateClass {
    /// Relay work data plane: A attest/sign/decrypt/agree/profile and B
    /// result. Authenticated, device-driven, and the traffic the product
    /// exists to carry. Throttling it breaks attestation rather than
    /// protecting anything.
    Relay,
    /// B poll heartbeat. Authenticated liveness traffic with its own bucket
    /// and its own (default-disabled) budget, so idle polling can never spend
    /// the work budget above.
    Poll,
    /// Everything else reachable with a token (ping, status, registration).
    Standard,
}

/// Authenticate + rate-limit a request. Returns Ok(token) or an error response.
///
/// `role`: `Some("a")` for A-side endpoints, `Some("b")` for B-side, `None` for
/// role-agnostic endpoints (ping/health/admin status).
fn check_auth(
    state: &AppState,
    headers: &HeaderMap,
    role: Option<&str>,
) -> Result<String, Response> {
    check_auth_class(state, headers, role, RateClass::Standard)
}

fn check_auth_class(
    state: &AppState,
    headers: &HeaderMap,
    role: Option<&str>,
    class: RateClass,
) -> Result<String, Response> {
    let token = token_from_headers(headers).unwrap_or("").to_string();
    let ip = client_ip(headers);

    // IP allow/deny filter (A/B-side only; admin uses its own session auth).
    if !state.auth.ip_allowed(&ip) {
        return Err(json_err(
            StatusCode::FORBIDDEN,
            "access denied by IP filter",
        ));
    }

    // Authenticate first. Failed auth counts against the (much tighter)
    // invalid-request limit, keyed by client IP.
    match state.auth.check_token(Some(&token), role, &ip) {
        TokenCheck::Valid => {}
        // The token store is unreachable, so we do not know whether this
        // credential is good. Answering 401 would be a lie, and it would burn
        // the caller's failed-auth budget until the whole IP is blocked for an
        // hour over an outage it did not cause. Report 503 and let it retry.
        TokenCheck::Unavailable(reason) => {
            tracing::warn!("auth backend unavailable for ip={ip}: {reason}");
            return Err(json_err_retry_after(
                StatusCode::SERVICE_UNAVAILABLE,
                "token verification temporarily unavailable",
                5,
            ));
        }
        TokenCheck::Invalid => {
            if !state.auth.allow_invalid(&ip) {
                return Err(json_err_retry_after(
                    StatusCode::TOO_MANY_REQUESTS,
                    "too many invalid requests",
                    60,
                ));
            }
            return Err(auth_fail());
        }
    }

    // Valid auth: rate limit by token (or IP when no token).
    let rl_key = if token.is_empty() { ip } else { token.clone() };
    let allowed = match class {
        RateClass::Relay => state.auth.allow_relay(&rl_key),
        RateClass::Poll => state.auth.allow_poll(&rl_key),
        RateClass::Standard => state.auth.allow(&rl_key),
    };
    if !allowed {
        let retry_after = match class {
            RateClass::Relay => state.auth.retry_after_secs(&rl_key, true),
            RateClass::Poll => state.auth.retry_after_secs_poll(&rl_key),
            RateClass::Standard => state.auth.retry_after_secs(&rl_key, false),
        };
        return Err(json_err_retry_after(
            StatusCode::TOO_MANY_REQUESTS,
            "rate limit exceeded",
            retry_after,
        ));
    }
    Ok(token)
}

/// Reject a B request whose `device_id` is not bound to the calling token.
/// Run after `check_auth_class` with role `b`.
fn check_b_device(state: &AppState, headers: &HeaderMap, device_id: &str) -> Result<(), Response> {
    if device_id.is_empty() {
        return Err(json_err(StatusCode::BAD_REQUEST, "device_id required"));
    }
    match state
        .auth
        .check_device_binding(token_from_headers(headers), device_id)
    {
        DeviceBinding::Allowed => Ok(()),
        DeviceBinding::Denied => Err(json_err(
            StatusCode::FORBIDDEN,
            "token is not bound to this device_id",
        )),
        DeviceBinding::Unavailable(reason) => {
            tracing::warn!("device binding unavailable for device={device_id}: {reason}");
            Err(json_err_retry_after(
                StatusCode::SERVICE_UNAVAILABLE,
                "token verification temporarily unavailable",
                5,
            ))
        }
    }
}

// Leave headroom for the response before the A-side 30-second HTTP timeout.
const B_TASK_WAIT_LIMIT_SECS: u64 = 25;

/// (result wait, task window). B may claim the task only during the claim
/// window and must start executing it by the start deadline, so work B runs
/// can still be returned to A before the result deadline.
fn b_task_timeouts(task_type: &str, configured_secs: u64) -> (Duration, Option<TaskWindow>) {
    match task_type {
        "sign" | "delete" => (Duration::from_secs(configured_secs.min(10)), None),
        _ => {
            let result = Duration::from_secs(configured_secs.min(B_TASK_WAIT_LIMIT_SECS));
            let window = TaskWindow {
                claim: result - result / 5,
                start: result - result / 10,
                result,
            };
            (result, Some(window))
        }
    }
}

/// Physical-mode fulfilment: enqueue a task for the exact requested B device
/// and wait for the result. Device substitution is deliberately forbidden.
async fn try_b_device_layer(
    state: &AppState,
    task_type: &str,
    body: &Value,
    device_id: &str,
) -> Option<Value> {
    if !state.store.is_device_online(device_id).await {
        return Some(json!({ "error": format!("B-side device {device_id} is not online") }));
    }
    let request_id = body.get("request_id").and_then(Value::as_str);
    let (wait, window) = b_task_timeouts(task_type, state.cfg.wait_result_timeout_secs);
    let (task_id, deadlines) = state
        .store
        .create_task_with_deadline(task_type, body.clone(), device_id, request_id, window)
        .await;
    // A retry joins the existing task's deadlines, so its wait still ends at
    // the original result deadline even when B already claimed the work.
    let wait = deadlines
        .map_or(wait, |d| d.result.saturating_duration_since(Instant::now()));
    match state.store.wait_for_result(&task_id, wait).await {
        Some(mut result) => {
            if let Some(obj) = result.as_object_mut() {
                obj.insert("task_id".to_string(), json!(task_id));
            }
            Some(result)
        }
        None => {
            // Cancel only work that has not reached B. An assigned HAL call
            // must finish normally; timing out HTTP must never interrupt it.
            if matches!(task_type, "sign" | "delete") {
                state.store.cancel_pending_task(&task_id).await;
            }
            Some(json!({
                "error": "task timeout: no B-side result",
                "task_id": task_id,
            }))
        }
    }
}

/// An attest result without a usable cert chain is treated as a failure so the
/// next layer gets a chance instead of forwarding an empty chain to the A-side
/// (which would silently fall back locally).
fn attest_chain_empty(task_type: &str, v: &Value) -> bool {
    if task_type != "attest" {
        return false;
    }
    match v.get("cert_chain") {
        None => true,
        Some(Value::Array(a)) => a.is_empty(),
        Some(_) => true,
    }
}

fn result_shape_valid(task_type: &str, value: &Value) -> bool {
    match task_type {
        "profile" => {
            value
                .get("interface_version")
                .and_then(Value::as_i64)
                .is_some()
                && value
                    .get("interface_hash")
                    .and_then(Value::as_str)
                    .is_some()
                && value
                    .get("profile_version")
                    .and_then(Value::as_i64)
                    .is_some()
                && value
                    .get("hardware_version")
                    .and_then(Value::as_i64)
                    .is_some()
                && value
                    .get("security_level")
                    .and_then(Value::as_i64)
                    .is_some()
                && value
                    .get("has_strongbox")
                    .and_then(Value::as_bool)
                    .is_some()
                && value
                    .get("keymint_name")
                    .and_then(Value::as_str)
                    .is_some_and(|name| !name.trim().is_empty())
                && value
                    .get("keymint_author")
                    .and_then(Value::as_str)
                    .is_some_and(|author| author.is_empty() || !author.trim().is_empty())
        }
        "attest" => !attest_chain_empty(task_type, value),
        "sign" => value
            .get("signature")
            .or_else(|| value.get("data"))
            .and_then(Value::as_str)
            .is_some(),
        "decrypt" => value.get("data").and_then(Value::as_str).is_some(),
        "delete" => value.get("deleted").and_then(Value::as_bool).is_some(),
        "agree" => {
            use base64::Engine as _;
            value.get("error").is_none()
                && value
                    .get("data")
                    .and_then(Value::as_str)
                    .filter(|data| data.len() <= 88)
                    .and_then(|data| base64::engine::general_purpose::STANDARD.decode(data).ok())
                    .is_some_and(|data| matches!(data.len(), 28 | 32 | 48 | 66))
        }
        "import_wrapped_key" => {
            use base64::Engine as _;
            let cert_chain_ok = match value.get("cert_chain") {
                None => true,
                Some(Value::Array(items)) => items.iter().all(|item| {
                    item.as_str().is_some_and(|s| {
                        base64::engine::general_purpose::STANDARD.decode(s).is_ok()
                    })
                }),
                Some(_) => false,
            };
            value.get("error").is_none()
                && value
                    .get("alias")
                    .and_then(Value::as_str)
                    .is_some_and(|alias| !alias.trim().is_empty() && alias.len() <= 128)
                && value
                    .get("key_characteristics_cbor")
                    .and_then(Value::as_str)
                    .filter(|data| !data.is_empty())
                    .is_some_and(|data| {
                        base64::engine::general_purpose::STANDARD
                            .decode(data)
                            .is_ok_and(|decoded| !decoded.is_empty())
                    })
                && cert_chain_ok
        }
        "symmetric" => {
            use base64::Engine as _;
            value.get("error").is_none()
                && value
                    .get("data")
                    .and_then(Value::as_str)
                    .is_some_and(|data| {
                        base64::engine::general_purpose::STANDARD
                            .decode(data)
                            .is_ok()
                    })
        }
        _ => false,
    }
}

/// Layer ② — server keybox (stored identity) local fulfilment.
/// Synchronous version that takes &Fulfill directly, for use inside spawn_blocking.
fn try_keybox_layer_sync(
    fulfill: &crate::fulfill::Fulfill,
    task_type: &str,
    body: &Value,
    device_id: &str,
) -> Option<Value> {
    match task_type {
        "attest" => fulfill.try_handle_attest(device_id, body),
        "sign" => fulfill.try_handle_sign(device_id, body),
        "decrypt" => fulfill.try_handle_decrypt(device_id, body),
        "delete" => body
            .get("alias")
            .and_then(Value::as_str)
            .map(|alias| json!({ "deleted": fulfill.delete_session(alias) })),
        "agree" => Some(json!({
            "error": "server_keybox does not hold an EC agreement private key",
            "keymint_error_code": -100,
        })),
        "import_wrapped_key" => Some(json!({
            "error": "server_keybox does not support wrapped key import",
            "keymint_error_code": -100,
        })),
        "symmetric" => Some(json!({
            "error": "server_keybox does not support remote symmetric operations",
            "keymint_error_code": -100,
        })),
        _ => None,
    }
}

/// Shared logic for A-side task endpoints.
///
/// Each mode is strict: `physical` uses only the requested B device and
/// `server_keybox` uses only the stored identity. Transparently switching the
/// backend changes the key that owns an alias and breaks device continuity.
async fn run_a_side_task(state: &AppState, task_type: &str, body: &Value) -> Response {
    let device_id = body
        .get("device_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if device_id.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "device_id required");
    }
    if body
        .get("request_id")
        .and_then(Value::as_str)
        .is_some_and(|request_id| request_id.len() > 160)
    {
        return json_err(StatusCode::BAD_REQUEST, "request_id too long");
    }
    let ctx = body
        .get("device_attest_context")
        .cloned()
        .unwrap_or(Value::Null);
    let ctx_short = match &ctx {
        Value::Object(m) => {
            let mut s = String::new();
            for (k, v) in m {
                if k == "attestation_application_id" {
                    let pkg = v
                        .as_str()
                        .map(aaid_package)
                        .filter(|p| !p.is_empty())
                        .map(|p| format!(" pkg:{p}"))
                        .unwrap_or_default();
                    s.push_str(&format!(
                        "{k}=<appid-len:{}{pkg}> ",
                        v.as_str().map(|x| x.len()).unwrap_or(0)
                    ));
                } else if k == "certificate_subject" {
                    s.push_str(&format!(
                        "{k}=<b64-len:{}> ",
                        v.as_str().map(|x| x.len()).unwrap_or(0)
                    ));
                } else {
                    s.push_str(&format!("{k}={v} "));
                }
            }
            s
        }
        _ => format!("{ctx}"),
    };
    tracing::info!(
        "run_a_side_task: type={task_type} device={device_id} alias={} ctx=[{ctx_short}]",
        body.get("alias").and_then(|v| v.as_str()).unwrap_or("")
    );

    let serverbox = state.fulfill.is_enabled();

    // StrongBox follows the selected strict backend: in physical mode the B
    // device must provide it, otherwise the capability error is returned.
    let order: &[&str] = if task_type == "profile" {
        // The remote identity must describe the physical B-side HAL even when
        // the server-keybox fulfilment mode is enabled for attestation.
        &["b"]
    } else if serverbox {
        &["keybox"]
    } else {
        &["b"]
    };

    // Refuse before spawn_blocking, signing or queue dispatch. A software
    // identity cannot enforce the native relay's pre-HAL snapshot/revision
    // guard, even when its certificate could echo the requested version tags.
    // Profile still selects the physical B path above; no HAL query is added.
    if order.iter().any(|layer| *layer != "b") && has_native_version_request(body) {
        return task_error_response(
            "native version policy requires the physical B-side relay; server_keybox cannot enforce the pre-HAL version guard",
            Some(-100), // KeyMint UNIMPLEMENTED, not fabricated physical evidence.
        );
    }

    let mut last_error: Option<String> = None;
    let mut last_keymint_error_code = None;
    for &layer in order {
        let result = match layer {
            "b" => try_b_device_layer(state, task_type, body, &device_id).await,
            "keybox" => {
                let fulfill = state.fulfill.clone();
                let tt = task_type.to_string();
                let b = body.clone();
                let did = device_id.clone();
                match tokio::task::spawn_blocking(move || {
                    try_keybox_layer_sync(&fulfill, &tt, &b, &did)
                })
                .await
                {
                    Ok(v) => v,
                    Err(e) => Some(json!({ "error": format!("spawn_blocking join error: {e}") })),
                }
            }
            _ => None,
        };
        match result {
            Some(v) if v.get("error").is_none() && result_shape_valid(task_type, &v) => {
                tracing::info!(
                    "run_a_side_task: type={task_type} layer={layer} result_keys={:?} has_cert_chain={}",
                    v.as_object().map(|m| m.keys().cloned().collect::<Vec<String>>()),
                    v.get("cert_chain").is_some(),
                );
                return Json(v).into_response();
            }
            Some(v) => {
                last_keymint_error_code = keymint_error_code(&v);
                let msg = if v.get("error").is_none() && !result_shape_valid(task_type, &v) {
                    format!("invalid {task_type} result shape")
                } else {
                    v.get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown error")
                        .to_string()
                };
                let request_id = body
                    .get("request_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let task_id = v.get("task_id").and_then(Value::as_str).unwrap_or_default();
                tracing::info!(
                    event = "relay_task_failed",
                    task_type,
                    layer,
                    request_id,
                    task_id,
                    "run_a_side_task failed: {msg}"
                );
                last_error = Some(msg);
            }
            None => {
                last_keymint_error_code = None;
                tracing::info!("run_a_side_task: type={task_type} layer={layer} not applicable");
                last_error = Some(format!("layer {layer} produced no result"));
            }
        }
    }

    task_error_response(
        &format!(
            "all fulfilment layers failed for device {device_id}: {}",
            last_error.unwrap_or_else(|| "unknown".to_string())
        ),
        last_keymint_error_code,
    )
}

// ---------------------------------------------------------------------------
// Basic endpoints
// ---------------------------------------------------------------------------

pub async fn ping() -> &'static str {
    "pong"
}

pub async fn health(State(state): State<AppState>) -> Response {
    let counts = state.store.counts().await;
    let devices = state.store.get_connected_devices().await;
    // `machine_id` is deliberately omitted (same as the public status page):
    // health is unauthenticated and machine ids are not meant to be public.
    let device_list: Vec<Value> = devices
        .iter()
        .map(|d| {
            json!({
                "device_id": d.device_id,
                "last_seen_ms": d.last_seen_ms,
            })
        })
        .collect();
    Json(json!({
        "status": "ok",
        "mode": if state.fulfill.is_enabled() { "server_keybox" } else { "physical" },
        "tasks": {
            "pending": counts.pending,
            "assigned": counts.assigned,
            "completed": counts.completed,
            "failed": counts.failed,
        },
        "connected_devices": device_list,
        "server_time_ms": chrono::Utc::now().timestamp_millis(),
    }))
    .into_response()
}

pub async fn cert_chain_dump(State(state): State<AppState>, headers: HeaderMap) -> Response {
    // Diagnostic: dump stored server identity chain (admin diagnostic). Requires
    // a valid A/B token so the keybox identity is not exposed to unauthenticated
    // callers.
    if let Err(r) = check_auth(&state, &headers, None) {
        return r;
    }
    let Some(db) = state.db.clone() else {
        return json_err(StatusCode::NOT_FOUND, "no db");
    };
    let result = tokio::task::spawn_blocking(move || db.get_active_device_identity()).await;
    match result {
        Ok(Ok(Some(id))) => Json(json!({
            "device_id": id.device_id,
            "algorithm": id.algorithm,
            "active": id.active,
            "certificate_chain_pem": id.certificate_chain_pem,
        }))
        .into_response(),
        Ok(Ok(None)) => json_err(StatusCode::NOT_FOUND, "no active server identity"),
        Ok(Err(e)) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("db error: {e}")),
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("join error: {e}"),
        ),
    }
}

// ---------------------------------------------------------------------------
// A-side task endpoints
// ---------------------------------------------------------------------------

pub async fn attest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    run_a_side_task(&state, "attest", &body).await
}

pub async fn profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    run_a_side_task(&state, "profile", &body).await
}

pub async fn sign(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    run_a_side_task(&state, "sign", &body).await
}

pub async fn decrypt(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    run_a_side_task(&state, "decrypt", &body).await
}

pub async fn agree(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    run_a_side_task(&state, "agree", &body).await
}

pub async fn import_wrapped_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    run_a_side_task(&state, "import_wrapped_key", &body).await
}

pub async fn symmetric(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    run_a_side_task(&state, "symmetric", &body).await
}

/// A-side deleted a remote key: drop the persisted session for `alias`.
/// Served by the keybox layer in `server_keybox` mode and forwarded to the
/// named B device in `physical` mode; the task is idempotent (deleting a
/// missing alias reports `deleted: false`).
pub async fn delete_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    let alias = body.get("alias").and_then(Value::as_str).unwrap_or("");
    if alias.is_empty() || alias.len() > 128 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "alias required (non-empty, at most 128 bytes)",
        );
    }
    run_a_side_task(&state, "delete", &body).await
}

/// Forward SOTER to the explicitly named physical B device. Never substitute
/// another device or mint a server-side identity for an existing key slot.
pub async fn soter(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("a"), RateClass::Relay) {
        return r;
    }
    if !state.cfg.soter_enabled {
        return json_err(StatusCode::SERVICE_UNAVAILABLE, "remote SOTER is disabled");
    }
    if !body.is_object() {
        return json_err(StatusCode::BAD_REQUEST, "json object body required");
    }
    let device_id = body.get("device_id").and_then(Value::as_str).unwrap_or("");
    let op = body.get("op").and_then(Value::as_str).unwrap_or("");
    if device_id.is_empty() || op.is_empty() || op.len() > 64 {
        return json_err(StatusCode::BAD_REQUEST, "device_id and valid op required");
    }
    if !state
        .store
        .can_route_soter(device_id, matches!(op, "init_sign" | "finish_sign"))
        .await
    {
        return json_err(
            StatusCode::SERVICE_UNAVAILABLE,
            "named B device is offline or has not reported SOTER support for this operation",
        );
    }
    let task_id = state
        .store
        .create_task("soter", body.clone(), device_id, None)
        .await;
    let timeout = Duration::from_secs(state.cfg.soter_wait_result_timeout_secs);
    match state.store.wait_for_result(&task_id, timeout).await {
        Some(result) if result.is_object() && result.get("error").is_none() => {
            // Negative SOTER error_code values (including -26) belong to the
            // vendor TA and must reach A unchanged; they are not layer faults.
            Json(result).into_response()
        }
        Some(result) => json_err(
            StatusCode::SERVICE_UNAVAILABLE,
            result
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("invalid B-side SOTER result"),
        ),
        None => {
            let pending = state.store.cancel_pending_task(&task_id).await;
            json_err(
                StatusCode::GATEWAY_TIMEOUT,
                if pending {
                    "SOTER task timed out before B accepted it"
                } else {
                    "SOTER task timed out; B execution state is unknown"
                },
            )
        }
    }
}

// ---------------------------------------------------------------------------
// Client report (A-side diagnostics)
// ---------------------------------------------------------------------------

pub async fn client_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers, Some("a")) {
        return r;
    }
    let Some(db) = state.db.clone() else {
        return Json(json!({ "status": "ok", "stored": false })).into_response();
    };
    let row = crate::db::ClientReportRow {
        device_id: body
            .get("device_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        level: body
            .get("level")
            .and_then(Value::as_str)
            .unwrap_or("info")
            .to_string(),
        code: body
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        message: body
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        detail_json: body
            .get("detail")
            .map(|d| d.to_string())
            .unwrap_or_else(|| "{}".to_string()),
        client_ip: client_ip(&headers),
        user_agent: headers
            .get("user-agent")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    let result = tokio::task::spawn_blocking(move || db.insert_client_report(&row)).await;
    match result {
        Ok(Ok(())) => Json(json!({ "status": "ok" })).into_response(),
        Ok(Err(e)) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("db error: {e}")),
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("join error: {e}"),
        ),
    }
}

// ---------------------------------------------------------------------------
// B-side endpoints
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct PollQuery {
    pub device_id: String,
    pub machine_id: Option<String>,
    pub timeout: Option<u64>,
    pub caps: Option<String>,
    /// Relay version (module version). Missing on older relays.
    pub ver: Option<String>,
    /// Optional metadata remains text until validated, so a bad reading cannot
    /// reject an otherwise valid task poll. Older relays omit both fields.
    pub battery_percent: Option<String>,
    pub battery_charging: Option<String>,
}

pub async fn b_poll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<PollQuery>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("b"), RateClass::Poll) {
        return r;
    }
    if q.device_id.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "device_id required");
    }
    let machine_id = q.machine_id.unwrap_or_default();
    if machine_id.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "machine_id required");
    }
    if let Err(r) = check_b_device(&state, &headers, &q.device_id) {
        return r;
    }

    // Concurrency guard: reject if another machine is actively serving this device.
    if let Some(active) = state.store.get_active_machine_id(&q.device_id).await {
        if active != machine_id {
            return json_err(
                StatusCode::CONFLICT,
                "another machine is already serving this device",
            );
        }
    }

    let timeout_secs = q.timeout.unwrap_or(state.cfg.poll_timeout_secs);
    let timeout = Duration::from_secs(timeout_secs.min(120));

    match state
        .store
        .pop_for_b_with_metadata(
            &q.device_id,
            &machine_id,
            timeout,
            crate::queue::DeviceMetadata {
                caps: crate::queue::DeviceCaps::parse(q.caps.as_deref()),
                version: q.ver.as_deref(),
                battery: crate::queue::DeviceBattery::parse(
                    q.battery_percent.as_deref(),
                    q.battery_charging.as_deref(),
                ),
            },
        )
        .await
    {
        Some(task) => Json(json!({
            "task_id": task.task_id,
            "task_type": task.task_type,
            "payload": task.payload,
            "target_device_id": task.target_device_id,
            "start_within_ms": task.start_within_ms(),
        }))
        .into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}

pub async fn b_result(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth_class(&state, &headers, Some("b"), RateClass::Relay) {
        return r;
    }
    let task_id = body
        .get("task_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let result = body.get("result").cloned().unwrap_or(Value::Null);
    let device_id = body
        .get("device_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if task_id.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "task_id required");
    }
    if let Err(r) = check_b_device(&state, &headers, &device_id) {
        return r;
    }
    match state
        .store
        .complete_task(&task_id, result, &device_id)
        .await
    {
        Ok(Completion::Recorded) => Json(json!({ "status": "ok" })).into_response(),
        Ok(Completion::Duplicate) => {
            tracing::info!(event = "relay_result_duplicate", task_id, device_id);
            Json(json!({ "status": "ok", "duplicate": true })).into_response()
        }
        Err(error) if error == "task not found" => json_err(StatusCode::NOT_FOUND, &error),
        Err(error) => json_err(StatusCode::CONFLICT, &error),
    }
}

pub async fn b_upload_keybox_identity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers, Some("b")) {
        return r;
    }
    let fulfill = state.fulfill.clone();
    let b = body.clone();
    let device_id = body
        .get("device_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if let Err(r) = check_b_device(&state, &headers, &device_id) {
        return r;
    }
    let result = tokio::task::spawn_blocking(move || {
        fulfill.try_handle_b_upload_keybox_identity(&device_id, &b)
    })
    .await;
    match result {
        Ok(Some(v)) => {
            // Validation / parse failures are client errors: surface them as
            // 400 (with the specific reason) instead of a 200-with-error body.
            if let Some(err) = v.get("error").and_then(Value::as_str) {
                json_err(StatusCode::BAD_REQUEST, err)
            } else {
                Json(v).into_response()
            }
        }
        Ok(None) => json_err(
            StatusCode::BAD_REQUEST,
            "server_keybox mode required for identity upload",
        ),
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("join error: {e}"),
        ),
    }
}

pub async fn b_revoke_server_identity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers, Some("b")) {
        return r;
    }
    let Some(db) = state.db.clone() else {
        return json_err(StatusCode::NOT_FOUND, "no db");
    };
    let device_id = body
        .get("device_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if let Err(r) = check_b_device(&state, &headers, &device_id) {
        return r;
    }
    let result =
        tokio::task::spawn_blocking(move || db.set_device_identity_active(&device_id, false)).await;
    match result {
        Ok(Ok(())) => Json(json!({ "status": "ok" })).into_response(),
        Ok(Err(e)) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &format!("db error: {e}")),
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("join error: {e}"),
        ),
    }
}

pub async fn admin_cancel_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    // This is an admin operation: require a valid admin session (X-Relay-Session),
    // not just any A/B token.
    let sid = headers
        .get("x-relay-session")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    if !state.auth.check_session(&sid) {
        return json_err(
            StatusCode::UNAUTHORIZED,
            "unauthorized: missing or invalid session",
        );
    }
    let task_id = body
        .get("task_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if task_id.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "task_id required");
    }
    match state.store.cancel_task(&task_id).await {
        Ok(()) => Json(json!({ "status": "ok" })).into_response(),
        Err(_) => json_err(StatusCode::NOT_FOUND, "task not found"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn battery_query(query: &str) -> Query<PollQuery> {
        Query::try_from_uri(&query.parse().unwrap()).unwrap()
    }

    async fn battery_status(state: &AppState) -> Value {
        let response = crate::admin::public_status(State(state.clone())).await;
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let status: Value = serde_json::from_slice(&bytes).unwrap();
        status["online_b_devices"][0].clone()
    }

    #[tokio::test]
    async fn battery_poll_to_public_status_round_trip_is_typed_and_server_timestamped() {
        let state = soter_state(false);
        for (percent, charging) in [(0, false), (100, true)] {
            let before = chrono::Utc::now().timestamp_millis() as u64;
            let response = b_poll(
                State(state.clone()), agreement_headers(),
                battery_query(&format!("/api/b/poll/?device_id=synthetic-b&machine_id=mock&timeout=0&battery_percent={percent}&battery_charging={charging}")),
            ).await;
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            let device = battery_status(&state).await;
            assert_eq!(device["device_id"], "synthetic-b");
            assert_eq!(device["battery_percent"], percent);
            assert_eq!(device["battery_charging"], charging);
            let received = device["battery_updated_at_ms"].as_u64().unwrap();
            assert!(received >= before);
            assert!(received <= chrono::Utc::now().timestamp_millis() as u64);
            assert!(device.get("machine_id").is_none());
        }
    }

    #[tokio::test]
    async fn battery_invalid_and_legacy_polls_clear_unknowns_without_changing_task_shape() {
        let state = soter_state(false);
        let task_id = state
            .store
            .create_task("profile", json!({}), "synthetic-b", None)
            .await;
        let response = b_poll(
            State(state.clone()), agreement_headers(),
            battery_query("/api/b/poll/?device_id=synthetic-b&machine_id=mock&timeout=0&battery_percent=101&battery_charging=bogus"),
        ).await;
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let task: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            task,
            json!({
                "task_id": task_id, "task_type": "profile", "payload": {},
                "target_device_id": "synthetic-b", "start_within_ms": null
            })
        );
        let device = battery_status(&state).await;
        assert!(device["battery_percent"].is_null());
        assert!(device["battery_charging"].is_null());
        assert!(device["battery_updated_at_ms"].is_null());

        let response = b_poll(
            State(state.clone()), agreement_headers(),
            battery_query("/api/b/poll/?device_id=synthetic-b&machine_id=mock&timeout=0&battery_percent=bad&battery_charging=false"),
        ).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let device = battery_status(&state).await;
        assert!(device["battery_percent"].is_null());
        assert_eq!(device["battery_charging"], false);
        assert!(device["battery_updated_at_ms"].as_u64().is_some());

        let response = b_poll(
            State(state.clone()),
            agreement_headers(),
            battery_query("/api/b/poll/?device_id=synthetic-b&machine_id=mock&timeout=0"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let device = battery_status(&state).await;
        assert!(device["battery_percent"].is_null());
        assert!(device["battery_charging"].is_null());
        assert!(device["battery_updated_at_ms"].is_null());
    }

    #[tokio::test]
    async fn battery_unauthenticated_poll_cannot_update_device_metadata() {
        let state = soter_state(false);
        let response = b_poll(
            State(state.clone()), HeaderMap::new(),
            battery_query("/api/b/poll/?device_id=synthetic-b&timeout=0&battery_percent=88&battery_charging=true"),
        ).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(state.store.get_connected_devices().await.is_empty());
    }

    fn bound_b_state() -> AppState {
        let state = soter_state(false);
        state.auth.insert_test_token("card-b", "b", "bound-b");
        state
    }

    fn poll_query(device_id: &str, machine_id: &str) -> Query<PollQuery> {
        battery_query(&format!(
            "/api/b/poll/?device_id={device_id}&machine_id={machine_id}&timeout=0"
        ))
    }

    #[tokio::test]
    async fn a_b_token_can_only_poll_its_bound_device() {
        let state = bound_b_state();
        let task_id = state
            .store
            .create_task("profile", json!({}), "other-b", None)
            .await;
        let headers = headers_with_token("card-b");
        let denied = b_poll(
            State(state.clone()),
            headers.clone(),
            poll_query("other-b", "m1"),
        )
        .await;
        assert_eq!(denied.status(), StatusCode::FORBIDDEN);
        assert_eq!(state.store.counts().await.pending, 1);
        let ok = b_poll(State(state.clone()), headers, poll_query("bound-b", "m1")).await;
        assert_eq!(ok.status(), StatusCode::NO_CONTENT);
        assert!(!task_id.is_empty());
    }

    #[tokio::test]
    async fn a_poll_without_machine_id_is_rejected_and_cannot_steal_a_device() {
        let state = bound_b_state();
        let headers = headers_with_token("card-b");
        let missing = b_poll(
            State(state.clone()),
            headers.clone(),
            poll_query("bound-b", ""),
        )
        .await;
        assert_eq!(missing.status(), StatusCode::BAD_REQUEST);
        let first = b_poll(
            State(state.clone()),
            headers.clone(),
            poll_query("bound-b", "m1"),
        )
        .await;
        assert_eq!(first.status(), StatusCode::NO_CONTENT);
        let second = b_poll(State(state.clone()), headers, poll_query("bound-b", "m2")).await;
        assert_eq!(second.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn a_b_token_cannot_post_results_for_an_unbound_device() {
        let state = bound_b_state();
        let task_id = state
            .store
            .create_task("profile", json!({}), "other-b", None)
            .await;
        let body = json!({"task_id": task_id, "result": {"forged": true}, "device_id": "other-b"});
        let denied = b_result(
            State(state.clone()),
            headers_with_token("card-b"),
            Json(body),
        )
        .await;
        assert_eq!(denied.status(), StatusCode::FORBIDDEN);
        let missing = json!({"task_id": task_id, "result": {}});
        let denied = b_result(
            State(state.clone()),
            headers_with_token("card-b"),
            Json(missing),
        )
        .await;
        assert_eq!(denied.status(), StatusCode::BAD_REQUEST);
        assert_eq!(state.store.counts().await.pending, 1);
    }

    #[tokio::test]
    async fn a_b_token_cannot_upload_or_revoke_an_unbound_device_identity() {
        let mut state = bound_b_state();
        state.db = Some(Arc::new(Db::open_lazy(
            "mysql://ommega@127.0.0.1:1/unreachable",
        )));
        let body = json!({"device_id": "other-b"});
        let revoke = b_revoke_server_identity(
            State(state.clone()),
            headers_with_token("card-b"),
            Json(body.clone()),
        )
        .await;
        assert_eq!(revoke.status(), StatusCode::FORBIDDEN);
        let upload = b_upload_keybox_identity(
            State(state.clone()),
            headers_with_token("card-b"),
            Json(body),
        )
        .await;
        assert_eq!(upload.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn an_unbound_b_token_serves_no_device() {
        let state = soter_state(false);
        state.auth.insert_test_token("card-unbound", "b", "");
        let response = b_poll(
            State(state.clone()),
            headers_with_token("card-unbound"),
            poll_query("bound-b", "m1"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[test]
    fn aaid_package_extracts_the_package_name() {
        use base64::Engine as _;
        let mut der = vec![0x30, 0x0b, 0x04, 0x09];
        der.extend_from_slice(b"com.tencent.mm");
        let encoded = base64::engine::general_purpose::STANDARD.encode(&der);
        assert_eq!(aaid_package(&encoded), "com.tencent.mm");
        assert_eq!(aaid_package("not base64"), "");
    }

    #[test]
    fn b_task_timeouts_cap_all_tee_work_and_close_claims_early() {
        fn windowed(result_ms: u64, claim_ms: u64, start_ms: u64) -> (Duration, Option<TaskWindow>) {
            (
                Duration::from_millis(result_ms),
                Some(TaskWindow {
                    claim: Duration::from_millis(claim_ms),
                    start: Duration::from_millis(start_ms),
                    result: Duration::from_millis(result_ms),
                }),
            )
        }
        for task_type in ["attest", "profile", "decrypt", "agree"] {
            assert_eq!(
                b_task_timeouts(task_type, 120),
                windowed(25_000, 20_000, 22_500),
                "{task_type}"
            );
        }
        assert_eq!(b_task_timeouts("attest", 5), windowed(5_000, 4_000, 4_500));
        assert_eq!(b_task_timeouts("attest", 0), windowed(0, 0, 0));
        for task_type in ["sign", "delete"] {
            assert_eq!(
                b_task_timeouts(task_type, 120),
                (Duration::from_secs(10), None),
                "{task_type}"
            );
        }
    }

    #[tokio::test]
    async fn timed_out_signature_cancels_only_unassigned_work() {
        let mut state = soter_state(false);
        state.cfg = Arc::new(Config {
            wait_result_timeout_secs: 0,
            ..Config::default()
        });
        state
            .store
            .pop_for_b("synthetic-b", "mock", Duration::ZERO)
            .await;
        let response = try_b_device_layer(
            &state,
            "sign",
            &json!({"request_id":"pending-sign"}),
            "synthetic-b",
        )
        .await
        .unwrap();
        assert!(response.get("error").is_some());
        assert_eq!(state.store.counts().await.pending, 0);

        let mut state = soter_state(false);
        state.cfg = Arc::new(Config {
            wait_result_timeout_secs: 1,
            ..Config::default()
        });
        state
            .store
            .pop_for_b("synthetic-b", "mock", Duration::ZERO)
            .await;
        let body = json!({"request_id":"assigned-sign"});
        let worker = async {
            let task = state
                .store
                .pop_for_b("synthetic-b", "mock", Duration::from_secs(1))
                .await
                .unwrap();
            tokio::time::sleep(Duration::from_millis(1100)).await;
            assert_eq!(
                state.store.counts().await.assigned,
                1,
                "HTTP timeout must not cancel a claimed task"
            );
            state
                .store
                .complete_task(
                    &task.task_id,
                    json!({"signature":"synthetic"}),
                    "synthetic-b",
                )
                .await
                .unwrap();
        };
        let (response, ()) = tokio::join!(
            try_b_device_layer(&state, "sign", &body, "synthetic-b"),
            worker
        );
        assert!(response.unwrap().get("error").is_some());
        assert_eq!(state.store.counts().await.completed, 1);
    }

    #[tokio::test]
    async fn expired_attestation_is_not_dispatched_after_b_resumes_polling() {
        let mut state = soter_state(false);
        state.cfg = Arc::new(Config {
            wait_result_timeout_secs: 0,
            ..Config::default()
        });
        let device_id = "synthetic-b";
        state
            .store
            .pop_for_b(device_id, "mock", Duration::ZERO)
            .await;
        let body = json!({"request_id": "expired-attest"});
        let expired = try_b_device_layer(&state, "attest", &body, device_id)
            .await
            .unwrap();
        assert!(expired.get("error").is_some());
        assert!(state
            .store
            .pop_for_b(device_id, "mock", Duration::ZERO)
            .await
            .is_none());
        let retry = try_b_device_layer(&state, "attest", &body, device_id)
            .await
            .unwrap();
        assert_eq!(expired["task_id"], retry["task_id"]);
        assert_eq!(
            retry["error"],
            "task expired: B-side claim deadline exceeded"
        );
    }

    fn soter_state(enabled: bool) -> AppState {
        AppState {
            cfg: Arc::new(Config {
                soter_enabled: enabled,
                soter_wait_result_timeout_secs: 2,
                ..Config::default()
            }),
            auth: Arc::new(AuthState::new("synthetic-token".into(), 100, 60, true)),
            store: TaskStore::new(60, 60, 100, 60),
            fulfill: Fulfill::new(false, None),
            db: None,
            geo: None,
        }
    }

    #[tokio::test]
    async fn soter_is_disabled_by_default_and_preserves_vendor_minus_26() {
        let body = json!({"device_id": "synthetic-b", "op": "finish_sign", "session": 42});
        let disabled = soter_state(false);
        let denied = soter(
            State(disabled.clone()),
            agreement_headers(),
            Json(body.clone()),
        )
        .await;
        assert_eq!(denied.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(disabled.store.counts().await.pending, 0);

        let state = soter_state(true);
        state
            .store
            .pop_for_b_with_caps(
                "synthetic-b",
                "mock",
                Duration::ZERO,
                crate::queue::DeviceCaps::parse(Some("soter")),
            )
            .await;
        let worker = async {
            let task = state
                .store
                .pop_for_b_with_caps(
                    "synthetic-b",
                    "mock",
                    Duration::from_secs(1),
                    crate::queue::DeviceCaps::parse(Some("soter")),
                )
                .await
                .unwrap();
            assert_eq!(task.payload, body);
            state
                .store
                .complete_task(
                    &task.task_id,
                    json!({"op": "finish_sign", "error_code": -26, "data": ""}),
                    "synthetic-b",
                )
                .await
                .unwrap();
        };
        let (response, ()) = tokio::join!(
            soter(
                State(state.clone()),
                agreement_headers(),
                Json(body.clone())
            ),
            worker
        );
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(result["error_code"], -26);
    }

    fn agreement_state(server_keybox: bool) -> AppState {
        AppState {
            cfg: Arc::new(Config {
                wait_result_timeout_secs: 2,
                ..Config::default()
            }),
            auth: Arc::new(AuthState::new("synthetic-token".into(), 100, 60, true)),
            store: TaskStore::new(60, 60, 100, 60),
            fulfill: Fulfill::new(server_keybox, None),
            db: None,
            geo: None,
        }
    }

    fn agreement_headers() -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("x-relay-token", "synthetic-token".parse().unwrap());
        headers
    }

    #[tokio::test]
    async fn agreement_round_trip_uses_only_requested_b_and_keeps_hal_errors() {
        use base64::Engine as _;
        for result in [
            json!({"data": base64::engine::general_purpose::STANDARD.encode([0; 32])}),
            json!({"error": "wrong purpose", "keymint_error_code": -3}),
            json!({"error": "wrong curve", "keymint_error_code": -38}),
        ] {
            let state = agreement_state(false);
            state
                .store
                .pop_for_b("synthetic-b", "mock", Duration::ZERO)
                .await;
            let body = json!({"device_id": "synthetic-b", "alias": "key", "request_id": "agree-1", "peer_public_key": "synthetic-spki"});
            let worker = async {
                let task = state
                    .store
                    .pop_for_b("synthetic-b", "mock", Duration::from_secs(1))
                    .await
                    .unwrap();
                assert_eq!(task.task_type, "agree");
                assert_eq!(task.payload, body);
                state
                    .store
                    .complete_task(&task.task_id, result.clone(), "synthetic-b")
                    .await
                    .unwrap();
            };
            let (response, ()) = tokio::join!(
                agree(
                    State(state.clone()),
                    agreement_headers(),
                    Json(body.clone())
                ),
                worker
            );
            assert_eq!(
                response.status(),
                if result.get("error").is_some() {
                    StatusCode::INTERNAL_SERVER_ERROR
                } else {
                    StatusCode::OK
                }
            );
            let bytes = axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap();
            let response: Value = serde_json::from_slice(&bytes).unwrap();
            if let Some(code) = result.get("keymint_error_code") {
                assert_eq!(&response["keymint_error_code"], code);
            } else {
                assert_eq!(response["data"], result["data"]);
            }
            assert_eq!(state.store.counts().await.pending, 0);
        }
    }

    fn native_version_request() -> Value {
        json!({
            "device_id": "synthetic-b",
            "alias": "native-policy-contract",
            "request_id": "native-policy-contract",
            "device_attest_context": {
                "version_policy": "a-native-v1",
                "expected_version_tags": {
                    "os_version": 160000,
                    "os_patchlevel": 202611,
                    "vendor_patchlevel": 20261105,
                    "boot_patchlevel": 20261105,
                },
                "expected_version_revision": "synthetic-snapshot:1",
            },
        })
    }

    #[test]
    fn native_policy_presence_cannot_downgrade_partial_or_malformed_requests() {
        assert!(has_native_version_request(&native_version_request()));
        for field in [
            "version_policy",
            "expected_version_tags",
            "expected_version_revision",
        ] {
            for value in [Value::Null, json!(""), json!(42)] {
                let mut nested = json!({"device_attest_context": {}});
                nested["device_attest_context"][field] = value.clone();
                assert!(has_native_version_request(&nested));
                let mut misplaced = json!({});
                misplaced[field] = value;
                assert!(has_native_version_request(&misplaced));
            }
        }
        for legacy in [
            json!({}),
            json!({"device_attest_context": null}),
            json!({"device_attest_context": {"os_patch_level": 202611}}),
        ] {
            assert!(!has_native_version_request(&legacy));
        }
    }

    #[tokio::test]
    async fn server_keybox_rejects_native_policy_before_fulfilment_or_enqueue() {
        let state = agreement_state(true);
        let original = native_version_request();
        for task_type in ["attest", "sign", "decrypt", "agree"] {
            let response = run_a_side_task(&state, task_type, &original).await;
            assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
            let bytes = axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap();
            let result: Value = serde_json::from_slice(&bytes).unwrap();
            // This is the early gate's verdict, not a missing identity/session
            // or a software certificate rejected only after generation.
            assert_eq!(
                result,
                json!({
                    "error": "native version policy requires the physical B-side relay; server_keybox cannot enforce the pre-HAL version guard",
                    "keymint_error_code": -100,
                })
            );
            assert!(state.store.list_tasks(10).await.is_empty());
            assert_eq!(original, native_version_request());
        }
    }

    #[tokio::test]
    async fn legacy_keybox_request_keeps_its_original_missing_identity_verdict() {
        let state = agreement_state(true);
        let response = run_a_side_task(
            &state,
            "attest",
            &json!({
                "device_id": "synthetic-b",
                "device_attest_context": {"os_patch_level": 202611},
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            result["error"],
            "all fulfilment layers failed for device synthetic-b: server_keybox: no stored server identity for device synthetic-b (algorithm ec)"
        );
        assert!(result.get("keymint_error_code").is_none());
        assert!(state.store.list_tasks(10).await.is_empty());
    }

    #[tokio::test]
    async fn physical_native_request_is_queued_unchanged_without_added_evidence() {
        // Neither version expectations nor the profile endpoint add a Server
        // probe. Only the mock B worker supplies a result for the exact task.
        for (task_type, server_keybox, b_result) in [
            (
                "attest",
                false,
                json!({"cert_chain": ["synthetic-certificate"]}),
            ),
            (
                "profile",
                true,
                json!({
                    "interface_version": 4,
                    "interface_hash": "synthetic-interface",
                    "profile_version": 400,
                    "hardware_version": 400,
                    "security_level": 1,
                    "has_strongbox": false,
                    "keymint_name": "synthetic-keymint",
                    "keymint_author": "synthetic-author",
                }),
            ),
        ] {
            let state = agreement_state(server_keybox);
            state
                .store
                .pop_for_b("synthetic-b", "mock", Duration::ZERO)
                .await;
            let body = native_version_request();
            let worker = async {
                let task = state
                    .store
                    .pop_for_b("synthetic-b", "mock", Duration::from_secs(1))
                    .await
                    .unwrap();
                assert_eq!(task.task_type, task_type);
                assert_eq!(task.payload, body);
                assert_eq!(task.target_device_id, "synthetic-b");
                state
                    .store
                    .complete_task(&task.task_id, b_result.clone(), "synthetic-b")
                    .await
                    .unwrap();
            };
            let (response, ()) =
                tokio::join!(run_a_side_task(&state, task_type, &body), worker);
            assert_eq!(response.status(), StatusCode::OK);
            let bytes = axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap();
            let mut result: Value = serde_json::from_slice(&bytes).unwrap();
            assert!(result["task_id"].is_string());
            result.as_object_mut().unwrap().remove("task_id");
            assert_eq!(result, b_result, "Server must not invent native evidence");
            assert_eq!(state.store.counts().await.pending, 0);
            assert_eq!(state.store.counts().await.completed, 1);
        }
    }

    /// A relay state whose token store is unreachable: a MySQL outage, which is
    /// what the 503 path exists for.
    fn state_with_unreachable_db() -> AppState {
        let db = Arc::new(Db::open_lazy("mysql://ommega@127.0.0.1:1/unreachable"));
        AppState {
            cfg: Arc::new(Config {
                wait_result_timeout_secs: 2,
                ..Config::default()
            }),
            // No static token, so every credential has to be resolved in the DB.
            auth: Arc::new(AuthState::new(String::new(), 100, 60, true).with_db(Some(db.clone()))),
            store: TaskStore::new(60, 60, 100, 60),
            fulfill: Fulfill::new(false, Some(db.clone())),
            db: Some(db),
            geo: None,
        }
    }

    fn headers_with_token(token: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("x-relay-token", token.parse().unwrap());
        headers
    }

    #[test]
    fn an_unreachable_token_store_answers_503_and_spares_the_invalid_budget() {
        let state = state_with_unreachable_db();
        for attempt in 0..3 {
            let response =
                check_auth(&state, &headers_with_token("card-token"), Some("a")).unwrap_err();
            assert_eq!(
                response.status(),
                StatusCode::SERVICE_UNAVAILABLE,
                "attempt {attempt} should report an outage, not a verdict"
            );
            assert_eq!(
                response.headers().get("retry-after").unwrap(),
                "5",
                "clients need a backoff hint instead of a fixed 1s retry"
            );
        }
        // The failed-auth budget must be untouched. It exists to stop credential
        // probing; spending it on an outage is what escalated a brief MySQL blip
        // into an hour of "too many invalid requests" for the whole address.
        let budget = state.auth.invalid_rate_limit_requests;
        for spent in 0..budget {
            assert!(
                state.auth.allow_invalid("10.0.0.1"),
                "outage consumed the failed-auth budget after {spent} of {budget}"
            );
        }
    }

    #[test]
    fn a_genuinely_bad_token_still_answers_401_then_429() {
        let state = AppState {
            cfg: Arc::new(Config::default()),
            auth: Arc::new(AuthState::new("right".into(), 100, 60, true)),
            store: TaskStore::new(60, 60, 100, 60),
            fulfill: Fulfill::new(false, None),
            db: None,
            geo: None,
        };
        let response = check_auth(&state, &headers_with_token("wrong"), Some("a")).unwrap_err();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        // The failed-auth budget is 40 per address; exhaust it.
        let mut saw_throttle = false;
        for _ in 0..80 {
            let response = check_auth(&state, &headers_with_token("wrong"), Some("a")).unwrap_err();
            if response.status() == StatusCode::TOO_MANY_REQUESTS {
                assert!(response.headers().contains_key("retry-after"));
                saw_throttle = true;
                break;
            }
        }
        assert!(saw_throttle, "credential probing must still be throttled");
    }

    #[test]
    fn the_relay_data_plane_is_not_throttled_by_the_standard_budget() {
        let state = AppState {
            cfg: Arc::new(Config::default()),
            // One standard request per window, a generous relay budget.
            auth: Arc::new(AuthState::new("right".into(), 1, 60, true).with_relay_rate_limit(500)),
            store: TaskStore::new(60, 60, 100, 60),
            fulfill: Fulfill::new(false, None),
            db: None,
            geo: None,
        };
        let headers = headers_with_token("right");
        // A B device polls and posts results far more often than the standard
        // budget allows. Draining that budget must not stop the data plane,
        // because a throttled b/result silently discards a finished task.
        assert!(check_auth(&state, &headers, Some("a")).is_ok());
        assert!(check_auth(&state, &headers, Some("a")).is_err());
        for _ in 0..200 {
            assert!(
                check_auth_class(&state, &headers, Some("b"), RateClass::Relay).is_ok(),
                "relay traffic must draw on its own budget"
            );
        }
    }

    #[tokio::test]
    async fn agreement_keybox_and_auth_failure_never_enqueue_b_work() {
        let state = agreement_state(true);
        let body = json!({"device_id": "synthetic-b", "alias": "key", "peer_public_key": "synthetic-spki"});
        let denied = agree(State(state.clone()), HeaderMap::new(), Json(body.clone())).await;
        assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
        let response = agree(State(state.clone()), agreement_headers(), Json(body)).await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let response: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(response["keymint_error_code"], -100);
        assert!(state.store.list_tasks(10).await.is_empty());
    }

    #[tokio::test]
    async fn delete_session_rejects_missing_empty_or_overlong_alias() {
        let state = agreement_state(true);
        for body in [
            json!({"device_id": "synthetic-b"}),
            json!({"device_id": "synthetic-b", "alias": ""}),
            json!({"device_id": "synthetic-b", "alias": "x".repeat(129)}),
            json!({"device_id": "synthetic-b", "alias": 7}),
        ] {
            let response =
                delete_session(State(state.clone()), agreement_headers(), Json(body)).await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        }
        assert!(state.store.list_tasks(10).await.is_empty());
    }

    #[tokio::test]
    async fn delete_session_requires_auth() {
        let state = agreement_state(true);
        let body = json!({"device_id": "synthetic-b", "alias": "key"});
        let denied = delete_session(State(state), HeaderMap::new(), Json(body)).await;
        assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn delete_session_keybox_removes_session_and_is_idempotent() {
        let state = agreement_state(true);
        state.fulfill.insert_test_session("doomed-alias");
        let body = json!({"device_id": "synthetic-b", "alias": "doomed-alias"});
        let response = delete_session(
            State(state.clone()),
            agreement_headers(),
            Json(body.clone()),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(result["deleted"], true);
        // The stored session is gone; a repeat delete is a successful no-op.
        assert!(!state.fulfill.delete_session("doomed-alias"));
        let second = delete_session(State(state.clone()), agreement_headers(), Json(body)).await;
        assert_eq!(second.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(second.into_body(), 4096)
            .await
            .unwrap();
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(result["deleted"], false);
        assert!(state.store.list_tasks(10).await.is_empty());
    }

    #[test]
    fn delete_result_shape_requires_a_boolean_deleted() {
        assert!(result_shape_valid("delete", &json!({"deleted": true})));
        assert!(result_shape_valid("delete", &json!({"deleted": false})));
        for bad in [
            json!({}),
            json!({"deleted": "true"}),
            json!({"deleted": 1}),
            json!({"alias": "a"}),
        ] {
            assert!(!result_shape_valid("delete", &bad));
        }
    }

    #[tokio::test]
    async fn delete_session_physical_mode_forwards_to_named_b_device() {
        let state = agreement_state(false);
        state
            .store
            .pop_for_b("synthetic-b", "mock", Duration::ZERO)
            .await;
        let body = json!({
            "device_id": "synthetic-b",
            "alias": "doomed-alias",
            "request_id": "delete:doomed-alias",
        });
        let worker = async {
            let task = state
                .store
                .pop_for_b("synthetic-b", "mock", Duration::from_secs(1))
                .await
                .unwrap();
            assert_eq!(task.task_type, "delete");
            assert_eq!(task.payload, body);
            assert_eq!(task.target_device_id, "synthetic-b");
            state
                .store
                .complete_task(
                    &task.task_id,
                    json!({"deleted": true, "alias": "doomed-alias"}),
                    "synthetic-b",
                )
                .await
                .unwrap();
        };
        let (response, ()) = tokio::join!(
            delete_session(
                State(state.clone()),
                agreement_headers(),
                Json(body.clone())
            ),
            worker
        );
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(result["deleted"], true);
        assert!(result["task_id"].is_string());
        assert_eq!(state.store.counts().await.completed, 1);
    }

    #[tokio::test]
    async fn delete_session_physical_mode_reports_offline_b() {
        let state = agreement_state(false);
        let body = json!({"device_id": "synthetic-b", "alias": "doomed-alias"});
        let response = delete_session(State(state.clone()), agreement_headers(), Json(body)).await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(result["error"].as_str().unwrap().contains("not online"));
        assert!(state.store.list_tasks(10).await.is_empty());
    }

    #[tokio::test]
    async fn hal_failure_keeps_http_status_and_numeric_code() {
        let result = json!({ "error": "finish rejected", "keymint_error_code": -30 });
        let response = task_error_response("task failed", keymint_error_code(&result));
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            body,
            json!({ "error": "task failed", "keymint_error_code": -30 })
        );
    }

    #[test]
    fn legacy_and_malformed_results_have_no_numeric_hal_code() {
        for result in [
            json!({ "error": "legacy [km_error=-30]" }),
            json!({ "signature": "AQ==", "keymint_error_code": -30 }),
            json!({ "error": "bad", "keymint_error_code": 0 }),
            json!({ "error": "bad", "keymint_error_code": 1 }),
            json!({ "error": "bad", "keymint_error_code": "-30" }),
            json!({ "error": "bad", "keymint_error_code": -2147483649_i64 }),
        ] {
            assert!(keymint_error_code(&result).is_none());
        }
    }

    #[test]
    fn validates_remote_profile_result_shape() {
        assert!(result_shape_valid(
            "profile",
            &json!({
                "interface_version": 2,
                "interface_hash": "207c9f218b9b9e4e74ff5232eb16511eca9d7d2e",
                "profile_version": 200,
                "hardware_version": 400,
                "security_level": 1,
                "keymint_name": "Keymint HAL: 4",
                "keymint_author": "Qualcomm",
                "has_strongbox": false,
            })
        ));
        assert!(!result_shape_valid(
            "profile",
            &json!({ "hardware_version": 200 })
        ));

        for field in ["keymint_name", "keymint_author"] {
            let mut profile = json!({
                "interface_version": 2,
                "interface_hash": "207c9f218b9b9e4e74ff5232eb16511eca9d7d2e",
                "profile_version": 200,
                "hardware_version": 400,
                "security_level": 1,
                "keymint_name": "Keymint HAL: 4",
                "keymint_author": "Qualcomm",
                "has_strongbox": false,
            });
            profile.as_object_mut().unwrap().remove(field);
            assert!(!result_shape_valid("profile", &profile));
        }

        let mut profile = json!({
            "interface_version": 2,
            "interface_hash": "207c9f218b9b9e4e74ff5232eb16511eca9d7d2e",
            "profile_version": 200,
            "hardware_version": 400,
            "security_level": 1,
            "keymint_name": "Keymint HAL: 4",
            "keymint_author": "",
            "has_strongbox": false,
        });
        assert!(result_shape_valid("profile", &profile));

        profile["keymint_author"] = json!("   ");
        assert!(!result_shape_valid("profile", &profile));
        profile["keymint_author"] = Value::Null;
        assert!(!result_shape_valid("profile", &profile));
        profile["keymint_author"] = json!(42);
        assert!(!result_shape_valid("profile", &profile));
        profile["keymint_author"] = json!("");
        profile["keymint_name"] = json!("   ");
        assert!(!result_shape_valid("profile", &profile));
    }

    #[test]
    fn validates_agree_result_shape_without_confusing_errors_for_success() {
        use base64::Engine as _;
        for size in [28, 32, 48, 66] {
            assert!(result_shape_valid(
                "agree",
                &json!({
                    "data": base64::engine::general_purpose::STANDARD.encode(vec![0; size])
                })
            ));
        }
        for data in ["", "AQID", "?"] {
            assert!(!result_shape_valid("agree", &json!({"data": data})));
        }
        assert!(!result_shape_valid(
            "agree",
            &json!({
                "data": base64::engine::general_purpose::STANDARD.encode([0; 32]),
                "error": "failed", "keymint_error_code": -38
            })
        ));
        assert!(!result_shape_valid(
            "agree",
            &json!({ "signature": "AQID" })
        ));
        assert!(!result_shape_valid("agree", &json!({ "data": 7 })));
    }

    #[tokio::test]
    async fn import_wrapped_and_symmetric_round_trip_and_keybox_rejection() {
        use base64::Engine as _;
        let b64 = base64::engine::general_purpose::STANDARD;

        // physical round-trip for import_wrapped_key
        let state = agreement_state(false);
        state
            .store
            .pop_for_b("synthetic-b", "mock", Duration::ZERO)
            .await;
        let wrap_body = json!({"device_id": "synthetic-b", "wrapping_alias": "w", "imported_alias": "imp", "request_id": "wrap-1"});
        let wrap_result = json!({"alias": "imp", "key_characteristics_cbor": b64.encode([0x80u8]), "cert_chain": []});
        let worker = async {
            let task = state
                .store
                .pop_for_b("synthetic-b", "mock", Duration::from_secs(1))
                .await
                .unwrap();
            assert_eq!(task.task_type, "import_wrapped_key");
            state
                .store
                .complete_task(&task.task_id, wrap_result.clone(), "synthetic-b")
                .await
                .unwrap();
        };
        let (resp, ()) = tokio::join!(
            import_wrapped_key(
                State(state.clone()),
                agreement_headers(),
                Json(wrap_body.clone())
            ),
            worker
        );
        assert_eq!(resp.status(), StatusCode::OK);

        // physical round-trip for symmetric
        let sym_body = json!({"device_id": "synthetic-b", "alias": "imp", "purpose": 0, "request_id": "sym-1"});
        let sym_result = json!({"alias": "imp", "data": b64.encode([1u8, 2, 3])});
        let worker = async {
            let task = state
                .store
                .pop_for_b("synthetic-b", "mock", Duration::from_secs(1))
                .await
                .unwrap();
            assert_eq!(task.task_type, "symmetric");
            state
                .store
                .complete_task(&task.task_id, sym_result.clone(), "synthetic-b")
                .await
                .unwrap();
        };
        let (resp, ()) = tokio::join!(
            symmetric(
                State(state.clone()),
                agreement_headers(),
                Json(sym_body.clone())
            ),
            worker
        );
        assert_eq!(resp.status(), StatusCode::OK);

        // server_keybox rejects both with -100 without enqueuing B work
        let kb = agreement_state(true);
        let r1 = import_wrapped_key(State(kb.clone()), agreement_headers(), Json(wrap_body)).await;
        assert_eq!(r1.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let b1: Value =
            serde_json::from_slice(&axum::body::to_bytes(r1.into_body(), 4096).await.unwrap())
                .unwrap();
        assert_eq!(b1["keymint_error_code"], -100);
        let r2 = symmetric(State(kb.clone()), agreement_headers(), Json(sym_body)).await;
        assert_eq!(r2.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let b2: Value =
            serde_json::from_slice(&axum::body::to_bytes(r2.into_body(), 4096).await.unwrap())
                .unwrap();
        assert_eq!(b2["keymint_error_code"], -100);
        assert!(kb
            .store
            .pop_for_b("synthetic-b", "mock", Duration::ZERO)
            .await
            .is_none());

        // result_shape_valid negative cases
        assert!(!result_shape_valid(
            "import_wrapped_key",
            &json!({"alias": "", "key_characteristics_cbor": "gA=="})
        ));
        assert!(!result_shape_valid(
            "import_wrapped_key",
            &json!({"alias": "a", "key_characteristics_cbor": ""})
        ));
        assert!(!result_shape_valid(
            "import_wrapped_key",
            &json!({"alias": "a", "key_characteristics_cbor": "gA==", "cert_chain": ["?"]})
        ));
        assert!(!result_shape_valid("symmetric", &json!({"data": "?"})));
        assert!(result_shape_valid("symmetric", &json!({"data": ""})));
    }
}
