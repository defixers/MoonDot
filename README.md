<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" alt="MoonDot icon" />
</p>

<h1 align="center">MoonDot · 月句</h1>

<p align="center">
  轻盈、安静的本地音乐播放器。你的音乐，只留在你的电脑里。
</p>

<p align="center">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%20%2F%2011-2f9e82?style=flat-square" />
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-2f9e82?style=flat-square" />
  <img alt="Vue 3" src="https://img.shields.io/badge/Vue-3-2f9e82?style=flat-square" />
  <img alt="MIT License" src="https://img.shields.io/badge/License-MIT-2f9e82?style=flat-square" />
</p>

---

## 这是什么

MoonDot（中文名「月句」）是一个面向 Windows 10 / 11 的个人本地音乐播放器。
它不登录、不上传、不联网，只做一件事：把你硬盘里的音乐，安安静静地放好。

用 Tauri 2 + Vue 3 + Rust 构建，安装包体积小、启动快、常驻内存低。
播放与解码完全走 Rust 原生音频引擎，界面只负责好看和好用。

## 功能

- **本地曲库**：添加一个或多个音乐文件夹，自动递归扫描并读取标题、艺术家、专辑、年份、音质等信息。
- **CUE 分轨**：自动识别同目录的 `.cue`，把整轨镜像拆成独立可播放曲目；支持多文件、`INDEX 00` 预间隙、UTF-8 / GBK / UTF-16 编码，列表与播放状态都按虚拟曲目处理。
- **标签编辑**：右键曲目或正在播放页打开编辑器，修改标题、艺术家、专辑、专辑艺术家、流派、年份、音轨/碟片序号、注释、内嵌歌词与封面；直接写入音频文件。CUE 虚拟曲目只读，避免误改整轨镜像。
- **广泛格式**：MP3、FLAC、WAV、OGG、Opus、M4A/AAC、ALAC、AIFF、PCM、ADPCM 等由 Symphonia 解码；安装 FFmpeg 后还可播放 WMA、APE、WavPack、DSD 等格式。
- **播放控制**：播放 / 暂停、上一首 / 下一首、进度拖动、音量、静音、随机播放、单曲循环 / 列表循环。
- **全局媒体键**：接入 Windows 系统媒体控制（SMTC），键盘媒体键与系统媒体浮层可直接播放 / 暂停、切歌，显示当前曲目的封面缩略图，窗口在后台或最小化时同样生效。
- **播放队列**：从任意列表播放会自动续播当前列表，右键支持「下一首播放」。
- **多层歌单**：歌单可以嵌套，把列表拖到另一个列表上即可分层；文件夹按实际目录展示为树。每个歌单或文件夹都有独立随机入口，随机范围包含它的全部子列表 / 子文件夹，适合「整个大范围随机」或「只在某一层随机」。
- **歌词**：读取同名 `.lrc` 或音频内嵌歌词，支持时间轴同步、自动滚动、点击歌词跳转。
- **封面**：优先读取内嵌封面，找不到时读取同目录同名图片，找不到则使用柔和的占位设计。
- **明 / 暗主题**：跟随系统、亮色、暗色三种模式，首屏无闪烁。
- **主题色与界面密度**：内置 6 组主题色，也可用取色器自定义；紧凑 / 标准 / 宽松三档界面密度，行高与页面留白一起调整，设置即时生效并持久化。
- **无边框界面**：自绘标题栏与窗口按钮，干净利落。
- **快捷操作**：空格播放暂停、方向键快进快退、`M` 静音、`Ctrl + F` 搜索。
- **键盘可达**：所有主要操作都可以用鼠标完成，搜索框支持 `Esc` 清空。

## 界面

- 左侧：品牌、全部音乐、收藏、多层歌单树、可展开的文件夹树、主题切换与设置。
- 中间：曲库列表，按标题 / 艺术家 / 专辑 / 时长 / 添加时间排序，支持即时搜索。
- 底部：常驻播放条，封面、歌曲信息、播放控制、进度与音量。
- 正在播放：全屏沉浸式封面 + 同步歌词。

| 亮色曲库 | 暗色曲库 |
| --- | --- |
| ![亮色曲库](docs/screenshots/library-light.png) | ![暗色曲库](docs/screenshots/library-dark.png) |

| 正在播放 | 设置 |
| --- | --- |
| ![正在播放](docs/screenshots/now-playing-light.png) | ![设置](docs/screenshots/settings-light.png) |

