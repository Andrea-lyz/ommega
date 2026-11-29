//! Surgical VINTF device manifest and OEM permissions XML rewriters.
//!
//! Both rewriters parse into a lossless XML tree so unrelated `<hal>`,
//! `<feature>`, attributes, and text are preserved verbatim, then re-parse and
//! verify invariants before accepting any rewritten output.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use quick_xml::{
    events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event},
    Reader, Writer,
};

use super::{Config, DEVICE_ID_ATTESTATION_FEATURE, STRONGBOX_FEATURE};

const STRONGBOX_INSTANCE: &str = "strongbox";

/// HAL packages whose `strongbox` instance is pruned from device VINTF
/// manifests when StrongBox capability masking is enabled.
const CORE_STRONGBOX_HALS: &[&str] = &[
    "android.hardware.security.keymint",
    "android.hardware.security.rkp",
    "android.hardware.security.sharedsecret",
    "android.hardware.keymaster",
];

/// Security/credential HAL names that must NEVER be pruned or altered.
const PROTECTED_HAL_TOKENS: &[&str] = &[
    "weaver",
    "authsecret",
    "gatekeeper",
    "secure_element",
    "secureelement",
    "confirmationui",
    "nfc",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RewriteOutcome {
    Unchanged,
    Rewritten(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayKind {
    VintfDeviceManifest,
    OemPermissions,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayCandidate {
    pub kind: OverlayKind,
    /// Absolute device path without leading slash, e.g.
    /// `odm/etc/vintf/manifest/android.hardware.security.keymint3-service.strongbox.nxp.xml`.
    pub relative_path: PathBuf,
    pub rewritten_xml: String,
}

#[derive(Clone, Debug)]
struct XmlDocument {
    decl: Option<XmlDecl>,
    leading: Vec<XmlNode>,
    root: XmlElement,
    trailing: Vec<XmlNode>,
}

#[derive(Clone, Debug)]
struct XmlDecl {
    version: String,
    encoding: Option<String>,
    standalone: Option<String>,
}

#[derive(Clone, Debug)]
struct XmlElement {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<XmlNode>,
}

#[derive(Clone, Debug)]
enum XmlNode {
    Element(XmlElement),
    Text(String),
    CData(String),
    Comment(String),
    PI(String),
}

impl XmlElement {
    fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn text_content(&self) -> String {
        let mut out = String::new();
        for child in &self.children {
            match child {
                XmlNode::Text(t) | XmlNode::CData(t) => out.push_str(t),
                _ => {}
            }
        }
        out
    }

    fn first_child_text(&self, tag: &str) -> Option<String> {
        self.children.iter().find_map(|node| match node {
            XmlNode::Element(el) if el.name == tag => Some(el.text_content()),
            _ => None,
        })
    }

    fn has_element_children(&self) -> bool {
        self.children
            .iter()
            .any(|node| matches!(node, XmlNode::Element(_)))
    }
}

fn parse_xml_document(xml: &str) -> Result<XmlDocument> {
    let mut reader = Reader::from_str(xml);
    let mut decl: Option<XmlDecl> = None;
    let mut leading = Vec::new();
    let mut trailing = Vec::new();
    let mut stack: Vec<XmlElement> = Vec::new();
    let mut root: Option<XmlElement> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Decl(d)) => {
                let version = String::from_utf8(d.version()?.into_owned())
                    .context("invalid UTF-8 in XML declaration version")?;
                let encoding = match d.encoding() {
                    Some(enc) => Some(
                        String::from_utf8(enc?.into_owned())
                            .context("invalid UTF-8 in XML declaration encoding")?,
                    ),
                    None => None,
                };
                let standalone = match d.standalone() {
                    Some(st) => Some(
                        String::from_utf8(st?.into_owned())
                            .context("invalid UTF-8 in XML declaration standalone")?,
                    ),
                    None => None,
                };
                decl = Some(XmlDecl {
                    version,
                    encoding,
                    standalone,
                });
            }
            Ok(Event::Start(e)) => {
                let element = element_from_start(&e)?;
                stack.push(element);
            }
            Ok(Event::Empty(e)) => {
                let element = element_from_start(&e)?;
                push_completed_element(element, &mut stack, &mut root)?;
            }
            Ok(Event::End(e)) => {
                let end_name = String::from_utf8(e.name().as_ref().to_vec())
                    .context("invalid UTF-8 in XML end tag")?;
                let element = stack
                    .pop()
                    .ok_or_else(|| anyhow::anyhow!("unexpected XML end tag </{end_name}>"))?;
                if element.name != end_name {
                    bail!(
                        "mismatched XML closing tag: expected </{}>, got </{end_name}>",
                        element.name
                    );
                }
                push_completed_element(element, &mut stack, &mut root)?;
            }
            Ok(Event::Text(t)) => {
                let text = t
                    .decode()
                    .context("failed to decode XML text")?
                    .into_owned();
                push_node(
                    XmlNode::Text(text),
                    &mut stack,
                    &root,
                    &mut leading,
                    &mut trailing,
                );
            }
            Ok(Event::GeneralRef(r)) => {
                let resolved = match r.resolve_char_ref()? {
                    Some(ch) => ch.to_string(),
                    None => {
                        let name = String::from_utf8(r.as_ref().to_vec())
                            .context("invalid UTF-8 in XML entity ref")?;
                        match name.as_str() {
                            "lt" => "<".to_string(),
                            "gt" => ">".to_string(),
                            "amp" => "&".to_string(),
                            "apos" => "'".to_string(),
                            "quot" => "\"".to_string(),
                            other => bail!("unsupported XML entity reference &{other};"),
                        }
                    }
                };
                push_node(
                    XmlNode::Text(resolved),
                    &mut stack,
                    &root,
                    &mut leading,
                    &mut trailing,
                );
            }
            Ok(Event::CData(c)) => {
                let text = String::from_utf8(c.into_inner().into_owned())
                    .context("invalid UTF-8 in XML CDATA")?;
                push_node(
                    XmlNode::CData(text),
                    &mut stack,
                    &root,
                    &mut leading,
                    &mut trailing,
                );
            }
            Ok(Event::Comment(c)) => {
                let text = String::from_utf8(c.into_inner().into_owned())
                    .context("invalid UTF-8 in XML comment")?;
                push_node(
                    XmlNode::Comment(text),
                    &mut stack,
                    &root,
                    &mut leading,
                    &mut trailing,
                );
            }
            Ok(Event::PI(pi)) => {
                let text = String::from_utf8(pi.into_inner().into_owned())
                    .context("invalid UTF-8 in XML processing instruction")?;
                push_node(
                    XmlNode::PI(text),
                    &mut stack,
                    &root,
                    &mut leading,
                    &mut trailing,
                );
            }
            Ok(Event::DocType(_)) => {
                bail!("XML DOCTYPE is not supported in capability mask rewriter");
            }
            Ok(Event::Eof) => break,
            Err(error) => return Err(error).context("XML parse error"),
        }
    }

    if !stack.is_empty() {
        bail!("unclosed XML element <{}>", stack[0].name);
    }
    let root = root.ok_or_else(|| anyhow::anyhow!("XML document has no root element"))?;
    Ok(XmlDocument {
        decl,
        leading,
        root,
        trailing,
    })
}

fn element_from_start(start: &BytesStart<'_>) -> Result<XmlElement> {
    let name = String::from_utf8(start.name().as_ref().to_vec())
        .context("invalid UTF-8 in XML element name")?;
    let mut attrs = Vec::new();
    for attr in start.attributes() {
        let attr = attr.context("invalid XML attribute")?;
        let key = String::from_utf8(attr.key.as_ref().to_vec())
            .context("invalid UTF-8 in XML attribute key")?;
        let value = attr
            .normalized_value(quick_xml::XmlVersion::Explicit1_0)
            .context("failed to decode XML attribute value")?
            .into_owned();
        attrs.push((key, value));
    }
    Ok(XmlElement {
        name,
        attrs,
        children: Vec::new(),
    })
}

fn push_completed_element(
    element: XmlElement,
    stack: &mut [XmlElement],
    root: &mut Option<XmlElement>,
) -> Result<()> {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(XmlNode::Element(element));
    } else if root.is_none() {
        *root = Some(element);
    } else {
        bail!("XML document has multiple root elements");
    }
    Ok(())
}

