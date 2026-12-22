# Cine NSH (`io.github.dongfengweixiao.cine_nsh`)

> **说明**：本项目是基于 **Rust + NSH (Native Shell) + libmpv** 构建的原生桌面视频播放器，参考原 [Cine](../README.md) 的设计理念并完成纯 Rust 工程化重构。

---

## 项目简介

**Cine NSH**（应用包名 `io.github.dongfengweixiao.cine_nsh`，版本 `1.9.3`）采用 **纯 Rust NSH 模式**（不依赖 Python 解释器与 JavaScript/QuickJS 运行时），基于 `nsh-core`、`nsh-base`、`nsh-engine` 与对应平台的 `nsh-platform-{linux,windows,macos}` 构建原生桌面界面，并通过自定义 NSH `NativeComponent` 直接调用 `libmpv` 实现跨平台视频播放。

## 架构设计

- **纯 Rust NSH UI (`src/ui/`)**：
  - `src/ui/theme.rs`：统一的暗色影院设计令牌（调色板、阴影、分割线）。
  - `src/ui/components.rs`：可复用 UI 组件库（OSD 图标/切换按钮、主次胶囊按钮、通用圆形按钮、弹窗壳体与标题栏、Adwaita 卡片组、通用开关行、泛型下拉选择行、搜索框、空状态占位、上下文操作芯片等）。
  - `src/ui/controls/`：按职责拆分为顶栏（`header.rs`）、底部控制与进度预览栏（`playback_bar.rs`）和浮动弹窗层（`popovers.rs`）。
  - `src/ui/dialogs/`：按弹窗拆分为独立模块（`open_url.rs`、`playlist.rs`、`history.rs`、`preferences.rs`、`shortcuts.rs`、`about.rs`）。
  - `src/ui/icons.rs`：编译期嵌入的 `assets/icons/` 矢量 SVG 图标（应用图标 `io.github.dongfengweixiao.cine_nsh.svg`）。
- **自定义 libmpv 原生组件 (`src/mpv_ffi.rs`, `src/mpv_component/`)**：
  - `src/mpv_ffi.rs`：封装 `libmpv` 2.x 客户端、Linux OpenGL 渲染上下文（自动适配 Wayland / X11 Display 句柄）及跨平台软件渲染上下文（`MPV_RENDER_API_TYPE_SW` + `hwdec=auto-copy`）。
  - `src/mpv_component/`：按平台与职责拆分为共享播放核心（`core.rs`）、配置与事件线程（`events.rs`）、Linux GTK4 OpenGL 后端（`linux.rs`、`chrome.rs`、`thumbnail.rs`、`screenshot.rs`）、Windows Direct2D 后端（`windows.rs`）及 macOS AppKit/CoreGraphics 后端（`macos.rs`）。
- **状态、配置与国际化 (`src/state/`, `src/config.rs`, `src/i18n.rs`)**：
  - `src/state/` 拆分为状态存储与操作（`mod.rs`）、数据模型与匹配工具（`models.rs`）及 mpv 事件同步（`events.rs`）。
  - `src/config.rs` 集中定义应用元数据（`APP_NAME = "Cine NSH"`, `APP_ID = "io.github.dongfengweixiao.cine_nsh"`）并复用 `~/.config/cine/` 目录与配置文件格式。

## 功能特性

- **启动页与打开方式**：支持拖拽播放、打开文件/文件夹、打开网络流 URL（支持 `yt-dlp`）、观看历史快捷入口与命令行传参启动。
- **自动隐藏 OSD 控制栏**：上一曲/播放暂停/下一曲、进度条拖动、已播/剩余时间切换、0–150% 音量与静音控制、双击全屏、滚轮调音量/快进/缩放、右键菜单。
- **轨道与章节管理**：字幕轨、音轨、视频轨切换，章节跳转，以及外挂字幕/音轨加载。
- **视频画面调节面板**：宽高比、裁剪、旋转、水平/垂直翻转（GLSL 着色器）、缩放、对比度/亮度/伽马/饱和度/色调、字幕/音频延迟、倍速播放，以及单项和一键重置。
- **播放列表**：实时搜索过滤、追加文件/文件夹/URL、条目上下移动、定位文件所在目录、移除条目及导出 `.m3u8` 播放列表。
- **观看历史**：按日期分组并按天去重、点击继续播放、单条移除与一键清空。
- **偏好设置与快捷键**：硬件加速、Graphics Offload、音量归一化、自动调整窗口、会话保存与恢复、字幕样式、鼠标左右键动作、首选语言配置以及分类快捷键弹窗。

## 环境要求

- Rust 工具链 `1.97+`
- **Linux**：`gtk4` (`>= 4.14`)、`libmpv-dev`（`pkg-config --modversion mpv`）、`libEGL`、`libGL`
- **macOS**：Homebrew `mpv`（`brew install mpv pkg-config`）
- **Windows**：`libmpv-2.dll` 与对应的 MSVC 导入库 `mpv.lib`（可通过 `MPV_LIB_DIR` 环境变量指定目录）

## 构建与运行

```bash
# 构建并运行（可附带视频文件或目录路径）
cargo run --bin cine-nsh -- /path/to/video.mp4

# Release 构建
cargo build --release --bin cine-nsh
```

## GitHub Actions 多平台构建与发布

- [`.github/workflows/ci.yml`](.github/workflows/ci.yml)：在 Linux (`ubuntu-24.04`)、macOS (`macos-15`) 和 Windows (`windows-latest`) 上执行 `cargo check`、`cargo clippy --all-targets -- -D warnings` 与 `cargo test`。
- [`.github/workflows/release.yml`](.github/workflows/release.yml)：推送 `v*` 标签或手动触发时，自动构建并打包六架构多平台客户端及对应版本号归档与 `sha256sums`，并在标签触发时自动发布到 GitHub Release：
  - **Windows** (`amd64` / `arm64`)：`cine-nsh-windows-amd64.zip`、`cine-nsh-windows-arm64.zip`（内置对应架构 `libmpv-2.dll`，解压即运行）
  - **macOS** (`arm64` / `amd64`)：`cine-nsh-macos-arm64.dmg`、`cine-nsh-macos-amd64.dmg`（内置签名 `Cine NSH.app` 及打包 `libmpv` Frameworks，拖拽至 `Applications` 安装）
  - **Linux** (`amd64` / `arm64`)：`cine-nsh-linux-amd64.AppImage`、`cine-nsh-linux-arm64.AppImage` 与 `cine-nsh-linux-amd64.flatpak`、`cine-nsh-linux-arm64.flatpak`

## 测试

项目包含单元测试及基于 `nsh-testing::Headless` 的无头 UI 集成测试：

```bash
cd cine-nsh
cargo test
```

## 许可证

遵循原 Cine 项目的 **GPL-3.0-or-later** 许可证。