| CUE 分轨 |
| --- |
| ![CUE 分轨](docs/screenshots/cue-library.png) |

## 直接使用

构建完成的 Windows x64 版本位于本地 `release/` 目录（该目录通常不提交到 Git）：

- `MoonDot_0.1.0_x64-setup.exe`：NSIS 安装包，默认安装到当前用户，无需管理员权限。
- `MoonDot_0.1.0_x64_portable.zip`：便携版，解压后双击 `MoonDot.exe`。

## 技术栈

| 层 | 技术 |
| --- | --- |
| 桌面外壳 | [Tauri 2](https://tauri.app/)（Rust） |
| 前端框架 | [Vue 3](https://vuejs.org/) + [Vite](https://vite.dev/) + TypeScript |
| 状态管理 | [Pinia](https://pinia.vuejs.org/) |
| 图标 | [lucide-vue-next](https://lucide.dev/) |
| 字体 | [Noto Sans SC Variable](https://fonts.google.com/noto/specimen/Noto+Sans+SC)（SIL OFL 1.1） |
| 音频引擎 | [rodio](https://github.com/RustAudio/rodio) + [Symphonia](https://github.com/pdeljanov/Symphonia) |
| 元数据 | [lofty](https://github.com/Serial-ATA/lofty-rs) |
| 并行扫描 | [rayon](https://github.com/rayon-rs/rayon) + [walkdir](https://github.com/BurntSushi/walkdir) |

## 快速开始

### 环境要求

- Windows 10 / 11
- [Node.js](https://nodejs.org/) 20+ 与 [pnpm](https://pnpm.io/)
- [Rust](https://www.rust-lang.org/tools/install)（MSVC 工具链）与 Visual Studio Build Tools
- WebView2 Runtime（Windows 11 自带；Windows 10 通常已随 Edge 安装）

> 在 PowerShell 中如果提示「禁止运行脚本」，请把命令里的 `pnpm` 换成 `pnpm.cmd`，或直接使用 cmd。

### 开发

```bash
pnpm install
pnpm tauri dev
```

### 构建安装包

```bash
pnpm tauri build
```

产物位于 `src-tauri/target/release/bundle/nsis/MoonDot_0.1.0_x64-setup.exe`。Windows 安装包使用 NSIS，默认安装到当前用户，无需管理员权限。

> 首次构建安装包时，Tauri 会从 GitHub 下载 NSIS 插件；网络受限时可先手动准备 `%LOCALAPPDATA%\tauri\NSIS`，或设置 `NSIS_PATH`。

### 便携版

不需要安装包时，可以只构建可执行文件：

```bash
pnpm tauri build --no-bundle
```

产物在 `src-tauri/target/release/moondot.exe`，双击即可运行，数据仍保存在系统应用数据目录。

### 常用脚本

| 命令 | 作用 |
| --- | --- |
| `pnpm dev` | 只启动 Vite 前端（浏览器调试 UI，不含 Tauri API） |
| `pnpm build` | TypeScript 类型检查 + 前端生产构建 |
| `pnpm tauri dev` | 启动完整的桌面应用（热更新） |
| `pnpm tauri build` | 构建 release 安装包 |

## 支持的音乐格式

MoonDot 优先使用内置的 Symphonia 解码器；遇到它不支持的格式时，会自动调用本机的 FFmpeg：

- **内置解码**：MP3、AAC（M4A/MP4）、OGG Vorbis、Opus、ADPCM；FLAC、ALAC、WAV / AIFF（PCM）；Matroska 等容器。
- **CUE 分轨**：同目录的 `.cue` 会被自动解析，整轨镜像按 `TRACK` 拆成独立列表项；每首曲目有独立标题、艺术家、专辑、时长，播放时从对应偏移开始并在下一轨处结束。支持 `FILE` 多文件、`INDEX 00` 预间隙、`REM DATE` / `REM GENRE`，并兼容 UTF-8 BOM / GBK / UTF-16 编码。
- **FFmpeg 扩展**：WMA、APE、WavPack、DSD（DSF/DFF）、MPC、TAK、TTA 等。扫描时会自动读取时长，播放、暂停、拖动进度都可用。
- **FFmpeg 来源**（按顺序查找）：
  1. 环境变量 `MOONDOT_FFMPEG` 指向 `ffmpeg.exe`；
  2. 与应用同目录的 `ffmpeg.exe`（或 `ffmpeg\ffmpeg.exe`）；
  3. 系统 `PATH` 中的 `ffmpeg.exe`。
- FFmpeg 是可选的，不随应用分发，以保持安装包轻量；请从 [ffmpeg.org](https://ffmpeg.org/download.html) 获取适合 Windows 的构建，并遵守其许可证。
- 内置解码失败且未找到 FFmpeg 时，播放条会给出明确提示；不支持带 DRM 的音频文件（例如部分受保护的 WMA / M4P）。

## 项目结构

```text
MoonDot/
├─ src/                        # Vue 前端
│  ├─ components/              # 界面组件（标题栏、侧栏、列表、播放条、弹窗…）
│  ├─ views/                   # 页面级视图（曲库、正在播放、设置）
│  ├─ stores/                  # Pinia：ui / library / player / playlists
│  ├─ lib/                     # 类型化 IPC、格式化、歌词解析、封面加载
│  ├─ styles/                  # 设计令牌（明暗主题）与基础样式
│  ├─ types.ts                 # 与 Rust 对齐的数据结构
│  ├─ App.vue                  # 应用外壳与全局快捷键
│  └─ main.ts                  # 入口
├─ src-tauri/                  # Rust 后端
│  ├─ src/
│  │  ├─ models.rs             # 数据结构与音频扩展名表
│  │  ├─ library.rs            # 曲库扫描、缓存、封面、歌词
│  │  ├─ audio.rs              # 独立音频线程与播放器状态
│  │  ├─ ffmpeg.rs             # 可选 FFmpeg 流式解码后端
│  │  ├─ cue.rs                # CUE 分轨解析
│  │  ├─ tags.rs               # 标签读写与封面处理
│  │  ├─ media.rs              # Windows SMTC 系统媒体控制
│  │  └─ lib.rs                # 应用初始化与命令注册
│  ├─ capabilities/            # Tauri 权限
│  ├─ icons/                   # 应用图标
│  └─ tauri.conf.json          # 窗口、构建、打包配置
├─ scripts/generate_icon.py    # 重新生成应用图标（Pillow）
├─ scripts/dev-prepare.mjs     # Windows 开发启动前修复调试 exe 的完整性标签
├─ licenses/                   # 第三方字体许可证
├─ docs/screenshots/           # README 界面预览图
├─ CLAUDE.md                   # 面向 AI 协作者的项目说明
├─ LICENSE                     # MIT
└─ README.md
```

## 设计

- **颜色**：以玉石绿为点缀，明暗两套主题共享同一组语义化 CSS 变量。
- **字体**：全界面使用 Noto Sans SC Variable（SIL OFL 1.1），随应用打包，不请求在线字体。
- **布局**：232px 侧栏 + 弹性主区域 + 86px 播放条。
- **动效**：克制的淡入、位移与悬停反馈，尊重系统的减少动态效果偏好。
- **性能**：曲库列表虚拟滚动；扫描在 Rust 侧并行执行；音频解码不阻塞 UI 线程。

## 字体

界面文字统一使用 **Noto Sans SC Variable**，通过 `@fontsource-variable/noto-sans-sc` 本地打包，按 Unicode 分片按需加载，不会请求任何在线字体服务。

字体采用 [SIL Open Font License 1.1](licenses/NotoSansSC-OFL.txt)，版权归 Google Inc. 所有。

## 数据与隐私

- 曲库索引保存在系统应用数据目录下的 `library.json`，只包含文件路径与元数据。
- 收藏、歌单、主题色、界面密度、音量保存在 WebView 的 `localStorage`。
- 应用不包含任何网络请求、统计或账号系统。
- 删除文件夹只会从索引中移除，不会删除磁盘上的音乐文件。

## 路线图

- [x] 可选接入 FFmpeg 后端，进一步扩大格式覆盖（WMA / APE / DSD 等）
- [x] CUE 分轨
- [x] 更丰富的标签编辑能力
- [x] 自定义主题色与界面密度
- [x] 全局媒体键与系统媒体控制中心（SMTC）

欢迎在 Issue 里提出你希望优先做的功能。

## 许可证

本项目采用 [MIT License](LICENSE) 开源。

界面字体 Noto Sans SC 采用 [SIL OFL 1.1](licenses/NotoSansSC-OFL.txt)，是与本项目不同的独立许可证。

Copyright © 2026 **归尘回梦**（MoonDot / 月句）
