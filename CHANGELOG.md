# 更新日志

本文件从 2.0.0 起逐版本记录 A / B / Server 与可选 APK 的更新要点；更早版本和完整发布说明见
[GitHub Releases](https://github.com/Andrea-lyz/ommega/releases)。文末保留仍影响当前行为的
早期修复摘要。

版本号在 A / B / Server / B-app / StrongBoxCapabilityMask 之间统一。除特别说明外，一次
发布中只更新正常发布的模块 ZIP 不会替你更新 Server，也不会安装可选 APK。

README 不再内嵌逐版本更新要点：发版时只更新版本号，并在这里追加条目。发布步骤见
[RELEASING.md](RELEASING.md)。

## 2.5.7 — 2026-12-28

本版涉及 A 端、B 端和 Server。B-app 与 StrongBoxCapabilityMask 只同步产品版本号，行为不变；随包 AProbe 未更新。

### 中继模式支持包装密钥导入（[#132](https://github.com/Andrea-lyz/ommega/pull/132)，修复 [#130](https://github.com/Andrea-lyz/ommega/issues/130)）

- **带证明的包装密钥可以导入密钥**：此前中继模式下，用带证明的 RSA `WRAP_KEY` 调用 `importWrappedKey` 一律返回 `-38`（检测项 A10 `att_char_wrap_diff`）。现在 A 端经 Server 新接口 `/api/import_wrapped_key/` 把请求交给 B 端 KeyMint 执行，导入的密钥留在 B 端，A 端核对安全级别与系统、补丁版本后才登记。等待网络时不占用 A 端 KeyMint 锁。不带证明的本地包装密钥处理不变。
- **导入的 AES / 3DES / HMAC 密钥可以加解密、签名和验证**：操作经新接口 `/api/symmetric/` 在 B 端执行，单次数据上限 1 MiB，AAD 上限 64 KiB。**限制**：导入的 AES / 3DES 密钥如果没有 `CALLER_NONCE`，只能用 ECB 模式加密，其他模式返回 `CALLER_NONCE_PROHIBITED`；解密不受此限制。
- **`setMaxUsageCount()` 写入证明**：中继签发的证书现在包含 `usageCountLimit`，此前缺失。次数为 1 时写入 `teeEnforced`，大于 1 时写入 `softwareEnforced`。
- **新接口不可用时的回退**：Server 或 B 端明确表示不支持新接口时，A 端改用原有的 `/api/decrypt/` 解出传输密钥，再在本地完成导入；真实的 HAL 错误不会触发回退。`server_keybox` 模式固定走这条路径，只支持摘要为 SHA-256 的 OAEP。
- **不重复执行**：包装导入与对称操作被 B 端领取后如果丢失结果，Server 直接报错，不会再次派发。
- **B 端可选开关**：`relay.conf` 新增 `OMMEGA_RELAY_WRAP_KEY_DECRYPT_FALLBACK`，默认关闭。开启后，B 端生成 RSA-OAEP `WRAP_KEY` 时附加 `DECRYPT` 用途，供只会走 `/api/decrypt/` 的旧版 A 端使用；代价是证书中的密钥用途随之改变，一般不需要开启。

### A 端修复

- **部分应用启动几秒后自行退出（[#131](https://github.com/Andrea-lyz/ommega/pull/131)）**：万里汇（`com.worldfirst.mobile`）在 Ommega 启用时会自行退出，关闭全局作用域或排除该应用也无效。原因是开机早期用 `setsid` 启动的守护进程自成进程组，应用探测进程组时能察觉到它。现在守护进程沿用 root 管理器的进程组，`service.sh` 发现旧方式启动的守护进程时会重启它们。
- **设备属性视图保留 A 端编译时间（[#133](https://github.com/Andrea-lyz/ommega/pull/133)）**：中继模式的属性视图保留 A 端安全补丁日期，却把 `ro.build.date.utc` 与 `Build.TIME` 换成 B 端的值，两者可能相差近一年而被检出（AProbe ENV17）。现在编译时间与补丁日期都保留 A 端原值，写入前后各核对一次，不一致时撤销全部 Java 字段改写。属性快照格式与本地模式不变。

### B 端 WebUI：流畅度、返回手势与底栏（[#134](https://github.com/Andrea-lyz/ommega/pull/134)）

- **界面不再周期性卡住**：每 10 秒的状态刷新改为异步执行。B 端实机上，单次刷新原先冻结界面 0.7–1.3 秒，现在空闲 22 秒内没有超过 50 ms 的长帧；页面加载由约 0.8 秒降至 0.15–0.26 秒。
- **修复底栏偶尔滑出屏幕**：页面滑入时短暂超出屏幕宽度，WebView 随之放大布局，把底栏向下挤出屏幕。两种界面风格均已修复。
- **返回手势**：任意页面返回一次回到概览，再返回一次退出，不再逐个倒退切换过的页面；有弹窗时先关闭弹窗。打开设备属性弹窗不再自动弹出键盘。
- **状态显示**：后台刷新不再闪现「连接状态未知」，不再重新隐藏已显示的 Token，刷新提示也不再推动页面内容；弹窗关闭增加退场动画。
- A 端 WebUI 的共享资源同步更新，界面行为不变。

### 升级说明

- 使用中继模式：A、B、Server 都需要更新，包装密钥导入与使用次数限制才完整生效。Server 需单独替换 `relay_rs`。更新顺序不限；未全部更新时，只声明 `WRAP_KEY` 用途的带证明包装密钥在硬件中继（physical 模式）下仍无法导入。
- 只使用本地模式：更新 A 端即可。
- A 端请整包更新并重启。
- B 端更新模块后，按 README 的说明用 `service.sh` 服务级流程重载，不要硬重启。
- 本版导入到 B 端的对称密钥，在 2.5.6 及更早版本上无法使用；降级前请留意。

### 验证情况

- #131–#134 的 CI 全部通过，包括 Server 单元测试、cpu-mask 主机测试与界面检查。A / B 的 Android 单元测试在 CI 中只编译、未执行。
- #132：在 PHB110（Android 16）上经系统 `AndroidKeyStore` 确认了硬件对纯 `WRAP_KEY` 导入与使用次数限制的行为，并据此确定方案。**新的三端接口尚未部署到设备或 Server 做端到端实测。**
- #131：在 A 端测试设备（OnePlus 13 / `PJZ110`）上对比复现，部署并重启后万里汇可正常启动并保持运行。
- #133：只通过主机测试与交叉编译，未做实机复验。
- #134：在 B 端设备（PHB110，Android 16，WebView 134）上实测刷新、启动、返回手势与底栏。未在实机上执行「保存配置」和「保存并应用 SPL」；共享资源未在 A 端实机验证。

## 2.5.6 — 2026-12-23

本版仅涉及 A 端原生与系统能力屏蔽组件。B 端、Server、B-app 与 StrongBoxCapabilityMask 只同步产品版本号，行为不变；随包 AProbe 未更新。

### A 端 Keystore2 行为与异常链加固（[#128](https://github.com/Andrea-lyz/ommega/pull/128)）

- **合成操作句柄异常体对齐 AOSP**：`ommega-injector` 在 `abort()` / `finish()` 已终结句柄或 `OPERATION_BUSY` 短路返回时，不再发出空消息体的裸 `EX_SERVICE_SPECIFIC(-28)` / `18`，改为返回带 `system/security/keystore2/src/operation.rs` `KeystoreOperation::with_locked_operation` `anyhow` 调用栈的消息（响应 Parcel > 24 B）。
- **错误源码路径与文案归一**：`normalize_source_path` 将本地模块名映射为 AOSP `keystore2` 对应源码路径（`db.rs` → `database.rs`、`keymint_device.rs` → `raw_device.rs`、`boot_key.rs` → `boot_level_keys.rs`、`global.rs` → `globals.rs`、`plat/utils.rs` → `utils.rs` 并规范 Windows 反斜杠），并清理客户端可达错误信息中的非 AOSP 标识词。
- **`TAG_EARLY_BOOT_ONLY` 启动状态机修正**：在 `SuperKeyManager::set_up_boot_level_cache` 完成后立即同步重放 `earlyBootEnded()`（不再受 `sys.boot_completed=1` 条件阻塞），并在 `begin()` 参数校验前优先检查 `BootloaderOnly` / `EarlyBootOnly`，确保启动完成后对 `0x70000131` 密钥调用 `createOperation()` 稳定返回 `EARLY_BOOT_ENDED(-73)`。
- **拆分流式 `update()` 延迟模型**：将 TA 操作延迟改为微秒级并按操作类型细分（`begin` / `getKeyCharacteristics` 保持 12–21 ms，`update` / `updateAad` 降至 0.2–0.9 ms，`finish` 1.5–4.5 ms，`abort` 与控制类 0.5–2.5 ms），消除高频小块 AES-GCM `update()` 的人为多毫秒延迟地板。
- **高通 QTI 平台默认 32 并发操作槽位**：检测到高通 QTI SoC 时，本地 TEE KeyMint TA 默认上限由 16 提升至 32（StrongBox 保持 4、非高通保持 16），且不改写远端会话冻结配置，避免远端模式触发重启循环。

### A 端 StrongBox 系统能力屏蔽加固（[#129](https://github.com/Andrea-lyz/ommega/pull/129)）

- **标准 `0,0` 字符设备白名单隐藏（Whiteout）**：对 `/vendor/etc/permissions`、`/odm/etc/permissions` 中文件名含 `strongbox` 的 OEM permissions XML，在剥离掩码特性与含 `strongbox` 注释后检查剩余 `<feature>` 是否已被非 StrongBox 文件覆盖——全部覆盖时生成 `mknod c 0 0` whiteout（OverlayFS / Magic Mount / NoMount 通用）；若含非冗余 `<feature>` 则同目录生成中立伴随 XML（`android.hardware.hardware_keystore.features.xml`）保留；含非 `<feature>` 元素则 fail-closed 原地改写；`mknod` 不可用时自动回退去注释 XML。
- **VINTF 片段 whiteout、注释剥离与时间戳保留**：对 `*/etc/vintf/manifest/` 中裁剪后为空的 VINTF device manifest 片段（含厂商扩展片段）统一生成 `0,0` whiteout，并剥离 StrongBox 注释；其余原地改写 overlay 通过 `utimensat` 保留原文件 `atime`/`mtime`。
- **独立 StrongBox init `.rc` 白名单隐藏与挂载前快照**：对 `/vendor/etc/init`、`/odm/etc/init` 中仅定义独立 StrongBox HAL（不含 TEE default 或 Weaver / Gatekeeper / AuthSecret / SecureElement / ConfirmationUI 共宿主）的 `*strongbox*.rc` 文件生成 `0,0` whiteout；`prepare` 在挂载前快照 init `.rc` 服务定义到 `capability-prepare.json`，`hal-apply` 与 `status` 合并快照，确保 StrongBox HAL 识别与启停不受 `.rc` 隐藏影响。
- **全覆盖时省略 `/system/etc/permissions/ommega-capability-mask.xml`**：扫描全部分区（含 OEM `my_*` 分区）permissions 目录确认分区 overlay 已完全消除 `android.hardware.strongbox_keystore` 声明且无权限覆写失败/不支持项时，不再写入 StrongBox `<unavailable-feature>`（若 `device_id_attestation` 也关闭则直接移除该文件）；Magisk 无法挂载 `/odm` 等场景仍自动回退保留兜底 XML。同时修复 `atomic_replace_preserving_metadata` 覆盖 `0000` whiteout 节点时不再误继承 `0000` 模式，保持 `ro.strongbox.*` 不动以避免 `/dev/__properties__` 空洞。
- **补齐 `GetSecurityLevel(STRONGBOX)` `-68` 错误消息体**：`ommega-injector` 短路拒绝 StrongBox 时改为返回带 AOSP `system/security/keystore2/src/service.rs` 调用栈的 `EX_SERVICE_SPECIFIC(-68)`。

### 升级说明

- A 端请整包更新并重启（开启「屏蔽 StrongBox」后需冷重启使新的 whiteout 与权限清理在 `post-fs-data` 生效）。
- B 端与 Server 无需更新。

### 验证范围

- PR #128 与 PR #129 在 `origin/master` 干净工作树下均通过 `cargo fmt --all -- --check`、`cargo clippy --target aarch64-linux-android --workspace --all-targets -- -D warnings` 与全 workspace 17 个 Android 测试产物编译。
- 在 A 端测试设备（OnePlus 13 / `PJZ110`，Android 17，KernelSU + NoMount）上完成全部新增 Android 单元测试（`kmr_ta` 6/6、`keymint` 7/7、`ommega_inject` 8/8、`kmr_common capability_mask` 34/34、`ommega_capability_policy` 非 root 8/8 + root 8/8）、`libbinder_ndk` 直连 5 项预言机实测与冷重启端到端复验，所有 5 个 `/odm` 节点均生成全局 whiteout、`hal.state="stopped"`、无 `Property Modified` 告警。未在 B 端或 Magisk/非高通设备上做实机复测。

## 2.5.5 — 2026-12-14

本版涉及 A 端（原生与 WebUI）和 B 端 WebUI。B 端服务、Server、B-app 与 StrongBoxCapabilityMask 只同步产品版本号，行为不变；随包 AProbe 未更新。

### A 端加固与守护进程开销（[#126](https://github.com/Andrea-lyz/ommega/pull/126)）

- **作用域调用方的畸形 Parcel 不再落到系统 `keystore2`**：对已知的 `IKeystoreService`、`IKeystoreSecurityLevel` 与 Ommega 接管的 `IKeystoreOperation` 事务，解析失败时阻断系统 `keystore2`，并返回与 AOSP 一致的 Binder 错误（`EX_NULL_POINTER` 或原始 `status_t`）。委托给 isolated 进程的作用域在解析前判定，同样失败即拒；未纳入作用域的调用方与未知事务码保持透传。
- **isolated 委托的 `/proc` 查询与 `grant()` 边界**：注入器识别 `isolated_*`（如 `isolated_compute_app`）与 `app_zygote` 域（仍以 isolated UID 为前提）；`keymint` 补充组加入 `AID_READPROC`（3009），`sepolicy.rule` 为 `keystore` 增加对 `isolated_app_all` 与 `app_zygote` 的 `/proc` 读取规则，使 `hidepid=2,gid=3009` 下也能核对 isolated 被授权方。读不到其 `/proc` 时，`grant()` 按 AOSP 语义照常成功、记为无作用域并输出警告，委托作用域仍失败即拒。
- **`generateKey` / `importKey` 按算法校验枚举**：与 2.5.2 的 `begin()` 一致，与所声明算法和用途无关的标签上的域外枚举整数被忽略；畸形 union、无效的 `ALGORITHM` / `PURPOSE` 以及相关标签上的域外值仍严格拒绝。
- **降低守护进程常态轮询开销**：`daemon` 启动稳定后轮询间隔由 2 秒放宽到 5 秒；`daemon-injector` 缓存注入器与已注入 PID，常态检查改用 shell 内建（`kill -0`、读取 `/proc/$pid/comm`），不再每次拉起 `pidof` / `awk` / `grep` / `chmod` / `chcon` / `date`，间隔放宽到 10 秒；`soterta.sh` 新增每 3 秒一次的轻量检查，完整收敛检查改为 30 秒心跳。

### A / B 端 WebUI：精简与液态玻璃双风格（[#127](https://github.com/Andrea-lyz/ommega/pull/127)）

- 「设置 → 界面风格」提供两种风格：默认「精简」不启用 WebGL、SVG 折射与背景模糊；「液态玻璃」使用 WebGL2，支持自动降级、减少透明度与减少动态效果。切换无需重载页面，并记住选择。
- 统一概览状态图标、底栏、搜索、菜单、开关、设置弹窗与二级页面；原有页面、表单、返回与焦点逻辑不变。全局作用域保存并回读后立即更新应用行标签。
- 底栏切页新增与底栏镜头同参数的页面过渡；设备读取、组件挂载与地址栏更新顺延到动效结束。点按底栏不再转移焦点，设置行图标与设置搜索框跨页面复用，应用列表屏外行不再运行加载动画。A 端实机每次切页丢帧由约 13.4 帧降至约 7.5 帧，超过 20 ms 的长帧由 3.3 个降至 1.9 个。
- 输入法弹出时底栏留在原位由键盘遮挡，不再随键盘移动。
- 「最近请求异常」的清除改为卡片内的胶囊按钮；应用图标恢复彩色。
- 界面资源随两个模块各自离线分发，不联网加载。

### 升级说明

- A 端请整包更新并重启。
- B 端只有 WebUI 变化，服务行为不变；不急于使用新界面可暂不更新。
- Server 无需更新。

### 验证情况

- PR #126、#127 CI 全部通过（A、B、两个 APK、两种 Server 构建与界面检查）。
- #126：`cargo fmt`、`clippy`（`-D warnings`）通过；作用域阻断、委托作用域、密钥创建枚举与补充组等单元测试在 A 端实机（Android 17）运行通过；A 端热更新后确认 `keymint` 补充组为 `3003 3009`、`keystore2` 注入正常、无 AVC 拒绝，守护进程与 `soterta-svc` 运行正常。
- #127：双端资源一致性检查与 `editions` 冒烟测试通过；A 端 Android 17 / WebView 158 实机验证底栏切页、输入法、搜索、弹窗返回与两种风格切换。未在 B 端设备上部署或测试 WebUI。

## 2.5.3 — 2026-12-08

本版仅涉及 A 端。B 端、Server、B-app 与 StrongBoxCapabilityMask 只同步产品版本号，行为不变；随包 AProbe 未更新。

### 设备属性视图改用 `pidfd` 挂载命名空间切换，修复 `/proc/<pid>/ns/mnt` ctime 漂移（[#125](https://github.com/Andrea-lyz/ommega/pull/125)）

Linux procfs 在首次查找 `/proc/<pid>/ns/mnt` 时会实例化符号链接 inode 并写入 `i_ctime` 且驻留 dcache。此前 `cpu-mask` companion 在 `preAppSpecialize`、`postAppSpecialize` 以及 `namespaceExclusiveTo()` 中直接 `open`/`stat` `/proc/<pid>/ns/mnt`，导致目标应用在启动 preload 阶段检测 `/proc/self/ns/mnt` ctime 时出现负差值（触发 Duck Detector 挂载红卡），同时还会提前污染其他进程（含空闲 USAP 进程）的 `ns/mnt` ctime。

- **Linux 5.8+ 优先走 `pidfd` 路径**：companion worker 提前持有自身 `/proc/thread-self/ns` 目录句柄，通过 `pidfd_open` + `setns(pidfd, CLONE_NEWNS)` 进入目标进程挂载命名空间，再经由 worker 自身目录句柄 `fstatat(ownNsDir, "mnt", ..., 0)` 读取命名空间 ID，全程不触碰目标进程及其他进程的 `/proc/<pid>/ns/mnt` 与 `/proc/<pid>/task/<tid>/ns/mnt`。
- **提前记录父命名空间并防 TOCTOU**：在发送 `ScopeReply` 前（目标进程尚未 `unshare(CLONE_NEWNS)`）即通过 `pidfd` 记录 `preUnshareParent`，目标进程侧无需再打开 `/proc/thread-self/ns/mnt`；`namespaceExclusiveTo()` 检查完成后再次进入并复核命名空间 ID 一致性。
- **旧内核与单进程回退**：在不支持 `pidfd` `setns` 的旧内核（< Linux 5.8）或单进程 `setns` 失败时，回退至 `/proc/<pid>/task/<tid>/ns/mnt`（独立 procfs dentry/inode），同样不实例化 `/proc/<pid>/ns/mnt`。
- **协议与回归检查**：内部 companion 协议升级为 `MCPA`，`companion metadata reply` 日志增加 `ns=pidfd|task` 字段；`cpu-mask` 契约测试禁止再次引入 `/proc/%d/ns/mnt`、`/proc/%ld/ns/mnt` 与 `/proc/self/ns/mnt`。

### 升级说明

- A 端请整包更新并重启。
- B 端与 Server 无需更新。

### 验证情况

- PR #125 CI 全部通过（A、B、两个 APK、两种 Server 构建与界面检查）。
- `cpu-mask` 契约测试（3/3）及 `arm64-v8a` / `x86_64` NDK 零告警编译通过；编译产物不含 `/proc/%d/ns/mnt`、`/proc/%ld/ns/mnt` 或 `/proc/self/ns/mnt` 字面量。
- A 端实机测试通过。

## 2.5.2 — 2026-12-05

本版仅涉及 A 端。B 端、Server、B-app 与 StrongBoxCapabilityMask 只同步产品版本号，行为不变；随包 AProbe 未更新。

### `begin()` 按密钥算法与操作模式延迟校验域外枚举参数（[#124](https://github.com/Andrea-lyz/ommega/pull/124)）

原厂 C++ KeyMint HAL（`system/keymaster`）在 AIDL 参数转换阶段只检查 `KeyParameterValue` union 分支类型，保留枚举的原始整数值，进入 `BeginOperation` 后才按密钥算法与操作模式读取并校验对应 tag；对当前算法/模式不使用的 tag（如 EC `SIGN` 携带 `BLOCK_MODE = 0x7FFFFFFF`）会直接忽略。Ommega 此前在进入 TA 前对所有枚举执行强类型 `try_from`，会提前返回 `UNSUPPORTED_BLOCK_MODE (-7)`，暴露出与原厂不同的参数解码严格性指纹。

- **TA 侧延迟校验**：新增 `UnrecognizedBeginTag`（`BlockMode`、`Padding`、`Digest`、`RsaOaepMgfDigest`）与 `KeyMintTa::begin_with_unrecognized`（不改变 `BeginRequest` 的 CBOR/CDDL 线格式），在解密 keyblob 获取密钥算法后再判定：
  - **EC**：`SIGN` 忽略域外 `BlockMode`、`Padding`、`RsaOaepMgfDigest`，仍拒绝域外 `Digest`（`-12`）；`AGREE_KEY` / `ATTEST_KEY` 同时忽略域外 `Digest`。
  - **ML-DSA**：`SIGN` 仅拒绝域外 `Digest`，非 `SIGN` 全部忽略。
  - **RSA**：忽略域外 `BlockMode`；拒绝域外 `Padding`（`-10`）；仅在 `SIGN` 或 `OAEP` 加解密时拒绝域外 `Digest`（`-12`），仅在 `OAEP` 加解密时拒绝域外 `RsaOaepMgfDigest`（`-94`）。
  - **AES / 3DES**：仍拒绝域外 `BlockMode`（`-7`）和 `Padding`（`-10`），域外 `Digest` / `RsaOaepMgfDigest` 与既有规则一致返回 `INVALID_TAG`（`-40`）。
  - **HMAC**：仍拒绝域外 `Digest`（`-12`），域外 `BlockMode` / `Padding` / `RsaOaepMgfDigest` 与既有规则一致返回 `INVALID_TAG`（`-40`）。
- **`KeyMintWrapper::begin` 与 `upgradeKey` 参数转换**：
  - 保留所有 AIDL union 类型不匹配的严格拒绝（例如 `Tag::BLOCK_MODE` 携带 `Integer` 仍报错）。
  - 对 `begin()` 从不读取的枚举 tag（`PURPOSE`、`ALGORITHM`、`EC_CURVE`、`ML_DSA_VARIANT`、`ORIGIN`），union 合法但枚举越界或超出当前 HAL 版本 profile 时直接跳过。
  - 对 `BLOCK_MODE`、`PADDING`、`DIGEST`、`RSA_OAEP_MGF_DIGEST`，合法枚举照常转换，域外值延迟交给 TA 按算法校验。
  - `upgradeKey` 同步复用同一转换逻辑，避免 `createOperation` 触发 `KEY_REQUIRES_UPGRADE` 时被透传的 `operation_parameters` 提前拦断。
  - `generateKey` / `importKey` / `importWrappedKey` / `setAdditionalAttestationInfo` 保持原有严格校验不变。
- **回归测试**：补充 TA 侧 EC/RSA/AES/HMAC 域外枚举矩阵测试、`KeyMintWrapper` 端到端 EC/AES 校验测试，以及 `ommega-injector` 解析 `createOperation` 域外 `BlockMode` Parcel 的测试。

### 升级说明

- A 端请整包更新并重启。
- B 端与 Server 无需更新。

### 验证情况

- PR #124 CI 全部通过（A、B、两个 APK、两种 Server 构建与界面检查）。
- A 端真机（OnePlus PJZ110）运行 Android 单元测试通过：`kmr_ta` 125/125、`keymint` 对应模块 30/30、`ommega_inject` 对应测试 2/2。
- A 端真机 release 热更实测：`CustomMyKeymint Detector` 返回 `CustomMyKeymint not detected`，`injector.log` 与 `keymint.log` 确认两次 `SecurityLevel(1)` `CreateOperation`（门禁与 `BLOCK_MODE = 0x7FFFFFFF` 向量）均经 Ommega 路由并正常返回。

## 2.5.1 — 2026-12-03

本版主要涉及 A 端。B 端模块只同步了 WebUI 共享资源，行为不变；Server、B-app 与 StrongBoxCapabilityMask 只同步产品版本号。随包 AProbe 未更新。

### 自动模式的 DroidGuard 认证签名（[#122](https://github.com/Andrea-lyz/ommega/pull/122)、[#123](https://github.com/Andrea-lyz/ommega/pull/123)）

2.5.0 的自动模式只认 TrustAttestor 一种认证探针，其余认证密钥一律按支付兼容留在 A 端本地签名。DroidGuard 的完整性校验密钥不在其中：它成对生成 `.A`（无认证）与 `.B`（带认证）两把密钥，只比对两条证书链是否成对。`.B` 被拆分到 A 端本地 keybox 后，两条链不再成对，校验失败。

- **识别成对的 DroidGuard 探针**：别名形如 `unstable.<32 或 64 位十六进制>.B<i64>`，且同时满足 EC P-256（或 `KeySize 256`）、SHA-512、认证类型 1–3、正的 `AUTH_TIMEOUT`、非空 `AttestationChallenge` 与通用资格检查时，`.B` 留在 B 端用真实硬件链路签名。以下都不匹配：`.A` 别名、非规范 `i64`（前导零、`-0`、`+`、溢出）、短哈希、非十六进制哈希、多段别名。
- **进程级兜底**：自动模式下，来自 `com.google.android.gms.unstable`（含 `:后缀` 形式）的调用即使 DroidGuard 改了别名或参数，也保留在 B 端。兜底要求调用方包名是 `com.google.android.gms`；注入器没给出包名列表时同样生效。
- **支付路径不变**：`com.google.android.gms` 主进程、`.ui`、`.persistent`、Google Pay、Google Wallet、Play 商店与银行应用的认证密钥仍在 A 端本地签名，FIDO2、Passkey 与 UPI 的指纹 `finish()` 不受影响。显式的「支付兼容」与「保持认证要求」依旧优先于自动判断。
- **进程名来源**：注入器在同步 Binder 调用仍然存活时读取 `/proc/<pid>/cmdline` 的 `argv[0]`，作为新增的 `callerProcess` 参数随 `ISecurityLevel.generateKey` 传给 A 端。该值只来自可信注入器，不读应用自己送来的字段。
- **包名解析**：注入器没有给出包名列表时，A 端改从调用方 AAID 解析包名；单应用例外与进程兜底共用同一份结果。
- **日志**：创建密钥时额外打印 `probe_process_fallback=`，可直接区分「别名与参数命中」和「进程兜底命中」。

### 「屏蔽 StrongBox」时自动退化指纹签发 keybox（[#122](https://github.com/Andrea-lyz/ommega/pull/122)）

「指纹签发 keybox」此前可以选 StrongBox 槽位，即使「屏蔽 StrongBox」已开启也照样保存。此时系统对外声明没有 StrongBox，本地指纹证书却由 StrongBox keybox 签发，两边不一致。

- **判定**：新增 `strongbox_mask_enabled()`，本次开机挂载的权限 XML 或已保存的屏蔽配置任一为开即算开启，「已保存未重启」与「已重启但配置又关掉」两个过渡期都不会漏判。
- **TA 侧**：屏蔽开启且配置为 `source=strongbox` 时，运行时改写为 TEE，并记录 `event=auth_signing chain_override=tee reason=strongbox_masked`。
- **WebUI**
  - 屏蔽开启时 StrongBox 槽位置灰并标注「屏蔽 StrongBox 已开启」，选中态显示 TEE；设置页的 keybox 卡片与「指纹签发 keybox」弹窗两处一致；
  - 读到已保存的 `source=strongbox` 时自动改写为 `tee`（临时文件 → `chown keystore` → `600` → 改名），与原写入路径一致；
  - 切换「屏蔽 StrongBox」后立即同步，不需要重开 WebUI。
- **文档**：`a-side/source/docs/AUTH-SIGNING-POLICY.md` 同步了探针契约、进程兜底与退化规则。

### 注入器：未跟踪的 BC_ACQUIRE_DONE 不再留下多余完成项（[#121](https://github.com/Andrea-lyz/ommega/pull/121)）

- 写缓冲解析原先对每条 `BC_ACQUIRE_DONE` 都登记一条完成项。没有被跟踪到的 acquire（`operation_publication_pending_acquire` 返回空）也会登记，而这条记录没有 acquire 目标，于是被当成一次事务完成入队。
- 之后内核送来的真实 `BR_TRANSACTION_COMPLETE` 会先消费这条多余记录，真正的条目留在队里，同步事务的「待回复」状态与实际完成通知就此错位。
- 现在完成项改为带类型的 `WriteCompletionKind`：只有命中等待发布确认的 acquire 才登记 `AcquireDone`，事务完成走 `Transaction`，未跟踪的 acquire 不产生任何条目。
- 新增端到端测试：跟踪到的 `BC_ACQUIRE_DONE` 之后紧跟一次同步 `BC_TRANSACTION`，acquire 必须提交，完成队列必须恰好只有一条，并把该同步事务推进到 `AwaitingReply`。测试用 Drop 守护还原 ioctl 钩子、发布状态与 fd 生命周期，断言失败也不会污染后续用例。

### 升级说明

- A 端请整包更新并重启。
- 开启「屏蔽 StrongBox」的设备升级后，指纹签发 keybox 会显示为 TEE 槽位；已有密钥不受影响，只影响之后新建的本地签名证书。
- B 端与 Server 无需更新。

### 验证情况

- CI 全部通过：A、B、两个 APK、两种 Server 构建、界面检查与发布作业。
- 新增单元测试覆盖：DroidGuard 探针的别名与参数契约、进程兜底，以及主 GMS、GPay、Wallet、Play 商店与银行保持支付兼容；屏蔽状态下 keybox 的两个判定来源与退化；未跟踪 acquire 的完成项抑制。
- 仍需实机验收：DroidGuard 的端到端完整性校验（需要真实 Google 服务环境），以及屏蔽期间 WebUI 退化的实际操作路径。

## 2.5.0 — 2026-11-29

本版主要涉及 A 端。B 端模块只同步了 WebUI 共享资源，行为不变；Server、B-app 与 StrongBoxCapabilityMask 只同步产品版本号。随包 AProbe 未更新。

### 修复应用掉登录、指纹失效

Ommega 自身不可用或被重启时，原先会连带破坏系统 keystore2 的锁屏状态，把作用域内应用悄悄改走系统 keystore，并丢失指纹密钥所需的认证状态。本版修复：

- **注入器**
  - 不再回落到系统 keystore：Ommega 不可用时，作用域内应用一律收到 `SYSTEM_ERROR`。此前会被悄悄转到系统 keystore，用到另一套密钥，表现为应用掉登录。
  - 镜像排不上队或无法确认时，不再拦截或改写系统调用，只让 Ommega 这一侧失败。
  - 锁态类事件队列上限从 64 提高到 1024。
  - 补发锁态并等待补发完成：
    - keymint 重连后，注入器会补发每个用户的锁态与解锁口令派生值（这些值只保存在 keystore2 内存中）；
    - 触发重连的那个请求会先等补发完成（最多 2 秒）再继续，不会抢在补发前到达 keymint 而拿到 `LOCKED`；
    - 结果：keymint 单独重启后，指纹密钥不需要再输锁屏凭据。
  - 修复 Android 16 QPR1 及之后版本上 `IKeystoreAuthorization` 事务号错位。现在按 keystore2 是否含 `onUserStorageLocked` 选择接口布局。
- **keymint**
  - 等待 B 端设备画像时不再持有生命周期锁。画像落盘到 `data/remote-profile.json`，B 离线时 keymint 也能启动，并在后台刷新画像。
  - 只有中继路由或远程开关变化时才清空画像缓存。
  - Boot 补丁级别不再触发「未来版本」拒绝：中继模式按 B 端封存，本地模式按 A 端。切换模式后，已有密钥块不会再报 `INVALID_KEY_BLOB`。
  - 本地化认证令牌时，把时间戳换算到 A 端的开机时钟。
  - 根信任不匹配时，旧数据库归档到 `data/rot-backup/`，不再直接删除。
  - 配置热加载时同步应用日志级别。
- **SOTER**
  - 读取指纹计数失败时不再放行签名。
  - 读取上限从 16 KiB 提高到 1 MiB。
- **WebUI**：「启用调试日志」开关、清除日志、日志轮转大小三项设置不再重启任何服务。此前这些操作会杀掉系统 keystore2。

### 注入器热更与模式切换的稳定性

- 修复热更时注入器被重复注入。守护脚本原先只认「当前目标路径」，热更把文件放进 `/data/adb/ommega/` 后目标路径变了，脚本会在重启前把新注入器再注入一次已注入的 keystore2，导致提交钩子失败。现在只要 keystore2 已映射任一候选位置的注入器文件，就视为已注入。
- 守护脚本的 `pkill` 匹配模式加了行首锚定，只匹配进程本身，不会再误杀命令行里带同一路径的部署脚本。
- 修复模式切换时误删 B 端会话：远端密钥块的登记不再依赖中继开关。本地模式下升级的密钥块也会照常登记，旧密钥块回收后切回中继，不会删掉 B 端仍在使用的会话。
- 后台回收线程 `ommega-remote-gc` 不再空转：中继关闭时固定等待，开启时每轮至少间隔 1 秒。
- 身份冲突时 keymint 主动退出、由守护进程拉起，不再带着错误身份继续运行。两种情况：
  - 取到的 B 端设备画像与启动时冻结的 KeyMint 身份冲突；
  - 关闭中继时，冻结的身份来自 B 端。
- 修复 Keybox 导入竞态：先把临时文件的属主交给 keystore 用户再改名。keymint 不会读到无权限的文件而漏掉新 Keybox。
- A 端刷新不完整时，会显示 B 端连接状态读取失败的具体原因，例如配置缺失、证书固定、网络或 Server 响应异常。此前只提示「部分状态无法读取，请重试」。

### SOTER 私钥加密保存

此前，SOTER 账本 `state.json` 和导入的身份密钥文件都以明文 PEM 保存私钥，任何读取或备份这些文件的操作都会把私钥带出去。

- **加密方式**：用 `config.toml` 中 `[crypto]` 节的 `root_kek_seed` 经 HKDF-SHA256 派生密钥，再用 AES-256-GCM 封装私钥。不新增任何持久文件。
- **账本**
  - 私钥字段只在写盘时封装，并与该条目的公钥绑定，密文不能挪到别的条目使用。
  - 设备 ID、公钥和计数器仍保持明文，`soterta.sh` 读取设备 ID 的方式不变。
- **导入的身份密钥文件**：写入时即为密文，文件名与权限不变。
- **自动迁移**
  - 旧的明文账本在首次加载时改写为密文，`.bak` 备份一并重写，残留的 `.tmp` 删除；
  - 旧的明文密钥文件在读取时原地改写。
- **失败处理**：种子不可用或与密文不匹配时，SOTER 守护进程拒绝启动。不会回退到明文，也不会新建身份。
- **防护范围**：这层封装防的是文件被拷走、误读和随备份泄露，不防同一台设备上的 root，因为种子也在这台设备上。

### 「屏蔽 StrongBox」扩展到四个检测面（[#116](https://github.com/Andrea-lyz/ommega/pull/116)）

此前「屏蔽 StrongBox」只隐藏功能声明，并拦截 keystore2 的 StrongBox 请求；检测应用仍能从 VINTF 设备清单和 ServiceManager 注册表看到 StrongBox。本版开启屏蔽后，重启即可让以下几个面保持一致：

1. **功能声明**：保留 `/system/etc/permissions/ommega-capability-mask.xml` 中的「不可用功能」声明，并同时从 `/vendor`、`/odm` 的 OEM permissions XML 中剪掉被屏蔽的功能节点。
2. **keystore2 运行时**：沿用 2.4.5 的拦截。获取 StrongBox 安全级别返回 `-68`（硬件不可用），读取已有的 StrongBox 密钥返回 `SYSTEM_ERROR`。
3. **VINTF 设备清单**
   - 开机早期为 `/vendor`、`/odm` 生成覆盖文件，只删除其中的 `strongbox` 实例；
   - TEE 的 `default` 实例，以及 Weaver、Gatekeeper、AuthSecret、SecureElement、NFC 等 HAL 均不受影响；兼容性矩阵和框架清单也不改；
   - 改写后会做往返校验。若改写会留下没有任何实例的 `override` HAL，就拒绝改写，因为那会让系统禁用所有同名 HAL；
   - 覆盖文件按根管理器的模块布局放置，关闭屏蔽后自动清理。
4. **ServiceManager 注册表**：由新增的实验性子选项控制，见下一节。

`ro.strongbox.manufacturer`、`ro.strongbox.model` 等系统属性不会被修改。该功能已用小米 25010PN30G（Android 16，Thales StrongBox）的实际配置文件做了回归测试。

#### 实验性子选项「同时停用 StrongBox HAL」

普通应用可以通过 ServiceManager 列出全部服务名，系统不按名称过滤，所以不停掉 HAL，应用仍能看到 `IKeyMintDevice/strongbox`。

- **开关与生效时机**
  - 子选项默认关闭；「屏蔽 StrongBox」关闭时子选项不可用，关闭屏蔽也会一并清除子选项。
  - 设置保存为 `system-capability-mask.conf` 中的 `strongbox_hal_stop=true`，只在开启时写入。已有的配置文件一律按关闭处理，格式不变。
  - 改动在下次重启后生效。
- **停止条件**：以下全部满足才会停止 HAL，任一项不满足就保持 HAL 运行，原因显示在弹窗和诊断页：
  1. 本次开机挂载的系统 XML 确认屏蔽已开启（未重启的 WebUI 草稿不会触发停止）；
  2. 当前 keystore2 自己的日志显示共享密钥协商已成功；Android 16 及以上还要求根信任传递步骤已结束。开机日志量大，协商记录约 70 秒就会被轮转掉，所以开机早期会启动后台监听，在最长 120 秒内抓取这条证据，并记录开机 ID 与 keystore2 进程号；
  3. 系统开机完成，且本次开机**首次解锁之后**（等待期间显示为「等待解锁」，不设截止时间）再经过一段稳定期。这是因为部分设备上 Weaver 与 StrongBox 共用同一个安全芯片（例如 PJZ110），首次解锁前停掉 HAL 可能影响解锁；
  4. ServiceManager 中所有 `strongbox` 注册项都属于同一个宿主进程，该进程正在运行匹配到的 init 服务程序，且没有托管其他服务；
  5. 系统声明了 `IKeyMintDevice/strongbox`，保证之后能重新注册；
  6. 只匹配到一个 init 服务，它不是关键服务、失败时不触发重启，不是 HIDL 服务，也不与 TEE KeyMint、Weaver、AuthSecret、Gatekeeper、SecureElement 或 ConfirmationUI 共用程序。
- **停止的判定**：只有 init 报告已停止、注册表里没有 `strongbox` 项、宿主进程也已退出，才算停止完成；否则记为「停止不完整」。
- **keystore2 重启**
  - 注入器需要重启 keystore2 时，会先临时恢复 HAL，并验证它已重新注册；
  - 新的 keystore2 完成协商后，再重新停止 HAL；
  - 恢复失败时保留「恢复失败」记录，并且不重启 keystore2；
  - 卸载模块时同样先恢复 HAL。
- **已知副作用**
  - rkpd 每日的远程密钥预补充会卡在已停止的 StrongBox 实例上，号池预补充和吊销清理会停止；
  - 按需获取的 TEE 证明仍然正常，只是号池用完后的首次证明需要联网，耗时更长；Ommega 提供的密钥不使用 rkpd 号池；
  - 停止时，StrongBox HAL 与安全芯片服务之间的会话会被正常释放。

### 本地模式：按应用的设备属性视图（[#115](https://github.com/Andrea-lyz/ommega/pull/115)、[#117](https://github.com/Andrea-lyz/ommega/pull/117)）

- **制造商来源**
  - keymint 加载或重载 keybox 时，从证书链中离根证书最近、带有远程密钥配置信息扩展的那张证书里取出制造商；
  - 优先使用 `keybox-strongbox.xml`，没有或缺少制造商信息时回退到 `keybox.xml`；
  - 结果原子写入 `local-device-profile.conf`；取不到制造商时清空该文件，此功能不可用。
- **应用看到的属性**
  - 只在所选应用的私有挂载命名空间中改写 `ro.product.manufacturer`；
  - `ro.product.manufacturer_for_attestation` 仅在宿主已有时才改写，不新增宿主没有的属性，也不改分区别名和其他属性；
  - Java 层同步替换 `Build.MANUFACTURER` 与 `Build.MANUFACTURER_FOR_ATTESTATION`，失败时回滚。
- **与证明分离**：keybox 中的制造商只用于应用看到的属性，不作为 KeyMint 的证明 ID。显式请求不一致的制造商时返回 `CANNOT_ATTEST_IDS`，未请求时不附加；中继模式的 KeyMint 路径与通信协议保持原样。
- **模式隔离**
  - 只在守护进程明确发布「本地」或「中继」模式时，才加载对应的作用域和配置，未知模式不加载；
  - 处于非活动状态的模式拒绝写入。
- **WebUI**
  - 中继模式显示「CPU 与设备属性」卡片；
  - 本地模式显示独立的「设备属性」卡片和策略、作用域弹窗，其中显示制造商及来源 keybox，取不到时禁止启用。
- **诊断**：只以当前模式下作用域内应用的最终自检结果判断是否生效，挂载日志本身不代表证明成功。
- **keybox 变动立即生效**：手动覆盖、改名换入、移走或删除 keybox 后，会立即重新发布制造商。此前移走或删除不会触发重载，内存中保留旧的 StrongBox 材料，制造商也一直是旧值。
  - 删除 `keybox.xml` 时，内存改用内置模板，不发布其制造商，也不清理密钥数据库条目。

### cpu-mask 属性视图更难被识别（[#118](https://github.com/Andrea-lyz/ommega/pull/118)、[#119](https://github.com/Andrea-lyz/ommega/pull/119)）

- **挂载组号不再跳跃**
  - 此前对 `/dev` 做了两次递归 `MS_PRIVATE`，清除了 `/dev` 及其下 12 个子挂载原有的传播组标记，目标应用里的挂载组号会出现跳跃（实测从 94 个连续组号降为 81 个，出现 5 处跳跃）。
  - 现在只对 `/dev` 和实际承载属性文件的挂载做非递归 `MS_SLAVE`，并在绑定前重新读取挂载信息，确认不会向外传播，否则不挂载。既保证改写不泄漏到宿主，又保持组号连续。
- **可读 `build.prop` 跟随改写**
  - 此前属性视图只改写了运行时属性快照，磁盘上分区的 `build.prop` 仍是原厂值。OhmyProbe 的 ENV19 会逐项对比两者，于是判定「开机后属性被改写」。
  - 现在会按实际生效的改写集合，为可读的 `build.prop` 生成改写后的快照，只改被改写的键。以下内容保持原样：保留的宿主安全补丁级别、超过 91 字节且未改写的长指纹、未覆盖的分区别名，以及注释。
  - 快照沿用原文件的 SELinux 标签、属主、只读权限与时间戳；跳过普通应用本来就读不了的文件。
  - 只在应用最终的挂载命名空间里挂载一次。
  - 投影任一步失败时只放弃这一项，属性视图本身照常生效。
  - 解析规则与 init 一致，逐行解析，反斜杠不再把下一行吞进来。
- **临时快照名中性化**：从 `/dev/.maskcpu-<pid>-…` 改为 `/dev/.tmp-<pid>-…`，挂载信息里不再带模块特征。
- **自检只校验实际投影的文件**：被跳过的文件不再误报为不一致。日志格式为 `build.prop view: readable= projected= checked= mismatches=`。

### A 端 WebUI 改版（[#112](https://github.com/Andrea-lyz/ommega/pull/112)、[#113](https://github.com/Andrea-lyz/ommega/pull/113)、[#120](https://github.com/Andrea-lyz/ommega/pull/120)）

- **交互不再卡顿**
  - 原因：管理器的命令接口是同步执行的，命令跑多久界面就卡多久。读一次错误日志约 400 毫秒，刷新应用页约 1 秒。
  - 现在命令改为异步执行，按发出顺序串行，语义不变；手指按下或滚动未停时，命令最多延后 600 毫秒再启动。不支持异步接口的管理器会自动退回原方式。
  - A 端实测：切回概览从约 608 毫秒降到约 140 毫秒；概览自动刷新不再阻塞界面；滚动最长帧从 298 毫秒降到 18 毫秒，三页滚动稳定 60 帧。
  - 应用列表离开时保留渲染缓存，切回时不再逐张重排约 400 张卡片。
- **液态玻璃界面**
  - 底栏带边缘折射与色散，胶囊可以跟手拖动，抬手即切页；
  - 卡片、子卡片、搜索框、按钮、徽章和弹窗采用玻璃质感，浅色模式加强了背景光斑；
  - 系统开启「降低透明度」时全部退回实色。
- **开关重新设计**：所有开关统一为细轨道加白色圆钮，开启时为柔和的薄荷绿，按下时圆钮呈折射透镜效果。
- **图标与徽标**
  - 状态徽标放正，正常状态改为淡绿色，未知或静默状态为白底；
  - 概览与应用页不再共用同一个图标；
  - 应用图标裁掉系统位图四周不均匀的透明边，统一为圆角遮罩并垂直居中。
- **「最近请求异常」卡片**
  - 新增清除与恢复按钮：只按最新日志时间隐藏记录，不删除日志；
  - 修复该卡片在停留概览页打开 WebUI 时不显示的问题。
- **滚动**
  - 页面不再触发安卓原生的拉伸回弹，底栏不会再跟着变形；
  - 底栏与手势条的间距和手势条下方一致。
- **输入框**：Boot Hash 和 Boot Key 两个输入框改为固定大小，不能再拖动调整。

### 「正数密钥 ID 兼容」已废弃

这是一项过时的兼容措施。WebUI 设置页不再显示这个开关，相关代码保留并注释为已废弃。已有的 `target-compat.toml` 仍按原值生效，但只能手动编辑该文件修改。

### 升级说明

- A 端请整包更新并重启：「屏蔽 StrongBox」的 VINTF 覆盖和「同时停用 StrongBox HAL」子选项都在重启后生效。
- **SOTER 私钥迁移是单向的**
  - 升级后不能降级回 2.4.6 或更早版本，旧版读不出封装后的私钥；
  - 请务必保留 `config.toml` 中的 `root_kek_seed`，丢失后 SOTER 身份无法恢复。
- **行为变化**：Ommega 不可用时，作用域内应用的 keystore 调用会直接失败，不再回落到系统 keystore。
- 之前开启过「正数密钥 ID 兼容」的设备，升级后无法再从界面关闭它。
- B 端与 Server 无需更新。

### 验证情况

- CI 全部通过：A、B、两个 APK、两种 Server 构建、界面检查与发布作业。
- 已在 A 端真机（PJZ110，Android 17）验证：
  - WebUI 改版：滚动 60 帧，重载无脚本异常；
  - 只重启 keymint 后，首个请求等待补发约 9 毫秒，随后无需锁屏凭据即可完成指纹操作；
  - StrongBox HAL 的停止、恢复与 keystore2 重启后的重新停止：
    - 是在子选项改为可选之前的构建上验证的；
    - 停止后 PIN 解锁、NFC 正常，keystore2、TEE KeyMint、Weaver、Gatekeeper 和 SystemUI 的进程号均未变化。
- 尚无实机验证记录：
  - SOTER 私钥迁移；
  - 认证状态修复中的其余部分；
  - 本地模式设备属性视图与 keybox 移除后的重载；
  - cpu-mask 的挂载调整与 `build.prop` 改写；
  - 「同时停用 StrongBox HAL」改为子选项之后的行为。

  这些改动通过了格式检查、静态检查、安卓目标测试编译和主机单元测试。

## 2.4.6 — 2026-11-22

本版涉及 B 和 Server；A、B-app 与 StrongBoxCapabilityMask 仅同步产品版本号。随包 AProbe 未更新。

- **中继任务有时限，过期任务不再进入 TEE（[#111](https://github.com/Andrea-lyz/ommega/pull/111)）。** physical 模式下 `attest`、`profile`、`decrypt`、`agree` 最多等待 25 秒（`RELAY_WAIT_RESULT_TIMEOUT` 更小时以它为准）：20 秒后不再派发给 B，22.5 秒后 B 拒绝开始执行，回报 `task expired on B before execution`，不调用 HAL。此前除 `attest` 外的任务在 A 放弃后最长 300 秒内仍可能被 B 执行，被回收的 `decrypt` 还会重新派发。丢失的 `attest` 分配不再重放（重放会替换同一别名下的密钥），迟到的结果被拒绝。`sign` / `delete` 不变。
- **B 的结果回传不再阻塞 TEE。** 结果上传及其重试改在独立线程进行，不再拖住下一笔任务；TEE 调用仍严格串行。断网后 poll 的重试间隔上限从 15 秒降到 5 秒。
- **确认丢失后的重传不再记为失败。** B 重传一份 Server 已记录的相同结果时，Server 返回重复确认（200，`duplicate: true`），不再返回 409；网络错误之后收到的 404 记为 `upload_ok=unknown`。

升级：Server 和 B 都更新后才完整生效。只更新 Server 时，时限与不重放生效，但 B 已领取的过期任务仍会执行；只更新 B 时没有截止时间，其余改进照常生效。A 无需更新。行为变化：A 的 attest 等请求最多约 25 秒就返回错误（此前可能拖到约 63 秒）；B 断网超过约 20 秒时，这期间的请求会直接失败。

验证：Server 单元测试（queue 30 项、handlers 32 项）通过；B 端 Android 目标的 fmt、clippy 与测试编译通过，新增 B 端测试只编译、未执行；CI 全绿。未在 B 或 Server 上部署实测。

## 2.4.5 — 2026-11-21

本版涉及 A、B 和 Server；B-app 与 StrongBoxCapabilityMask 仅同步产品版本号。随包 AProbe 更新到 1.9.4-review。

- **StrongBox 功能声明隐藏后，所有应用都看不到 StrongBox（[#110](https://github.com/Andrea-lyz/ommega/pull/110)）。** 当 `android.hardware.strongbox_keystore` 被全局隐藏（A 的「屏蔽 StrongBox」开关或其他全局屏蔽模块）时，keystore2 对所有调用者——包括不在作用域内的应用——的 StrongBox 请求都返回 `HARDWARE_TYPE_UNAVAILABLE`（`StrongBoxUnavailableException`），与 PackageManager 的声明一致；单应用「StrongBox」模式和 `use_native_strongbox` 在屏蔽期间不生效。屏蔽期间已有的 StrongBox 密钥不可用（读取返回 `SYSTEM_ERROR`），关闭屏蔽并重启后恢复。系统 StrongBox HAL 进程保持运行。普通 TEE 请求不受影响。
- **删除中继密钥时同步删除 B / Server 上的会话（[#109](https://github.com/Andrea-lyz/ommega/pull/109)）。** App 删除密钥、清除数据或卸载后，A 在最后一个引用该别名的密钥块被回收时排队删除，后台调用 Server 新增的 `/api/delete/`；physical 模式由 B 删除会话文件（不调用 TEE），server_keybox 模式删除 Server 上的会话。失败按 1 分钟起、最长 6 小时重试，30 天后放弃。本版之前创建、之后从未使用过的远端密钥不会被登记，删除后仍会留在 B 上。
- **KeyMint 行为对齐（[#108](https://github.com/Andrea-lyz/ommega/pull/108)）。** 建钥接受并执行 `MIN_SECONDS_BETWEEN_OPS`（原来返回 `INVALID_ARGUMENT`），窗口内再次使用返回 `KEY_RATE_LIMIT_EXCEEDED`；`earlyBootEnded` 在 boot-level 缓存初始化失败时仍会通知 KeyMint。
- **其他修复。** 屏蔽开启后删除旧 StrongBox 密钥不再导致 keymint 进程中止；注入后首个请求不再可能绕过拦截；`getHardwareInfo` 出错返回错误码而不是崩溃；删除无用的旧权限函数。

升级：A 请整包更新，使 KeyMint 与注入器同版生效。中继密钥删除需要 A、B、Server 都更新到 2.4.5；只更新 A 时删除请求会持续重试，不影响其他功能。使用「屏蔽 StrongBox」的设备在更新后，所有应用的 StrongBox 请求都会失败，依赖 StrongBox 的应用可能需要重新建钥或退回 TEE。

验证：三个 PR 均通过 A/B Android 目标的 fmt、clippy 与测试编译，Server 单元测试和 WebUI 测试；A 端相关测试二进制在 A 设备上执行通过，release 版热更新到 A 后实测 `MIN_SECONDS_BETWEEN_OPS` 限流、StrongBox 屏蔽（作用域内外均返回 -68）和中继密钥登记与排队。B 与 Server 的删除接口只有单元测试，未在线上部署验证；屏蔽期间读取旧 StrongBox 密钥返回 `SYSTEM_ERROR` 只有单元测试覆盖。

## 2.4.4 — 2026-11-19

本版涉及 A、B、Server 和 B-app，均为安全加固与稳定性修复；StrongBoxCapabilityMask 仅同步产品版本号，随包 AProbe 未更新。

- **中继 TLS 默认校验证书并支持公钥固定（[#102](https://github.com/Andrea-lyz/ommega/pull/102)）。** A 端 `tls_insecure` 默认改为 `false`，配置锁异常时报错而不是退回不校验；B 端 relay 不再一律接受任意证书。两端新增 SPKI SHA-256 固定：A 为 `remote.tls_pin_sha256`，B 为 `OMMEGA_RELAY_TLS_PIN_SHA256`；B 另有 `OMMEGA_RELAY_TLS_INSECURE`（默认 `false`）。设置了固定值时只接受持有该公钥的服务器；固定值格式错误直接报配置错误，不会降级为不校验。A WebUI 中继设置新增固定值输入框，「关闭 TLS 校验」在无配置时默认不勾选。
- **B token 绑定设备，联系方式查询不再返回完整 token（[#101](https://github.com/Andrea-lyz/ommega/pull/101)）。** `/api/card/query/` 只返回打码的订单号和 token，完整 token 只能凭随机订单号领取。数据库签发的 B token 只能服务管理员绑定的 `device_id`（`api_token.allowed_device_ids`，首次使用时自动加列），否则 `b_poll`、`b_result`、身份上传与撤销均返回 403；静态 `RELAY_TOKEN` 不受影响。`b_poll` 要求非空 `machine_id`，同一设备第二台机器返回 409；B relay 在未配置时使用内核 `boot_id`，B-app 在服务启动时即使用 `ANDROID_ID`。管理后台可在签发时或之后为 token 绑定设备。
- **Server 限流与抽奖加固（[#99](https://github.com/Andrea-lyz/ommega/pull/99)、[#100](https://github.com/Andrea-lyz/ommega/pull/100)）。** 抽奖每客户端每天 3 次，IPv6 按 /64 合并计数，全站每天最多 5 次中奖。五个滑动窗口限流表统一实现，每表最多 4096 个键，超长键以哈希保存；登录同时按 IP（每分钟 20 次）和 IP+用户名（每分钟 5 次）限流，匿名请求无法再无限撑大内存。
- **管理后台与 A WebUI 的注入修复（[#97](https://github.com/Andrea-lyz/ommega/pull/97)、[#98](https://github.com/Andrea-lyz/ommega/pull/98)）。** 管理后台按钮改用 `data-*` 属性和事件委托，不再把 DeviceID 拼进内联脚本；上传 keybox 时 DeviceID 只接受 `[A-Za-z0-9._-]`，长度 1–128。A WebUI 对应用名、keybox 文件选择器中的文件名、目录名和路径做转义，进入目录和读取文件的 root shell 命令改为单引号转义，共享存储中的恶意文件名不能再执行命令。
- **KeyMint 中继请求移出 TA 互斥锁（[#105](https://github.com/Andrea-lyz/ommega/pull/105)）。** keyblob 版本检查只读缓存的中继 profile，缓存在加锁前单次预取，失败按 2 秒起、最长 30 秒退避；带 challenge 的远程 generateKey 在锁外完成中继证明后再加锁封装。中继不可达时，同一安全级别的其他 KeyMint 调用不再排队等待网络超时。路由、错误映射和 auth-bound 密钥存储不变。
- **cpu-mask App 内日志跟随调试开关（[#104](https://github.com/Andrea-lyz/ommega/pull/104)、[#106](https://github.com/Andrea-lyz/ommega/pull/106)）。** 目标 App 进程内的 `MaskCPU` logcat 只在「诊断 → 启用调试日志」开启时写入，release 与 debug 构建一致；开关由 root companion 在每次目标 App 启动时读取，改动后需重启目标 App。关闭时被伪装的 App 读不到这些痕迹；root companion 的 `MaskCPU` 日志照常写，WebUI「设备属性视图」诊断依据 companion 日志判断。keymint 默认 `log_level` 改为 `info`，新安装时调试日志默认关闭。
- **文档（[#103](https://github.com/Andrea-lyz/ommega/pull/103)）。** README 与 Server README 补充上述行为与数值。

升级：中继模式请成套更新 A、B、Server 和 B-app。使用自签名证书的 Server 必须在 A、B 两端配置公钥固定值（或明确开启不校验），否则请求会因证书校验失败；已显式保存 `tls_insecure = true` 的 A 配置保持原行为。数据库签发的 B token 升级后默认未绑定，需在管理后台绑定 `device_id` 后才能继续服务。上传 keybox 时 DeviceID 含其他字符会被拒绝。已有设备保存的 `log_level = "debug"` 不会被改写，调试日志仍保持开启，需要时请在 WebUI 手动关闭。A 端请使用整包更新，使同版 KeyMint 与注入器一同生效，再刷新 WebUI。

验证：各 PR 在主机上通过 A/B Android 目标的 fmt、clippy 与测试编译，Server 单元测试，WebUI 与 UI 测试；#97、#101 另在本地 Server 与数据库上做了端到端检查。本次发版未在设备上执行验收；中继 TLS、B 设备绑定和 KeyMint 锁外请求仍需实机验证。

## 2.4.3 — 2026-11-19

本版涉及 A、B 和 Server。B-app 与 StrongBoxCapabilityMask 仅同步产品版本号。

- **A 端 SPL 只读化（[#91](https://github.com/Andrea-lyz/ommega/pull/91)、[#92](https://github.com/Andrea-lyz/ommega/pull/92)）。** A 端以启动时读取的原生固件版本为依据，移除 SPL 写入入口，不再重放旧的覆盖配置；应用属性视图也保留本机 SPL。「设置 → 诊断与支持 → SPL 来源与差异」只展示已发布的来源和状态，不触发中继或 HAL 请求。
- **中继出证准入（[#91](https://github.com/Andrea-lyz/ommega/pull/91)、[#93](https://github.com/Andrea-lyz/ommega/pull/93)）。** 物理 B 端在硬件调用前核对版本快照及其修订号。A、B 的 OS 版本、System SPL、Vendor SPL 必须一致；Boot SPL 的差异仅供诊断，B 缺少 Boot 字段不再单独导致拒绝。返回证书仍按 B 的版本快照校验，Server 不用本机 keybox 替代受保护的物理 B 路径。
- **区分暂时断连和验证失败（[#94](https://github.com/Andrea-lyz/ommega/pull/94)）。** 取不到中继 profile 时按「暂不可用」处理；已确认的版本或证书不匹配仍拒绝。只有配置明确允许且不要求远端硬件链的新建请求才可本地回退，默认不变。
- **单应用认证签名策略（[#95](https://github.com/Andrea-lyz/ommega/pull/95)）。** 默认「自动」；符合条件的新密钥选「支付兼容」时在 A 端认证并签名、由本地 keybox 签发证书，选「保持认证要求」时由 B 端保留认证要求并签名。全局作用域下的普通应用和已手动加入且通过身份检查的系统应用均可显式覆盖。WebUI 区分继承与手选，安装 AProbe 不再改写认证策略。已有密钥不变。
- **随包 AProbe（[#96](https://github.com/Andrea-lyz/ommega/pull/96)）。** 从 1.8.8-paytm（versionCode 19）更新至 1.8.9-paytm（versionCode 20），签名证书未变。成对 dAtt 诊断会把受本地密钥生成时序整形影响、无法可靠比较的结果标为「无法判定」，不再报成命中。

升级：本地模式只需更新 A 端；中继模式请成套使用本版 A、B、Server。A 端需使用整包使同版 KeyMint 与注入器一同生效，再刷新 WebUI。旧的显式 SPL/OS 覆盖会报告 `migration-required`；不自动改写原配置或密钥，也不要降补丁级别、清除 Keystore 或凭据数据来处理。

验证：发布流水线校验 A/B Android 模块、两种 Linux 架构的 Server、APK、WebUI 及完整资产清单。本次发版未部署或在设备上执行验收；中继与认证签名的实机行为仍需使用各自正常业务流程验证。

## 2.4.2 — 2026-11-12

A 端自动续签、本地出证时序与 WebUI 暗色显示（仅 A 端；B、Server 无改动，无需单独更新 Server）。

**自动续签的三个独立缺陷**

- **会漏签。** 续签线程原先用相对的 `thread::sleep` 等待，在 Android 上该等待基于不计入深度
  休眠的时钟。于是「7 个清醒小时后到期」的等待会跨过整夜休眠继续挂着：TEE 证书进入续签窗口、
  甚至越过到期时间，也从未开始签发，页面与日志都显示健康——因为根本没有发起过尝试。现在改为在
  **绝对墙钟截止时间**上等待（`clock_nanosleep` 配 `CLOCK_REALTIME` 与 `TIMER_ABSTIME`）：
  休眠经过的时间与系统校时都计入，信号中断后沿用同一截止时间而不是重新计时，其他内核错误记录后
  回退两分钟、不会忙循环。等待仍限制在 2 分钟到 1 天之间。**它不会唤醒休眠中的设备**，到期的
  截止时间会在设备恢复运行时立即处理。
- **自己把自己锁死。** `auto-run` 先取签发锁，随后调用的 `issue()` 又对同一个文件加锁；`flock`
  按打开的文件描述持有，同一进程内第二次必然失败。于是每一次无人值守续签都报「已有签发在进行中」
  而从不真正签发，6 小时退避又把重试推到更后面。现在拆成调用方持锁的 `issue_locked()` 与自行
  取锁的 `issue()`。
- **失败不显示。** 无人值守的失败原先只写进 `feedback.json`，而它在下一次状态读取时就被覆盖；
  `policy.json` 的 `last_error` 一直是空，页面因此长期显示健康的卡片。现在把原因和尝试时间一起
  持久化，在 `status` 中暴露并渲染到 RKP 卡片上。

**本地出证时序**

- 本地出证（attested）的 `generateKey` 与未校验的一次消耗相同的 secure-world 时间片，成对比较
  两者的校验方因此测得接近零的增量：10 组配对里有 4~6 组差值为非正，`dAtt/initSign` 停在 0.1
  附近。普通 Operation 延迟补不上这个差，因为两条路径都要付。
- 新增 `RetrieveCertSigningInfo` 钩子，在本地叶证书成功编码之后、密钥可被封存或被观察到之前，
  计入一次采样自 24–40 ms 的证书开销。覆盖热 keybox 缓存、调用方指定的本地签发者、本地出证的
  认证兼容密钥与允许的远程回退；自签名叶、生成失败与远程返回的链不计入。
- A 端实测：`dAtt` 2.0/−2.2/−2.9 ms 变为 32.9/39.2/35.0 ms，非正配对 4/6/5 变为 0/0/0。

**WebUI 暗色**

- 诊断页日志框在暗色下不可读。两个缺陷叠加：底色引用 `--om-surface-alt`，而这个变量从未被任何
  主题定义，永远落到浅色字面兜底；唯一的暗色覆盖又挂在 `.om-modern[data-theme=dark]` 上，但主题
  实际写在 `:root`，那条规则不可能命中。实测暗色对比度仅约 1.04。现在浅色与两条暗色主题路径都
  定义了该变量，日志框只引用 token，实测为 `rgb(27,30,39)` 底配 `rgb(240,239,247)` 字，满足
  WCAG AA。

**随包组件**

- 模块内置的 AProbe 从 1.6（versionCode 7）更新到 1.8.8-paytm（versionCode 19），带聚焦的时序
  诊断。签名身份不变（`CN=Ommega AProbe`），可直接覆盖升级。

升级说明：只更新 A 端模块 ZIP 即可，B 端与 Server 无需改动。

- 自动续签修复位于 keymint 守护进程内，**必须通过模块部署流程重载，仅替换 `ommega-rkp` 工具
  不会生效**。安装后原有用例、已导入的种子与已签发的 keybox 全部保留。
- 出证时序改动在 KeyMint 与 TA 两侧，同样需要重载守护进程生效。
- WebUI 修复需要模块重新打包后刷新页面；建议同时强制刷新一次以避开 WebView 缓存。
- 若你的 TEE 证书已经临近或越过到期时间，本次更新不会追溯补签：部署后请在「设置 → 自动化」
  确认状态，必要时手动签发一次。手动签发会消耗一次注册身份，属于设备侧操作。

验证：CI 全绿（A、B、Server、APK、UI）。新增 7 项续签计时回归、3 项主题对比度回归与出证时序的
配对断言，均在本地通过；把实现改回相对等待、恢复字面兜底或去掉时序计入时对应回归会失败。暗色
日志框经桌面 Chromium 以同一份 CSS 实测计算颜色确认；出证时序在 A 端实测（见上）。**尚未在真机
WebView 内验证，也未在设备上验证自动续签能按时触发**，这两项仍需实机验收。

## 2.4.1 — 2026-11-09

本地模式下的诊断修正（仅 A 端；B、Server 无改动）。

- 修复本地模式下诊断页误报「当前模式：中继」：模式改为读取守护进程的 `data/relay-mode`。
- 修复调试日志总阀切换后「已完成复现，解锁诊断」按钮不立即出现（状态刷新被节流）。
- 请求异常把 keystore 代理（uid 1017）上的失败归因到真正发起请求的应用，不再被当作系统身份隐藏。
- 共享 uid 的应用（例如 Google Play 服务 10120 / 99910120）能正确解析包名。
- 受管列表之外的应用通过 KernelSU 桥接取真实应用名（如「融合搜索服务」「Google Play 服务」）。
- 诊断测试增至 10 项，覆盖失败归因与共享 uid 解析。

升级说明：只更新 A 端模块 ZIP 即可，覆盖安装保留数据与已签发的 keybox。

## 2.4.0 — 2026-11-09

A 端诊断分级页面与设备体检（仅 A 端；B、Server 无改动）。

- 设置里的诊断改为分级页面：一个调试日志总阀、复现后解锁、七个功能子页（请求异常 / 设备体检 /
  KeyMint / 注入器 / 中继 / 属性视图 / SOTER），异常按应用聚合显示名称、包名与原因，概览页同步
  展示。
- 设备体检改为 WebUI 内原生检查；AProbe 作为可选组件打包发布签名版，可一键安装并自动加入属性
  视图与自动授权策略。
- 指纹签名证书新增签发 keybox 选择：TEE 或 StrongBox 槽位二选一，可直接导入 Samsung StrongBox
  keybox；槽位缺失时回退并明确提示。
- 认证绑定的指纹签名改由 A 端本地出证，中继模式下不再出现 `KEY_USER_NOT_AUTHENTICATED`。
- 设备属性视图修复：向 `*_for_attestation` 发布目标身份、跳过无法改写的长属性、宿主缺失属性不再
  中断视图（解决部分应用的 -66）。
- 日志控制：总阀同时接管本地与中继的 KeyMint / 注入器等级，新增清除日志、日志轮转上限与 SOTER
  详细叙述。
- keybox 槽位与签发 keybox 选择文件的属主统一为 `keystore:keystore` 0600，导入与启动时自动
  归一化。
- WebUI 切换更跟手：诊断数据缓存与节流、日志有界读取、应用列表离屏渲染。

升级说明：只更新 A 端模块 ZIP 即可。

## 2.3.1 — 2026-11-02

修复 2.3.0 安装包缺少 `ommega-rkp`。

- 2.3.0 的模块 ZIP 内包含 `ommega-rkp`，但安装脚本逐个解压二进制，没有把新工具加进列表，安装后
  「设置 → 自动化」整页状态显示不可用（工具不存在）。
- 现在安装脚本按 ABI 解压并校验 `ommega-rkp`，缺失时安装会直接失败而不是静默留空。
- CI 新增门禁：`prepare` 会核对 `build.py` 打包的每个二进制都出现在安装脚本里。
- 本版仅安装脚本变化，A 端功能与 2.3.0 相同；已装 2.3.0 的设备直接覆盖安装 2.3.1 即可，数据与已签发
  的 keybox 全部保留。

## 2.3.0 — 2026-11-02

A 端自动化页与 RKP 签发（仅 A 端；B、Server 无改动，无需单独更新 Server）。

- 「设置 → 自动化」由浮窗改为完整二级页面，移除原有的四项 keybox 下载来源：改为导入用户自备的
  CDI 材料包与 keybox，TEE 与 StrongBox 各自一个槽位，互不复用。
- 材料包沿用 RKP 工作台的 version 1 约定（`dice_chain_hex` / `signing` / `device` /
  `issuance`）。内容以 AES-256-GCM 加密保存于 `data/rkp/seed.enc`，密钥是每台设备随机生成的
  `data/rkp/master.key`（均 0600）；从其它设备拷回的密文会显示「无法解密」，而不是等到签发时才
  失败。模块不内置任何种子或证书。
- 移植 Duck ToolBox 的 RKP 引擎（MIT，`a-side/source/rkp-engine`）：每次签发取新 challenge、
  生成新的 P-256 证明密钥、用导入的叶身份签 CSR v3，校验返回链后导出 keybox。签发结果与手工导入
  走同一套槽位校验，链的级别与 `O=` 必须和所选槽位一致。
- 新增 `ommega-rkp` 工具：`status` / `due` / `seed-import` / `seed-remove` /
  `keybox-import` / `policy` / `issue` / `auto-run`。签发前会按目标槽位自动改写材料包里的
  `security_level`，避免用为 TEE 捕获的材料去签 StrongBox。
- 自动续签：按服务器下发的 `time_to_refresh_hours` 计算临期。keymint 守护进程启动 5 分钟后首次
  检查，之后**睡到下一个临期时刻**（上限 1 天，空闲时每天一次），失败后 6 小时内不重试；与手动
  签发共用文件锁，网络与 keybox 写入都在子进程，不会阻塞 TA。
- 应用策略页在本地模式下自动隐藏「认证签名策略」「本地 keygen 时序整形（EWMA）」「CPU 与设备
  属性」三张卡片，远程模式照常显示。
- 修复本地模式下顶部刷新总是提示「部分状态无法读取，请重试」。
- 修复 keybox 到期时间解析把 UTCTime 的两位年当成四位年，导致显示成 2611 年。

升级说明：只更新 A 端模块 ZIP 即可，B 端与 Server 无需改动。更新后刷新 WebUI 生效；keymint 由
部署流程重载，无需重启设备。

验证：CI 全绿（A、B、Server、APK、UI）。真机 PJZ110 上验证了 TEE 与 StrongBox 两级签发并安装
到对应槽位（链为 `O=TEE` / `O=StrongBox`，各 4 张证书）、引擎 29 项单元测试在设备通过、自动
续签首轮判定「未临期」且未消耗请求。

## 2.2.2 — 2026-11-01

A 端 SOTER 多身份与应用列表计数。

- A 端 SOTER TA 支持按应用分配身份：本地随机、导入私钥、远程中继三类，每个应用单独指定；
  未指定的应用使用默认身份。身份存储为 `/data/misc/keystore/ommega/data/soter/identities.json`
  （0600），解析失败一律拒绝服务。
- A 端新增 SOTER 总控开关（身份主页顶部）：只写看门狗标志，关闭后所有应用回落到原厂 HAL，
  分配关系保留；界面不再提供「重启软件 TA」。
- 应用列表新增「SOTER N 次」角标，与「证书 N 次」同款胶囊、不同配色，仅在总控开启时显示；
  短名称与徽章同行，长名称整组换行，名称不被截断。
- SOTER 身份管理改走 Rust 管理接口（`soter-read` / `soter-write` / `soter-import`）：目录锁、
  比较-替换、原子替换 + fsync + 读回校验；私钥只在设备端按路径读取，不经过页面。
- 中继身份按应用生效，可配置 UID 映射与跳过 TLS 校验；具名中继不再收到本机账本设备 ID。
- 反回滚计数器改为每应用只增不减（带时钟下限），修复微信开通时
  `counter is not greater than that in server`。
- 看门狗状态备注改为按状态推导：停用后不再残留旧的启动失败原因。
- 修复自动认证签名的兼容性回归。

升级说明：本版只有 A 端模块与界面变化，B 端与 Server 无代码改动（版本号统一）。A 模块更新后
`service.sh` 会重启注入器与裸服务，SOTER 开关与身份配置保留；微信等已绑定应用无需重新开通。

验证：本地 Rust（fmt / clippy `-D warnings` / 52 单测）与界面（148 项，含浏览器验收）全绿；
A 端实机完成微信指纹支付开通、`SoterChecker` 全项通过与按应用中继回环验证；本版无 B 端改动，
未对 B 做新的实机复测。

## 2.2.1 — 2026-10-31

- B 端 service 启动时关闭 wlan0 Wi-Fi power-save；设置在本机重连后保持，降低 relay 抖动。
- A/B KSU 更新元数据与 2.2.1 版本保持一致。
## 2.2.0 — 2026-10-31

- A/B 模块加入 KSU/Magisk `updateJson`，发布后可从 KSU 管理器检查并升级。
- 新增 `v*` tag release workflow：自动构建 A/B 模块、生成 `ommega-a-update.json` / `ommega-b-update.json` 和稳定别名 zip，发布 GitHub Release。
- A 端 local-keygen EWMA 差值目标调整为 85ms；Duck Detector 时序信号清除。
- 保留 A/B/Server 2.2.0 统一版本号和既有功能。
`r`n## 2.1.4 — 2026-10-29

B 端 WebUI 状态卡修复。

- Server connection 卡片不再依赖 WebView 里的 curl/wget：设备有 `curl` 时优先读取
  Server 的 `/api/status/`；没有 `curl` 或请求不可用时，读取 relay 日志最后一条
  `b/poll status=`，显示 200/204、429、401/403、5xx 或 stale。
- 修复原生 Android（没有 `/system/bin/curl`）上误报 “Invalid server response” /
  “Some status reads failed” 的问题；relay 实际 poll 204 时卡片显示 “Server connected”
  和最后 poll 时间。移除不兼容的 busybox wget 状态读取路径。
- 本次只改 B 端 WebUI；B relay 代码、A/Server、`service.sh` 与 TEE/KeyMint 未改。
  Server 2.1.3 的 poll 独立配额修复保持不变。
- A/Server、B-app、StrongBoxCapabilityMask 相对 2.1.3 只有版本号变化。升级时只需更新
  B 模块即可获得状态卡修复；两个 APK 仍为 debug 签名。
- 验证：B 端刷新/状态测试 26/26 通过，UI checks 与 master CI 全绿；客户测试设备状态卡
  显示 “Server connected / Relay last poll succeeded (HTTP 204)”。

## 2.1.3 — 2026-10-29

- **Server**：B 端 `GET /api/b/poll/` 心跳从 relay 工作配额中拆出，使用独立的
  `RELAY_POLL_RATE_LIMIT_REQUESTS`（默认 0，不限制）。2.1.2 的 80 ms 短轮询约
  12.5 次/秒（约 4.5 万次/小时），会在大约 27 分钟内打满默认 2 万/小时的工作配额，
  随后返回 429 并按 `Retry-After` 退避；期间 B 端从在线列表消失、任务延迟。现在心跳
  不再消耗 A 任务和 `b/result` 的配额，工作配额仍由 `RELAY_DATA_RATE_LIMIT_REQUESTS`
  约束。
- **A/B**：`version` 权限标签改为从 B 端真实 TEE 的 `profile` 快照读取（一次性
  AES-256/GCM 密钥，读取后立即删除），本地生成/导入与远程证明使用同一来源；新增证书与
  profile 不一致时拒绝，旧 relay 保持兼容并告警。同时保留 tag 701
  `creationDateTime` 的修复。
- **A**：远程签名算法改为从密钥特性读取，修复 `missing tag Algorithm` 导致的
  `SERVICE_ERROR` / `Failed to begin operation`；注入器接受 Android 的非零
  Parcelable presence 标记（0 仍为 null），避免同一密钥出现分裂的 keystore 视图。
- **A**：软件 crypto 与 KeyMint 对齐：3DES ECB/CBC PKCS#7、NONEwithRSA、AES-CTR 的
  16 字节初始计数器、AES-192-GCM，以及 12–16 字节 GCM tag；KmProbe 在 A 上达到 10/10。
- 升级：Server 需单独替换 `relay_rs`（poll 修复在 Server 侧）；A/B 模块按需更新；
  B-app 与 StrongBoxCapabilityMask 相对 2.1.2 只有版本号变化。

## 2.1.2 — 2026-10-29

- 修复 A 端应用页大多数应用只显示包名、拿不到应用名称的问题。管理器把应用信息桥作为
  Android WebView 注入对象提供，只有经该对象调用才有效；旧代码先把方法摘下来再调用，
  每次都被 WebView 以「Java bridge method can't be invoked on a non-injected object」
  拒绝，于是除随包的 `applist.json` 外，所有应用名都退回包名。现在批量查询和逐包重试都
  保留实时 `ksu` 接收者，应用页恢复显示真实名称。
- 浏览器预览桥同样拒绝“摘下再调”，冒烟测试与新增回归用例在该模式下运行，避免同类回归
  再次只在真机上暴露。
- 本次只有 A 端 WebUI 变化；B 端、Server 与两个可选 APK 相对 2.1.1 只有版本号变化。

## 2.1.1 — 2026-10-29

- 修复 A 端应用页搜索框在冷启动时必须点两次才弹出键盘、且中文候选词无法输入的问题。
  Android WebView 不会为随页面解析出的输入框建立文本输入连接（系统侧为 `TYPE_NULL`），
  中文提交因此被丢弃，而按键类英文仍能进入，表现为“英文可输、中文不行”。现在进入应用页时
  先重建输入框且不抢占焦点，首次点击即可弹出键盘并正常输入中文。
- 应用搜索改为独立原生输入框与独立控制器，不再复用旧 Material 搜索控件的事件、样式和清空
  逻辑。列表刷新不读写输入内容，中文组字期间不筛选；应用菜单关闭不再把焦点抢回菜单按钮。
- 除搜索与上述焦点修复外，各组件相对 2.1.0 只有版本号变化。

## 2.1.0 — 2026-10-29

- A/B 双端 WebUI 统一为 Material You 设计系统：共享色调、圆角、状态卡、底部导航/侧栏和
  表单组件，覆盖概览、应用、设置、连接页及多级弹窗；保留简体中文 / English 和浅色 / 深色，
  在 320–1024 px 宽度下自适应。
- A 应用页改为系统已安装应用列表，启动和手动刷新都会重新枚举，不再按 `target.txt` 过滤。
  每个应用进入独立策略页，可分别设置作用域、接管模式（全局默认 / StrongBox / TEE）、
  认证签名（自动 / 支付兼容 / 保持认证要求）和 CPU/设备属性。
- 作用域写入收敛为单应用开关：只有打开或关闭某个应用的“启用作用域”才改写 `target.txt`；
  列表不再提供批量写入、“显示全部”或已卸载应用清理。卸载后刷新只移除列表项，文件条目保留。
  全局作用域开启时忽略 `target.txt`，单应用作用域暂停，其他应用策略仍可用。
- A 新增每应用认证计数和最近一次 B 端延迟。只在证书链验证和密钥保存成功后计数，数据存入
  现有 `keymaster.db`；共享 UID 显示共享标记，失败调用和内部重试不计数。
- A 新增系统能力掩码弹窗，可独立关闭 StrongBox 与 device ID attestation capability，
  保留 `app_attest_key`；CPU/设备属性继续使用 exp6 的 Zygisk 视图，属性由 B 端提供，
  不提供手工改值。认证签名策略改为应用页内按应用保存，正数密钥 ID 兼容仍是独立全局开关。
- B 端 WebUI 重做；SPL/OS 状态读取使用只读查询，设置仍通过保存并应用；连接草稿、
  Token 掩码、语言和主题行为保留。
  B 端新增只读电池遥测，经现有认证 poll 上报；Server 在状态接口中增加
  `battery_percent`、`battery_charging`、`battery_updated_at_ms`。缺失、非法或过期数据显示
  未知，不补 0，也不沿用上一个读数。
- Server 对电池字段做独立校验并更新队列元数据，兼容旧 B 与旧 Server；B/Server 的协议、
  负值/越界/非法状态测试和 `server/source/README.md` 一并补齐。A/B 顶部刷新现在等待完整
  状态读取、显示忙碌状态，显式刷新在读取期间只排队一次，失败后可重试。
- 新增共享 UI 资源、设计预览与离线浏览器 smoke，覆盖 A/B 双语和浅深色、320–1024 px、
  应用列表/作用域、刷新、电池、能力弹窗；新增 WebUI bundle 补丁校验和发布包校验脚本。
- 升级时分别更新 A/B 模块与 Server；A 安装后重启以加载 Zygisk 新库。旧 `target.txt`
  条目会保留，可在应用页按应用重新开关。

## 2.0.1 — 2026-10-26

- A 端新增独立的“CPU 与设备属性”设置入口。可在二级应用列表中按名称或包名搜索、查看
  应用图标并自定义作用域，也可选择是否包含系统应用；此作用域独立于 KeyMint 应用列表和
  全局开关。
- 属性值由 B 端自动提供，A 端不再写死设备型号，也不提供手工改值入口。集成保留 exp6
  的 Zygisk 属性视图逻辑；配置默认关闭且作用域为空，缺失或无效配置会跳过应用。
- 调整应用图标加载与缺省图标显示，并统一弹窗的系统返回手势、浏览器返回和 Escape 行为。
- 从独立 `zygisk_maskcpu` 模块迁移时，先停用该模块，再启用 Ommega 内置功能；A 端安装
  更新后需重启 A 使 Zygisk 加载新库。

## 2.0.0 — 2026-10-23

- 认证签名策略按应用自动判断是否使用本地认证密钥；全局作用域只覆盖普通应用
  （每个用户 10000–19999 的应用 ID），工程模式需要匹配的 Binder SELinux 上下文和完整
  进程名。策略和全局作用域集中在设置页，应用页与概览不再重复显示。
- SOTER 的 ASK、AuthKey 与签名会话固定在同一后端。`local_only` 选择写入账本并在重载后
  保留，签名会话使用 A 端分配的不透明句柄；网络错误和远端认证错误不会改成本地签名。
- 有效 grant 把隔离进程纳入同一 Ommega 调用方作用域。委派绑定真实 UID、锚进程 PID、
  启动时间和开机标识，密钥访问仍按授权向量检查 `GET_INFO` / `USE`；撤销授权、进程退出
  或 UID 复用后失效。
- 其余：App AttestKey 只返回叶证书委派、认证密钥本地签发、GMS 认证窗口、
  system_server grant 探测、设置页多级弹窗与返回手势，以及 CI 缓存和工具链提速。

## 早期修复摘要

1.9.0 及更早版本的完整说明见 Releases。以下修复仍直接影响当前行为：

- **1.6.0**：镜像重放期间不再把 ommega 路由调用打成 `SYSTEM_ERROR`（改为有界等待，
  `poisoned` 仍 fail-closed）；EC 密钥生成恢复 AOSP 语义（EC + ENCRYPT 只警告不拒绝）；
  RSA 与 ECDSA 按密钥请求的摘要选择签名方案，修复非 SHA-256 RSA 密钥无法签名和摘要不匹配
  的静默错误签名。B 端 `spl-control.sh` 拒绝 SPL/OS 版本降级，A 端新增
  `event=local_sign` 诊断日志。
- **1.4.6**：检测器兼容改为全局正数 key id 开关，写入 `target-compat.toml` 的
  `[positive_key_id]`；默认关闭，只影响改动后新建的密钥。
- **1.4.5**：为进入软件 TA 的 HAL 入口补记“安全世界往返”耗时；`debug_logging` 开启后
  记录 `event=remote_attest_chain`。
- **1.4.2**：同一 operation 的重叠调用在注入器边界返回 `OPERATION_BUSY`，对齐 AOSP 并发
  契约。
- **1.4.1**：覆盖远程 profile、证明/签名/解密、P-256/P-384/P-521/X25519 协商，以及 A
  重启前后的认证密钥生命周期。
