# Cine NSH (Rust + NSH)

> **说明**：本项目是为了测试 **Gemini 4** 的代码生成与工程重构能力，使用 **Rust + NSH (Native Shell)** 框架复刻原 [Cine](../README.md)（GTK + Python + mpv）的视频播放器项目。

---

## 项目简介

`cine-nsh` 采用 **纯 Rust NSH 模式**（不依赖 Python 解释器与 JavaScript/QuickJS 运行时），基于 `nsh-core`、`nsh-base`、`nsh-engine` 与 `nsh-platform-linux` 构建原生桌面界面，并通过自定义 NSH `NativeComponent` 直接调用系统 `libmpv` 的 OpenGL 渲染上下文实现高性能视频播放。

## 架构设计

- **纯 Rust NSH UI (`src/ui/`)**：使用 `nsh-core` 细粒度响应式信号（`Signal`）、`nsh-base` 控件（`Slider`、`Switch`、`Input`）以及编译期嵌入的 `assets/icons/` 矢量 SVG 图标，实现暗色影院风格界面。
- **自定义 libmpv 原生组件 (`src/mpv_ffi.rs`, `src/mpv_component.rs`)**：
  - 按系统 `/usr/include/mpv/*.h` 直接封装 `libmpv` 2.x 客户端与 OpenGL 渲染 FFI，自动适配 Wayland / X11 Display 句柄。
  - 通过 `nsh_platform_linux::NativeComponent` 注册为 `"cine/mpv"`，在 GTK 4 `GraphicsOffload` + `GLArea` 中完成硬解与零拷贝渲染，并在独立线程监听 mpv 属性变更回传至 NSH 引擎。
- **状态与持久化 (`src/state.rs`, `src/config.rs`)**：复用 `~/.config/cine/` 目录及数据格式（`mpv.conf`、`input.conf`、`watch_history.jsonl`、`last-playlist/last-playlist.m3u8`、翻转着色器 `shaders/flip-*.glsl` 及 `settings.json`），与原版 Cine 保持兼容。

## 功能特性

- **启动页与打开方式**：支持拖拽播放、打开文件/文件夹、打开网络流 URL（支持 `yt-dlp`）、观看历史快捷入口与命令行传参启动。
- **自动隐藏 OSD 控制栏**：上一曲/播放暂停/下一曲、进度条拖动、已播/剩余时间切换、0–150% 音量与静音控制、双击全屏、滚轮调音量/快进/缩放、右键菜单。
- **轨道与章节管理**：字幕轨、音轨、视频轨切换，章节跳转，以及外挂字幕/音轨加载。
- **视频画面调节面板**：宽高比、裁剪、旋转、水平/垂直翻转（GLSL 着色器）、缩放、对比度/亮度/伽马/饱和度/色调、字幕/音频延迟、倍速播放，以及单项和一键重置。
- **播放列表**：实时搜索过滤、追加文件/文件夹/URL、条目上下移动、定位文件所在目录、移除条目及导出 `.m3u8` 播放列表。
- **观看历史**：按日期分组并按天去重、点击继续播放、单条移除与一键清空。
- **偏好设置与快捷键**：硬件加速、Graphics Offload、音量归一化、自动调整窗口、会话保存与恢复、字幕样式、鼠标左右键动作、首选语言配置以及分类快捷键弹窗。

## 环境要求（Linux）

- Rust 工具链 `1.97+`
- `gtk4` (`>= 4.14`)
- `libmpv` 开发库（`pkg-config --modversion mpv` 可用）
- `libEGL`、`libGL`

## 构建与运行

```bash
cd cine-nsh

# 构建并运行（可附带视频文件或目录路径）
cargo run -- /path/to/video.mp4

# Release 构建
cargo build --release
```

## 测试

项目包含单元测试及基于 `nsh-testing::Headless` 的无头 UI 集成测试：

```bash
cd cine-nsh
cargo test
```

## 许可证

遵循原 Cine 项目的 **GPL-3.0-or-later** 许可证。