fn push_node(
    node: XmlNode,
    stack: &mut [XmlElement],
    root: &Option<XmlElement>,
    leading: &mut Vec<XmlNode>,
    trailing: &mut Vec<XmlNode>,
) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else if root.is_none() {
        leading.push(node);
    } else {
        trailing.push(node);
    }
}

fn write_xml_document(doc: &XmlDocument) -> Result<String> {
    let mut writer = Writer::new(Cursor::new(Vec::new()));
    if let Some(decl) = &doc.decl {
        let bytes_decl = BytesDecl::new(
            &decl.version,
            decl.encoding.as_deref(),
            decl.standalone.as_deref(),
        );
        writer.write_event(Event::Decl(bytes_decl))?;
    }
    for node in &doc.leading {
        write_xml_node(&mut writer, node)?;
    }
    write_xml_element(&mut writer, &doc.root)?;
    for node in &doc.trailing {
        write_xml_node(&mut writer, node)?;
    }
    let bytes = writer.into_inner().into_inner();
    let mut text = String::from_utf8(bytes).context("serialized XML is not UTF-8")?;
    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

fn write_xml_node(writer: &mut Writer<Cursor<Vec<u8>>>, node: &XmlNode) -> Result<()> {
    match node {
        XmlNode::Element(el) => write_xml_element(writer, el),
        XmlNode::Text(t) => {
            writer.write_event(Event::Text(BytesText::new(t)))?;
            Ok(())
        }
        XmlNode::CData(c) => {
            writer.write_event(Event::CData(quick_xml::events::BytesCData::new(c)))?;
            Ok(())
        }
        XmlNode::Comment(c) => {
            writer.write_event(Event::Comment(BytesText::from_escaped(c)))?;
            Ok(())
        }
        XmlNode::PI(pi) => {
            writer.write_event(Event::PI(quick_xml::events::BytesPI::new(pi)))?;
            Ok(())
        }
    }
}

fn write_xml_element(writer: &mut Writer<Cursor<Vec<u8>>>, el: &XmlElement) -> Result<()> {
    let mut start = BytesStart::new(&el.name);
    for (k, v) in &el.attrs {
        start.push_attribute((k.as_str(), v.as_str()));
    }
    if el.children.is_empty() {
        writer.write_event(Event::Empty(start))?;
    } else {
        writer.write_event(Event::Start(start))?;
        for child in &el.children {
            write_xml_node(writer, child)?;
        }
        writer.write_event(Event::End(BytesEnd::new(&el.name)))?;
    }
    Ok(())
}

/// Drop an element and any whitespace-only text immediately preceding it so
/// edited XML does not accumulate orphan blank lines.
fn retain_elements_clean<F>(children: &mut Vec<XmlNode>, mut keep_element: F) -> usize
where
    F: FnMut(&mut XmlElement) -> bool,
{
    let mut removed = 0usize;
    let mut out: Vec<XmlNode> = Vec::with_capacity(children.len());
    for node in children.drain(..) {
        match node {
            XmlNode::Element(mut el) => {
                if keep_element(&mut el) {
                    out.push(XmlNode::Element(el));
                } else {
                    removed += 1;
                    if let Some(XmlNode::Text(prev)) = out.last() {
                        if prev.chars().all(char::is_whitespace) {
                            out.pop();
                        }
                    }
                }
            }
            other => out.push(other),
        }
    }
    *children = out;
    removed
}

pub fn is_strongbox_prunable_hal(hal_name: &str) -> bool {
    let name = hal_name.trim();
    if name.is_empty() {
        return false;
    }
    if CORE_STRONGBOX_HALS.contains(&name) {
        return true;
    }
    let lower = name.to_ascii_lowercase();
    if PROTECTED_HAL_TOKENS.iter().any(|tok| lower.contains(tok)) {
        return false;
    }
    !lower.starts_with("android.hardware.")
        && (lower.contains("keymint") || lower.contains("keymaster"))
}

fn fqname_instance(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    let (head, instance) = trimmed.split_once('/')?;
    if head.trim().is_empty() || instance.contains('/') {
        return None;
    }
    let instance = instance.trim();
    (!instance.is_empty()).then_some(instance)
}

#[derive(Debug, Default, PartialEq, Eq)]
struct VintfSafetySnapshot {
    /// Non-prunable HAL blocks: hal_name -> count of blocks.
    other_hals: BTreeMap<String, usize>,
    /// Preserved non-strongbox instances inside prunable HALs: (hal_name, instance).
    preserved_instances: BTreeSet<(String, String)>,
    /// Remaining strongbox instances inside prunable HALs.
    strongbox_instances: BTreeSet<String>,
}

fn extract_vintf_safety_snapshot(doc: &XmlDocument) -> Result<VintfSafetySnapshot> {
    if doc.root.name != "manifest" || doc.root.attr("type").map(str::trim) != Some("device") {
        bail!("rewritten VINTF file is not a device manifest");
    }
    let mut snapshot = VintfSafetySnapshot::default();
    for node in &doc.root.children {
        let XmlNode::Element(hal) = node else {
            continue;
        };
        if hal.name != "hal" {
            continue;
        }
        let hal_name = hal
            .first_child_text("name")
            .unwrap_or_default()
            .trim()
            .to_string();
        if !is_strongbox_prunable_hal(&hal_name) {
            *snapshot.other_hals.entry(hal_name).or_default() += 1;
            continue;
        }
        for child in &hal.children {
            let XmlNode::Element(sub) = child else {
                continue;
            };
            match sub.name.as_str() {
                "fqname" => {
                    if let Some(inst) = fqname_instance(&sub.text_content()) {
                        if inst == STRONGBOX_INSTANCE {
                            snapshot.strongbox_instances.insert(hal_name.clone());
                        } else {
                            snapshot
                                .preserved_instances
                                .insert((hal_name.clone(), inst.to_string()));
                        }
                    }
                }
                "interface" => {
                    for iface_child in &sub.children {
                        if let XmlNode::Element(inst_el) = iface_child {
                            if inst_el.name == "instance" {
                                let inst = inst_el.text_content().trim().to_string();
                                if inst == STRONGBOX_INSTANCE {
                                    snapshot.strongbox_instances.insert(hal_name.clone());
                                } else if !inst.is_empty() {
                                    snapshot
                                        .preserved_instances
                                        .insert((hal_name.clone(), inst));
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    Ok(snapshot)
}

/// Remove StrongBox HAL instances from a VINTF device manifest XML while
/// leaving every TEE (`default`) and unrelated HAL entry intact.
///
/// Compatibility matrices and framework manifests are returned as `Unchanged`.
pub fn rewrite_vintf_device_manifest(xml: &str) -> Result<RewriteOutcome> {
    let mut doc = parse_xml_document(xml)?;
    if doc.root.name != "manifest" || doc.root.attr("type").map(str::trim) != Some("device") {
        return Ok(RewriteOutcome::Unchanged);
    }

    let before_snapshot = extract_vintf_safety_snapshot(&doc)?;
    let mut total_pruned = 0usize;
    let mut emptied_override = false;

    retain_elements_clean(&mut doc.root.children, |hal| {
        if hal.name != "hal" {
            return true;
        }
        let hal_name = hal
            .first_child_text("name")
            .unwrap_or_default()
            .trim()
            .to_string();
        if !is_strongbox_prunable_hal(&hal_name) {
            return true;
        }

        let is_override = hal.attr("override").map(str::trim) == Some("true");
        let mut interface_pruned = 0usize;
        let removed_direct =
            retain_elements_clean(&mut hal.children, |child| match child.name.as_str() {
                "fqname" => fqname_instance(&child.text_content()) != Some(STRONGBOX_INSTANCE),
                "interface" => {
                    let had_instances = child
                        .children
                        .iter()
                        .any(|n| matches!(n, XmlNode::Element(el) if el.name == "instance"));
                    let removed_here = retain_elements_clean(&mut child.children, |sub| {
                        !(sub.name == "instance" && sub.text_content().trim() == STRONGBOX_INSTANCE)
                    });
                    interface_pruned += removed_here;
                    if had_instances && removed_here > 0 {
                        child
                            .children
                            .iter()
                            .any(|n| matches!(n, XmlNode::Element(el) if el.name == "instance"))
                    } else {
                        true
                    }
                }
                _ => true,
            });
        let hal_pruned = removed_direct + interface_pruned;

        total_pruned += hal_pruned;
        if hal_pruned == 0 {
            return true;
        }

        let has_remaining_decl = hal.children.iter().any(|node| {
            matches!(
                node,
                XmlNode::Element(el) if el.name == "fqname" || el.name == "interface"
            )
        });
        if !has_remaining_decl && is_override {
            // libvintf treats an instance-less `override="true"` HAL as a
            // disabled HAL that removes every same-name HAL from the merged
            // manifest. Neither keeping nor dropping it preserves the merge.
            emptied_override = true;
        }
        has_remaining_decl
    });

    if emptied_override {
        bail!("pruning would leave an instance-less override HAL; keeping the original manifest");
    }
    if total_pruned == 0 {
        return Ok(RewriteOutcome::Unchanged);
    }

    let rewritten = if !doc.root.has_element_children() {
        // Emit canonical empty device manifest (AOSP manifest.empty.xml format)
        // preserving the original root attributes (version, type="device", etc.).
        doc.root.children.clear();
        doc.leading
            .retain(|n| !matches!(n, XmlNode::Text(t) if t.trim().is_empty()));
        doc.trailing.clear();
        write_xml_document(&doc)?
    } else {
        write_xml_document(&doc)?
    };

    // Fail-closed verification: re-parse and assert every protected & default
    // entry survived intact and no prunable StrongBox instance remains.
    let reparsed = parse_xml_document(&rewritten)
        .context("rewritten VINTF manifest failed XML round-trip verification")?;
    let after_snapshot = extract_vintf_safety_snapshot(&reparsed)?;
    if after_snapshot.other_hals != before_snapshot.other_hals {
        bail!("VINTF rewrite safety check failed: unrelated HAL count changed");
    }
    if after_snapshot.preserved_instances != before_snapshot.preserved_instances {
        bail!("VINTF rewrite safety check failed: non-StrongBox KeyMint/SharedSecret instance changed");
    }
    if !after_snapshot.strongbox_instances.is_empty() {
        bail!("VINTF rewrite safety check failed: StrongBox instance still present after pruning");
    }

    Ok(RewriteOutcome::Rewritten(rewritten))
}

#[derive(Debug, Default, PartialEq, Eq)]
struct PermissionsSafetySnapshot {
    preserved_features: BTreeSet<String>,
    masked_features: BTreeSet<String>,
    other_elements: BTreeMap<String, usize>,
}

fn extract_permissions_snapshot(
    doc: &XmlDocument,
    masked: &[&str],
) -> Result<PermissionsSafetySnapshot> {
    if doc.root.name != "permissions" {
        bail!("rewritten permissions XML root is not <permissions>");
    }
    let mut snapshot = PermissionsSafetySnapshot::default();
    for node in &doc.root.children {
        let XmlNode::Element(el) = node else {
            continue;
        };
        if el.name == "feature" {
            let name = el.attr("name").unwrap_or_default().trim();
            if masked.contains(&name) {
                snapshot.masked_features.insert(name.to_string());
            } else {
                snapshot.preserved_features.insert(name.to_string());
            }
        } else {
            *snapshot.other_elements.entry(el.name.clone()).or_default() += 1;
        }
    }
    Ok(snapshot)
}

/// Remove masked `<feature>` declarations from an OEM `/vendor/etc/permissions`
/// or `/odm/etc/permissions` XML while preserving every other element.
pub fn rewrite_permissions_xml(xml: &str, config: Config) -> Result<RewriteOutcome> {
    let mut masked = Vec::new();
    if config.strongbox {
        masked.push(STRONGBOX_FEATURE);
    }
    if config.device_id_attestation {
        masked.push(DEVICE_ID_ATTESTATION_FEATURE);
    }
    if masked.is_empty() {
        return Ok(RewriteOutcome::Unchanged);
    }

    let mut doc = parse_xml_document(xml)?;
    if doc.root.name != "permissions" {
        return Ok(RewriteOutcome::Unchanged);
    }

    let before = extract_permissions_snapshot(&doc, &masked)?;
    let removed = retain_elements_clean(&mut doc.root.children, |el| {
        if el.name != "feature" {
            return true;
        }
        let Some(name) = el.attr("name").map(str::trim) else {
            return true;
        };
        !masked.contains(&name)
    });

    if removed == 0 {
        return Ok(RewriteOutcome::Unchanged);
    }

    if !doc.root.has_element_children() {
        doc.root.children.clear();
        doc.trailing.clear();
    }
    let rewritten = write_xml_document(&doc)?;

    let reparsed = parse_xml_document(&rewritten)
        .context("rewritten permissions XML failed round-trip verification")?;
    let after = extract_permissions_snapshot(&reparsed, &masked)?;
    if after.preserved_features != before.preserved_features
        || after.other_elements != before.other_elements
    {
        bail!("permissions rewrite safety check failed: unrelated elements changed");
    }
    if !after.masked_features.is_empty() {
        bail!("permissions rewrite safety check failed: masked feature still present");
    }

    Ok(RewriteOutcome::Rewritten(rewritten))
}

fn is_xml_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("xml"))
}

fn is_compatibility_matrix(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_ascii_lowercase().contains("compatibility_matrix"))
}

fn collect_xml_files_in_dir(dir: &Path, predicate: impl Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| is_xml_file(p) && predicate(p))
        .collect();
    paths.sort();
    out.extend(paths);
}

/// Discover all `/vendor` and `/odm` VINTF device manifests and OEM permissions
/// XML files that need module overlays for `config`.
pub fn discover_overlay_candidates(root: &Path, config: Config) -> Vec<OverlayCandidate> {
    let mut candidates = Vec::new();
    let mut seen_rel = BTreeSet::new();

    if config.strongbox {
        let mut vintf_files = Vec::new();
        for base in ["vendor/etc/vintf", "odm/etc/vintf", "odm/etc"] {
            let dir = root.join(base);
            collect_xml_files_in_dir(
                &dir,
                |p| {
                    !is_compatibility_matrix(p)
                        && p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.starts_with("manifest"))
                },
                &mut vintf_files,
            );
        }
        for frag_dir in ["vendor/etc/vintf/manifest", "odm/etc/vintf/manifest"] {
            collect_xml_files_in_dir(
                &root.join(frag_dir),
                |p| !is_compatibility_matrix(p),
                &mut vintf_files,
            );
        }

        for path in vintf_files {
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            if !seen_rel.insert(rel.to_path_buf()) {
                continue;
            }
            let Ok(xml) = fs::read_to_string(&path) else {
                continue;
            };
            if !xml.to_ascii_lowercase().contains(STRONGBOX_INSTANCE) {
                continue;
            }
            match rewrite_vintf_device_manifest(&xml) {
                Ok(RewriteOutcome::Rewritten(rewritten_xml)) => {
                    candidates.push(OverlayCandidate {
                        kind: OverlayKind::VintfDeviceManifest,
                        relative_path: rel.to_path_buf(),
                        rewritten_xml,
                    });
                }
                Ok(RewriteOutcome::Unchanged) => {}
                Err(error) => {
                    log::warn!(
                        "skipping VINTF manifest {} due to rewrite safety check: {error:#}",
                        path.display()
                    );
                }
            }
        }
    }

    if config.strongbox || config.device_id_attestation {
        let mut perm_files = Vec::new();
        for perm_dir in ["vendor/etc/permissions", "odm/etc/permissions"] {
            collect_xml_files_in_dir(&root.join(perm_dir), |_| true, &mut perm_files);
        }
        for path in perm_files {
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            if !seen_rel.insert(rel.to_path_buf()) {
                continue;
            }
            let Ok(xml) = fs::read_to_string(&path) else {
                continue;
            };
            let maybe_match = (config.strongbox && xml.contains(STRONGBOX_FEATURE))
                || (config.device_id_attestation && xml.contains(DEVICE_ID_ATTESTATION_FEATURE));
            if !maybe_match {
                continue;
            }
            match rewrite_permissions_xml(&xml, config) {
                Ok(RewriteOutcome::Rewritten(rewritten_xml)) => {
                    candidates.push(OverlayCandidate {
                        kind: OverlayKind::OemPermissions,
                        relative_path: rel.to_path_buf(),
                        rewritten_xml,
                    });
                }
                Ok(RewriteOutcome::Unchanged) => {}
                Err(error) => {
                    log::warn!(
                        "skipping permissions XML {} due to rewrite safety check: {error:#}",
                        path.display()
                    );
                }
            }
        }
    }

    candidates
}

/// Inspect live `/vendor` and `/odm` device manifests under `root` to report
/// whether any prunable StrongBox VINTF declaration is still visible on disk.
pub fn scan_visible_strongbox_vintf(root: &Path) -> Vec<String> {
    let mut hits = Vec::new();
    let mut files = Vec::new();
    for base in ["vendor/etc/vintf", "odm/etc/vintf", "odm/etc"] {
        collect_xml_files_in_dir(
            &root.join(base),
            |p| {
                !is_compatibility_matrix(p)
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("manifest"))
            },
            &mut files,
        );
    }
    for frag_dir in ["vendor/etc/vintf/manifest", "odm/etc/vintf/manifest"] {
        collect_xml_files_in_dir(
            &root.join(frag_dir),
            |p| !is_compatibility_matrix(p),
            &mut files,
        );
    }
    let mut seen = BTreeSet::new();
    for path in files {
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let display = format!("/{}", rel.to_string_lossy().replace('\\', "/"));
        if !seen.insert(display.clone()) {
            continue;
        }
        let Ok(xml) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(doc) = parse_xml_document(&xml) else {
            continue;
        };
        if let Ok(snapshot) = extract_vintf_safety_snapshot(&doc) {
            if !snapshot.strongbox_instances.is_empty() {
                hits.push(display);
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_pjz110_standalone_strongbox_vintf_fragments_to_canonical_empty_manifest() {
        let keymint_xml = r#"<manifest version="1.0" type="device">
    <hal format="aidl">
        <name>android.hardware.security.keymint</name>
        <version>3</version>
        <fqname>IKeyMintDevice/strongbox</fqname>
    </hal>
    <hal format="aidl">
        <name>android.hardware.security.keymint</name>
        <version>3</version>
        <fqname>IRemotelyProvisionedComponent/strongbox</fqname>
    </hal>
</manifest>
"#;
        let sharedsecret_xml = r#"<manifest version="1.0" type="device">
    <hal format="aidl">
        <name>android.hardware.security.sharedsecret</name>
        <fqname>ISharedSecret/strongbox</fqname>
    </hal>
</manifest>
"#;
        let oplus_ext_xml = r#"<manifest version="1.0" type="device">
    <hal format="aidl">
        <name>vendor.oplus.hardware.keymint</name>
        <version>1</version>
        <fqname>IKeymintExt/strongbox</fqname>
    </hal>
</manifest>
"#;

        for input in [keymint_xml, sharedsecret_xml, oplus_ext_xml] {
            let RewriteOutcome::Rewritten(out) = rewrite_vintf_device_manifest(input).unwrap()
            else {
                panic!("expected rewrite");
            };
            assert_eq!(out, "<manifest version=\"1.0\" type=\"device\"/>\n");
        }
    }

    #[test]
    fn rewrites_xiaomi_thales_fragments_with_leading_comment_and_meta_version_8() {
        // Xiaomi 25010PN30G (Android 16): /odm Thales StrongBox fragments start
        // with a build comment and use meta-version 8.0.
        let keymint = r#"<!--
    Input:
        vendor/st/opensource/keymaster/keymint/3.0/hal/android.hardware.security.keymint-service.strongbox-thales.xml
-->
<manifest version="8.0" type="device">
    <hal format="aidl">
        <name>android.hardware.security.keymint</name>
        <version>3</version>
        <fqname>IKeyMintDevice/strongbox</fqname>
    </hal>
    <hal format="aidl">
        <name>android.hardware.security.keymint</name>
        <version>3</version>
        <fqname>IRemotelyProvisionedComponent/strongbox</fqname>
    </hal>
</manifest>
"#;
        let sharedsecret = r#"<!--
    Input:
        vendor/st/opensource/keymaster/keymint/3.0/hal/android.hardware.security.sharedsecret-service.strongbox-thales.xml
-->
<manifest version="8.0" type="device">
    <hal format="aidl">
        <name>android.hardware.security.sharedsecret</name>
        <fqname>ISharedSecret/strongbox</fqname>
    </hal>
</manifest>
"#;
        for input in [keymint, sharedsecret] {
            let RewriteOutcome::Rewritten(out) = rewrite_vintf_device_manifest(input).unwrap()
            else {
                panic!("expected rewrite");
            };
            assert!(out.starts_with("<!--\n    Input:"), "comment kept: {out}");
            assert!(
                out.ends_with("<manifest version=\"8.0\" type=\"device\"/>\n"),
                "{out}"
            );
            assert!(!out.contains("<hal"));
            let reparsed = parse_xml_document(&out).unwrap();
            assert_eq!(reparsed.root.name, "manifest");
            assert!(!reparsed.root.has_element_children());
        }

        let feature = r#"<?xml version="1.0" encoding="utf-8"?>
<permissions>
    <feature name="android.hardware.strongbox_keystore" version="300"/>
</permissions>
"#;
        let RewriteOutcome::Rewritten(out) = rewrite_permissions_xml(
            feature,
            Config {
                strongbox: true,
                device_id_attestation: false,
                ..Config::default()
            },
        )
        .unwrap() else {
            panic!("expected permissions rewrite");
        };
        assert!(!out.contains(STRONGBOX_FEATURE));
        assert!(out.contains("<permissions"));
    }

    #[test]
    fn refuses_to_leave_an_instance_less_override_hal() {
        let override_only_strongbox = r#"<manifest version="1.0" type="device">
    <hal format="hidl" override="true">
        <name>android.hardware.keymaster</name>
        <transport>hwbinder</transport>
        <version>4.1</version>
        <interface>
            <name>IKeymasterDevice</name>
            <instance>strongbox</instance>
        </interface>
    </hal>
</manifest>
"#;
        assert!(rewrite_vintf_device_manifest(override_only_strongbox).is_err());

        // An override HAL that keeps other instances is still pruned normally.
        let override_mixed = r#"<manifest version="1.0" type="device">
    <hal format="aidl" override="true">
        <name>android.hardware.security.keymint</name>
        <fqname>IKeyMintDevice/default</fqname>
        <fqname>IKeyMintDevice/strongbox</fqname>
    </hal>
</manifest>
"#;
        let RewriteOutcome::Rewritten(out) = rewrite_vintf_device_manifest(override_mixed).unwrap()
        else {
            panic!("expected rewrite");
        };
        assert!(out.contains("override=\"true\""));
        assert!(out.contains("IKeyMintDevice/default"));
        assert!(!out.contains("strongbox"));
    }

    #[test]
    fn merged_manifest_prunes_only_strongbox_and_preserves_tee_weaver_and_gatekeeper() {
        let merged = r#"<?xml version="1.0" encoding="utf-8"?>
<manifest version="2.0" type="device" target-level="8">
    <hal format="aidl">
        <name>android.hardware.security.keymint</name>
        <version>4</version>
        <fqname>IKeyMintDevice/default</fqname>
        <fqname>IKeyMintDevice/strongbox</fqname>
        <fqname>IRemotelyProvisionedComponent/default</fqname>
        <fqname>IRemotelyProvisionedComponent/strongbox</fqname>
    </hal>
    <hal format="aidl">
        <name>android.hardware.security.sharedsecret</name>
        <interface>
            <name>ISharedSecret</name>
            <instance>default</instance>
            <instance>strongbox</instance>
        </interface>
    </hal>
    <hal format="aidl">
        <name>android.hardware.weaver</name>
        <fqname>IWeaver/default</fqname>
    </hal>
    <hal format="aidl">
        <name>android.hardware.gatekeeper</name>
        <fqname>IGatekeeper/default</fqname>
    </hal>
    <hal format="hidl">
        <name>android.hardware.keymaster</name>
        <transport>hwbinder</transport>
        <version>4.1</version>
        <interface>
            <name>IKeymasterDevice</name>
            <instance>default</instance>
            <instance>strongbox</instance>
        </interface>
    </hal>
</manifest>
"#;
        let RewriteOutcome::Rewritten(out) = rewrite_vintf_device_manifest(merged).unwrap() else {
            panic!("expected rewrite");
        };
        assert!(!out.contains("strongbox"));
        assert!(out.contains("IKeyMintDevice/default"));
        assert!(out.contains("IRemotelyProvisionedComponent/default"));
        assert!(out.contains("<instance>default</instance>"));
        assert!(out.contains("android.hardware.weaver"));
        assert!(out.contains("IWeaver/default"));
        assert!(out.contains("android.hardware.gatekeeper"));
        assert!(out.contains("IGatekeeper/default"));
        assert!(out.contains("target-level=\"8\""));
        assert!(out.contains("<transport>hwbinder</transport>"));
    }

    #[test]
    fn compatibility_matrix_and_framework_manifest_are_never_modified() {
        let matrix = r#"<compatibility-matrix version="1.0" type="framework">
    <hal format="aidl" optional="true">
        <name>android.hardware.security.keymint</name>
        <interface>
            <name>IKeyMintDevice</name>
            <instance>strongbox</instance>
        </interface>
    </hal>
</compatibility-matrix>
"#;
        let framework = r#"<manifest version="1.0" type="framework">
    <hal format="aidl">
        <name>android.hardware.security.keymint</name>
        <fqname>IKeyMintDevice/strongbox</fqname>
    </hal>
</manifest>
"#;
        assert_eq!(
            rewrite_vintf_device_manifest(matrix).unwrap(),
            RewriteOutcome::Unchanged
        );
        assert_eq!(
            rewrite_vintf_device_manifest(framework).unwrap(),
            RewriteOutcome::Unchanged
        );
    }

    #[test]
    fn tee_only_and_protected_hals_stay_unchanged() {
        let tee_only = r#"<manifest version="1.0" type="device">
    <hal format="aidl">
        <name>android.hardware.security.keymint</name>
        <version>3</version>
        <fqname>IKeyMintDevice/default</fqname>
    </hal>
    <hal format="aidl">
        <name>android.hardware.secure_element</name>
        <fqname>ISecureElement/eSE1</fqname>
    </hal>
</manifest>
"#;
        assert_eq!(
            rewrite_vintf_device_manifest(tee_only).unwrap(),
            RewriteOutcome::Unchanged
        );
        assert!(!is_strongbox_prunable_hal("android.hardware.weaver"));
        assert!(!is_strongbox_prunable_hal("android.hardware.authsecret"));
        assert!(!is_strongbox_prunable_hal("android.hardware.gatekeeper"));
        assert!(!is_strongbox_prunable_hal(
            "android.hardware.secure_element"
        ));
        assert!(!is_strongbox_prunable_hal("vendor.nxp.hardware.nfc"));
        assert!(!is_strongbox_prunable_hal(
            "vendor.qti.hardware.weaver_keymint"
        ));
    }

    #[test]
    fn permissions_rewriter_removes_only_masked_features_and_keeps_others() {
        let single = r#"<?xml version="1.0" encoding="utf-8"?>
<permissions>
    <feature name="android.hardware.strongbox_keystore" version="300"/>
</permissions>
"#;
        let RewriteOutcome::Rewritten(empty) = rewrite_permissions_xml(
            single,
            Config {
                strongbox: true,
                device_id_attestation: false,
                ..Config::default()
            },
        )
        .unwrap() else {
            panic!("expected rewrite");
        };
        assert!(!empty.contains("strongbox_keystore"));
        assert!(empty.contains("<permissions/>"));

        let shared = r#"<?xml version="1.0" encoding="utf-8"?>
<permissions>
    <feature name="android.hardware.hardware_keystore" version="300"/>
    <feature name="android.hardware.strongbox_keystore" version="300"/>
    <feature name="android.hardware.keystore.app_attest_key"/>
    <feature name="android.software.device_id_attestation"/>
</permissions>
"#;
        let RewriteOutcome::Rewritten(only_sb) = rewrite_permissions_xml(
            shared,
            Config {
                strongbox: true,
                device_id_attestation: false,
                ..Config::default()
            },
        )
        .unwrap() else {
            panic!("expected rewrite");
        };
        assert!(!only_sb.contains("strongbox_keystore"));
        assert!(only_sb.contains("hardware_keystore"));
        assert!(only_sb.contains("app_attest_key"));
        assert!(only_sb.contains("device_id_attestation"));

        assert_eq!(
            rewrite_permissions_xml(
                shared,
                Config {
                    strongbox: false,
                    device_id_attestation: false,
                    ..Config::default()
                }
            )
            .unwrap(),
            RewriteOutcome::Unchanged
        );
    }

    #[test]
    fn discover_and_scan_overlay_candidates_handle_pjz110_layout() {
        let root =
            std::env::temp_dir().join(format!("ommega-cap-vintf-discover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("odm/etc/vintf/manifest")).unwrap();
        fs::create_dir_all(root.join("odm/etc/permissions")).unwrap();
        fs::create_dir_all(root.join("vendor/etc/vintf/manifest")).unwrap();

        fs::write(
            root.join("odm/etc/vintf/manifest/android.hardware.security.keymint3-service.strongbox.nxp.xml"),
            r#"<manifest version="1.0" type="device"><hal format="aidl"><name>android.hardware.security.keymint</name><version>3</version><fqname>IKeyMintDevice/strongbox</fqname></hal></manifest>"#,
        )
        .unwrap();
        fs::write(
            root.join("vendor/etc/vintf/manifest/android.hardware.security.keymint-service-qti.xml"),
            r#"<manifest version="1.0" type="device"><hal format="aidl"><name>android.hardware.security.keymint</name><version>3</version><fqname>IKeyMintDevice/default</fqname></hal></manifest>"#,
        )
        .unwrap();
        fs::write(
            root.join("vendor/etc/vintf/compatibility_matrix.xml"),
            r#"<compatibility-matrix version="1.0" type="device"><hal format="aidl"><name>android.hardware.security.keymint</name><fqname>IKeyMintDevice/strongbox</fqname></hal></compatibility-matrix>"#,
        )
        .unwrap();
        fs::write(
            root.join("odm/etc/permissions/android.hardware.hardware_keystore.jc-strongbox-keymint3.nxp.xml"),
            r#"<permissions><feature name="android.hardware.strongbox_keystore" version="300"/></permissions>"#,
        )
        .unwrap();

        let hits = scan_visible_strongbox_vintf(&root);
        assert_eq!(
            hits,
            vec!["/odm/etc/vintf/manifest/android.hardware.security.keymint3-service.strongbox.nxp.xml"]
        );

        let found = discover_overlay_candidates(
            &root,
            Config {
                strongbox: true,
                device_id_attestation: false,
                ..Config::default()
            },
        );
        assert_eq!(found.len(), 2);
        assert!(found.iter().any(|c| {
            c.kind == OverlayKind::VintfDeviceManifest
                && c.relative_path
                    .ends_with("android.hardware.security.keymint3-service.strongbox.nxp.xml")
        }));
        assert!(found.iter().any(|c| {
            c.kind == OverlayKind::OemPermissions
                && c.relative_path
                    .ends_with("android.hardware.hardware_keystore.jc-strongbox-keymint3.nxp.xml")
        }));

        let _ = fs::remove_dir_all(&root);
    }
}
