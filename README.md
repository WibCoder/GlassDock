# GlassDock

GlassDock 是一款 **MIT 开源、Windows 原生、本地优先** 的 AI 编程状态与额度悬浮坞。它把多智能体实时状态和多平台额度监控放在同一个无边框玻璃界面中，目标是以透明的隐私边界替代闭源监控工具。

> **当前状态：M1 Alpha。** 当前版本使用纯离线模拟数据，尚未接入真实 Magpie、Codex、Antigravity 或 Kimi Code 账号；原生窗口交互已在作者本机手动验收，多显示器 / 混合 DPI 与真实全屏游戏兼容性尚未单独验证，暂不应视为正式替代品。

![GlassDock 紧凑胶囊预览](docs/assets/compact-pill.png)

## M1 当前功能

- Obsidian Glass 深色与 Cloud Frost 浅色磨砂主题，也可跟随系统。
- 50/50 的智能体状态与额度面板、步骤进度、双额度条和重置倒计时。
- 离线场景演练：Codex 模拟审批、Antigravity 低额度、Magpie 切池与静默休眠。
- 顶部居中、顶部靠右、任务栏上方右下角，以及自由拖拽和边缘磁吸。
- 基于实际 DOM 区域的动态鼠标穿透，支持点击面板外部自动收起。
- 系统托盘、全屏躲避策略、等宽数字和减少动态效果偏好。
- Privacy Inspector 实时展示离线状态与零外网调用。

## 隐私边界

GlassDock 的核心原则是“玻璃盒零信任”：

- 默认纯离线被动运行，无遥测、无分析 SDK、无崩溃上传。
- 当前 M1 不加载任何外网 HTTP 客户端，也不读取真实 Provider 凭证。
- 不将代码、Prompt、原始终端输出或模拟会话写入磁盘。
- 仅持久化主题、停靠位置、静音和全屏行为等非敏感偏好。
- Tauri v2 权限集中在 `src-tauri/capabilities/default.json`，前端只有事件监听权限；不使用已废弃的 v1 allowlist。
- 网页层启用严格 CSP：只允许本地资源与 Tauri IPC，前端无法直接发起任何外网请求。

后续可选联网功能必须经过统一的 Rust `AuditedHttpClient` 白名单审计；可选凭证必须使用 Windows 原生加密凭据管理器。详见 [SPEC.md](SPEC.md)。

## 开发环境

- 64 位 Windows 10/11
- Node.js 22 或更新版本
- Rust stable MSVC（仓库通过 `rust-toolchain.toml` 固定目标与组件）
- Visual Studio 2022 Build Tools，包含 MSVC x64 C++ 工作负载和 Windows SDK
- Microsoft Edge WebView2 Runtime

## 启动预览

```bash
npm install
npm run tauri dev
```

进入界面后，使用“离线场景演练”切换模拟状态。所有审批按钮只改变本地内存中的模拟状态。

## 编译检查与测试

```bash
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

## 技术栈

- Tauri v2、Rust、windows-rs
- React 19、TypeScript、Vite
- Tailwind CSS v4、Framer Motion、Zustand、Lucide Icons

## 路线图

- **M1**：透明原生壳、双主题、停靠与穿透、50/50 界面、离线场景演练。
- **M2**：统一审计客户端、本地鉴权 Hook、窗口跳转、真实 Magpie/Codex 接入。
- **M3**：Antigravity/Kimi 接入、燃尽折线、真实内联审批。
- **M4**：GitHub Actions 可复现打包与发布。

完整数据契约和阶段说明见 [SPEC.md 的 Phased Milestones](SPEC.md#7-phased-milestones)。

## 开源许可

[MIT License](LICENSE) © 2026 GlassDock contributors。
