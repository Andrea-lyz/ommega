# Ommega Liquid Glass 独立预览

独立预览与正式 WebUI 共用界面层。build 只生成离线预览；build:webui 通过独立的 module.jsx 入口生成并同步 A/B 正式离线资源，不包含模拟数据或预览控制栏。仅独立预览中的设备与服务器状态是模拟数据。预览不连接设备，不读取真实配置、令牌、日志或密钥，也不执行任何设备命令。

在本目录执行：

```sh
npm ci --ignore-scripts --no-fund --no-audit
npm run build
npm run preview
```

打开 <http://127.0.0.1:4182/>。`npm run preview` 只监听本机回环地址，并在每次请求时读取最新的 `dist/index.html`；生成的单文件也可以直接离线打开。首次构建会联网获取固定 revision 的上游 Liquid Glass 源码并校验 Git blob 哈希，之后只使用 `.glass/` 缓存。

`npm run smoke` 使用本机 Chromium/Edge 做离线及回环检查，并输出 `.checks/` 截图。可用 `CHROME_PATH` 指定浏览器可执行文件。

默认打开新版精简界面（首次）。在 A/B 端「设置 → 界面风格」切换精简与液态玻璃；桌面 `?compare=1` 并排查看，窄屏在顶部直接切换。`?ui=solid`、`?ui=liquid` 可指定初始风格，`&bare=1` 隐藏外框。`?mode=Full` 进入旧版对照。参见 [DESIGN.md](DESIGN.md)。

以下为旧版对照说明：桌面顶部切换 A/B 和概览场景，左侧可拖动或用方向键切换材质；右上角的预览选项可改强调色和动态光影。窄窗口直接点右上角的版本按钮。Classic 是正式 WebUI 原始样式；Lite 只叠加 CSS/SVG 材质；Full 在同一个 DOM 上启用上游 WebGL2 GlassLayer，WebGL2 不可用时降级。切换外观或材质不重建子页面；切换模块或模拟场景会重置该页面状态。

URL 参数：`?side=b` 默认打开 B 端，`?scenario=local` 使用 A 端本机概览，`?mode=Classic` 选择原始样式，`?bare=1` 隐藏外层演示镶边。子页面由 CSP 限制，无网络、表单提交、下载、外部窗口或对象嵌入；仅安装本预览的冻结 `window.ksu` 夹具。

上游来源 [bilalgursen/liquid-glass](https://github.com/bilalgursen/liquid-glass/tree/ce60ac1563d41a28db965233eeb793e6608b7774)，MIT 许可随单文件分发。 React、React DOM、lucide-react、Cal Sans、Geist 和 Geist Mono 的许可也包含在生成文件中。

## 操作与降级

底部导航既可点按，也可按住玻璃指示块拖到另一个页面；液态玻璃 WebGL 界面风格选择器也支持同样的拖动。键盘用户仍用 Tab 与方向键切换。桌面窄屏是底部 Dock，宽屏是左侧导航栏。设置搜索可输入键盘与 IME 文本，点空白处或选择结果后会回到待搜索状态。应用过滤中可见的 GlassInput 只负责显示和转发输入、组合与清除事件；正式 WebUI 的原生隐藏输入、IME 守卫、索引、空状态和搜索词仍是权威状态。

液态玻璃控件来自上游组件；无 WebGL2、降低透明度或 WebGL 上下文丢失时退回原生可读界面。预览只在本机回环或离线文件运行，不部署、不连接设备。
