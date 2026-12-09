<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" alt="MoonDot icon" />
</p>

<h1 align="center">MoonDot · 月句</h1>

<p align="center">
  轻盈、安静的本地音乐播放器。你的音乐，只留在你的电脑里。
</p>

<p align="center">
  <a href="https://github.com/defixers/MoonDot/releases"><img alt="Release" src="https://img.shields.io/github/v/release/defixers/MoonDot?include_prereleases&style=flat-square&color=2f9e82" /></a>
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%20%2F%2011-2f9e82?style=flat-square" />
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-2f9e82?style=flat-square" />
  <img alt="Vue 3" src="https://img.shields.io/badge/Vue-3-2f9e82?style=flat-square" />
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-2f9e82?style=flat-square" /></a>
  <a href="https://github.com/defixers/MoonDot/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/defixers/MoonDot/actions/workflows/ci.yml/badge.svg" /></a>
</p>

<p align="center">
  <b>公开测试版 v0.2.0</b> · Windows 10 / 11 x64
</p>

---

## 这是什么

MoonDot（中文名「月句」）是一个面向 Windows 10 / 11 的个人本地音乐播放器。
它不登录、不上传、不联网，只做一件事：把你硬盘里的音乐，安安静静地放好。

用 Tauri 2 + Vue 3 + Rust 构建，安装包体积小、启动快、常驻内存低。
播放与解码完全走 Rust 原生音频引擎，界面只负责好看和好用。

## 功能

- **本地曲库**：添加一个或多个音乐文件夹，自动递归扫描并读取标题、艺术家、专辑、年份、音质等信息。
- **真实文件夹树**：侧栏按磁盘目录展示可展开的文件夹，空文件夹也会保留；支持按文件夹浏览和整棵子树随机。
- **CUE 分轨**：自动识别同目录的 `.cue`，把整轨镜像展开成独立可播放曲目；支持多文件、`INDEX 00` 预间隙、UTF-8 / GBK / UTF-16 编码，列表与播放状态都按虚拟曲目处理。
- **标签编辑**：右键曲目或正在播放页打开编辑器，修改标题、艺术家、专辑、专辑艺术家、流派、年份、音轨/碟片序号、注释、内嵌歌词与封面；直接写入音频文件。CUE 虚拟曲目只读，避免误改整轨镜像。
- **批量整理**：列表支持 Ctrl / Shift 多选与 Ctrl+A / Esc；操作条可批量加入歌单、收藏或从当前歌单移除。批量编辑器一次修改专辑、艺术家、流派、年份、碟片号、注释与封面，写入前预检只读与 CUE 曲目，过程可取消并给出可复制的失败清单。
- **专辑与艺术家视图**：侧栏提供专辑网格与艺术家列表，聚合封面、年份与曲目数；未知专辑按文件夹分组，详情页可播放全部或随机播放。
- **最近播放**：记录真正播放过的曲目，按「今天 / 昨天 / 日期」分组，支持清空；重启后仍然保留。
- **广泛格式**：MP3、FLAC、WAV、OGG、Opus、M4A/AAC、ALAC、AIFF、PCM、ADPCM 等由 Symphonia 解码；安装 FFmpeg 后还可播放 WMA、APE、WavPack、DSD 等格式。
- **播放控制**：播放 / 暂停、上一首 / 下一首、进度拖动、音量、静音、随机播放、单曲循环 / 列表循环。
- **全局媒体键**：接入 Windows 系统媒体控制（SMTC），键盘媒体键与系统媒体浮层可直接播放 / 暂停、切歌，显示当前曲目的封面缩略图，窗口在后台或最小化时同样生效。
- **播放队列与续播**：播放条右侧打开队列抽屉，查看当前曲目、待播与播放历史，支持单击跳播、「下一首播放」、从队列移除与清空。退出前自动记住队列与进度，下次启动恢复到上次位置并保持暂停，不自动出声。
- **多层歌单**：歌单可以嵌套，把列表拖到另一个列表上即可分层；文件夹按实际目录展示为树。每个歌单或文件夹都有独立随机入口，随机范围包含它的全部子列表 / 子文件夹，适合「整个大范围随机」或「只在某一层随机」。
- **歌词**：读取同名 `.lrc` 或音频内嵌歌词，支持时间轴同步、自动滚动、点击歌词跳转。
- **封面**：优先读取内嵌封面，找不到时读取同目录同名图片，找不到则使用柔和的占位设计。
- **明 / 暗主题**：跟随系统、亮色、暗色三种模式，首屏无闪烁。
- **主题色与界面密度**：内置 6 组主题色，也可用取色器自定义；紧凑 / 标准 / 宽松三档界面密度，行高与页面留白一起调整，设置即时生效并持久化。
- **无边框界面**：自绘标题栏与窗口按钮，干净利落。
- **快捷操作**：空格播放暂停、方向键快进快退、`M` 静音、`Ctrl + F` 搜索。

## 界面

> 截图来自 0.1.0；0.2.0 新增的专辑 / 艺术家、最近播放、队列抽屉与批量编辑界面尚未补拍。

| 亮色曲库 | 暗色曲库 |
| --- | --- |
| ![亮色曲库](docs/screenshots/library-light.png) | ![暗色曲库](docs/screenshots/library-dark.png) |

| 正在播放 | 设置 |
| --- | --- |
| ![正在播放](docs/screenshots/now-playing-light.png) | ![设置](docs/screenshots/settings-light.png) |

## 下载与安装

公开测试版：**[v0.2.0 Release](https://github.com/defixers/MoonDot/releases/tag/v0.2.0)**

| 方式 | 文件 | 说明 |
| --- | --- | --- |
| 安装包 | [MoonDot_0.2.0_x64-setup.exe](https://github.com/defixers/MoonDot/releases/download/v0.2.0/MoonDot_0.2.0_x64-setup.exe) | NSIS，默认安装到当前用户，无需管理员权限 |
| 便携版 | [MoonDot_0.2.0_x64_portable.zip](https://github.com/defixers/MoonDot/releases/download/v0.2.0/MoonDot_0.2.0_x64_portable.zip) | 解压后双击 `MoonDot.exe`，不写入安装目录 |

系统要求：Windows 10 / 11 x64、WebView2 Runtime（Windows 11 自带；Windows 10 通常已随 Edge 安装）。

### 测试版须知

- 这是测试版本，**编辑标签前请先备份音乐文件**。标签编辑会直接写回原文件，不生成副本。
- **批量标签编辑会一次写入多个文件，且没有撤销**，正式整理前建议先备份音乐文件或先在小范围曲目上试一次。
- 安装包尚未进行代码签名。Windows SmartScreen 可能提示「未知发布者」，可选择「更多信息 → 仍要运行」。
- 目前只提供 Windows x64。应用完全离线，不包含自动更新、账号或统计。
- 遇到问题请带上系统版本、音频格式和复现步骤，到 [Issues](https://github.com/defixers/MoonDot/issues) 反馈。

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
- [Node.js](https://nodejs.org/) 20+ 与 [pnpm](https://pnpm.io/) 12+（仓库在 `package.json` 的 `packageManager` 中锁定版本，建议用 Corepack 启用）
- [Rust](https://www.rust-lang.org/tools/install)（MSVC 工具链）与 Visual Studio Build Tools
- WebView2 Runtime

> 在 PowerShell 中如果提示「禁止运行脚本」，请把命令里的 `pnpm` 换成 `pnpm.cmd`，或直接使用 cmd。

### 开发

```bash
pnpm install
pnpm tauri dev
```

`pnpm tauri dev` 会自动通过 `scripts/dev-prepare.mjs` 修复 Windows 调试 exe 的完整性标签。如果只想在浏览器里查看界面，可运行 `pnpm dev`（此时没有 Tauri API，曲库/播放会走空状态）。

### 构建安装包

```bash
pnpm tauri build
```

产物位于 `src-tauri/target/release/bundle/nsis/MoonDot_0.2.0_x64-setup.exe`，默认安装到当前用户，无需管理员权限。

> 首次构建安装包时，Tauri 会从 GitHub 下载 NSIS 插件；网络受限时可先手动准备 `%LOCALAPPDATA%\tauri\NSIS`，或设置 `NSIS_PATH`。

### 便携版

```bash
pnpm tauri build --no-bundle
```

产物在 `src-tauri/target/release/moondot.exe`，双击即可运行，数据仍保存在系统应用数据目录。

### 常用脚本

| 命令 | 作用 |
| --- | --- |
| `pnpm dev` | 只启动 Vite 前端（浏览器调试 UI，不含 Tauri API） |
| `pnpm dev:prepare` | 修复 Windows 调试 exe 的完整性标签 |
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
│  ├─ components/              # 界面组件（标题栏、侧栏、列表、播放条、队列抽屉、批量编辑器、弹窗…）
│  ├─ composables/             # useSelection：列表多选（Set + Shift 锚点）
│  ├─ views/                   # 页面级视图（曲库、专辑、艺术家、最近播放、正在播放、设置）
│  ├─ stores/                  # Pinia：ui / library / player / playlists
│  ├─ lib/                     # IPC、专辑聚合、最近播放、播放现场、格式化、歌词、封面
│  ├─ styles/                  # 设计令牌（明暗主题、密度、主题色）与基础样式
│  ├─ types.ts                 # 与 Rust 对齐的数据结构
│  ├─ App.vue                  # 应用外壳与全局快捷键
│  └─ main.ts                  # 入口
├─ src-tauri/                  # Rust 后端
│  ├─ src/
│  │  ├─ models.rs             # 数据结构与音频扩展名表
│  │  ├─ library.rs            # 曲库扫描、缓存、封面、歌词、文件夹
│  │  ├─ audio.rs              # 独立音频线程与播放器状态
│  │  ├─ ffmpeg.rs             # 可选 FFmpeg 流式解码后端
│  │  ├─ cue.rs                # CUE 分轨解析
│  │  ├─ tags.rs               # 标签读写与封面处理
│  │  ├─ media.rs              # Windows SMTC 系统媒体控制
│  │  └─ lib.rs                # 应用初始化与命令注册
│  ├─ capabilities/            # Tauri 权限
│  ├─ icons/                   # 应用图标
│  └─ tauri.conf.json          # 窗口、构建、打包配置
├─ .github/workflows/          # CI 与 tag 发布工作流
├─ .dsh/skills/moondot-dev/    # 给 AI 协作者用的项目 Skill
├─ scripts/generate_icon.py    # 重新生成应用图标（Pillow）
├─ scripts/dev-prepare.mjs     # Windows 开发启动前修复调试 exe 的完整性标签
├─ licenses/                   # 第三方字体许可证
├─ docs/screenshots/           # README 界面预览图
├─ docs/RELEASING.md           # 发布流程
├─ docs/PORTABLE-README.txt    # 便携版压缩包内的说明
├─ CHANGELOG.md                # 版本记录
├─ CLAUDE.md                   # 面向 AI 协作者的项目说明
├─ LICENSE                     # MIT
└─ README.md
```

## 设计

- **颜色**：以玉石绿为点缀，6 组预设主题色 + 任意自定义色；明暗两套主题共享同一组语义化 CSS 变量。
- **字体**：全界面使用 Noto Sans SC Variable（SIL OFL 1.1），随应用打包，不请求在线字体。
- **布局**：默认 232px 侧栏 + 弹性主区域 + 86px 播放条，支持紧凑 / 标准 / 宽松三档密度。
- **动效**：克制的淡入、位移与悬停反馈，尊重系统的减少动态效果偏好。
- **性能**：曲库列表虚拟滚动；扫描在 Rust 侧并行执行；音频解码不阻塞 UI 线程。

## 数据与隐私

- 曲库索引保存在 `%APPDATA%\com.moondot.player\library.json`，只包含文件路径与元数据。
- 收藏、歌单、主题色、界面密度、音量、最近播放与播放现场保存在 WebView 的 `localStorage`。
- 应用不包含任何网络请求、统计或账号系统。
- 删除文件夹只会从索引中移除，不会删除磁盘上的音乐文件。

## 发布与贡献

发布流程见 [docs/RELEASING.md](docs/RELEASING.md)。推送 `v*` tag 会触发 GitHub Actions 构建 NSIS 安装包并创建草稿 Release。

开发约定、架构不变量和验证清单见 [CLAUDE.md](CLAUDE.md)；AI 协作者可以直接加载 [`.dsh/skills/moondot-dev/SKILL.md`](.dsh/skills/moondot-dev/SKILL.md)。

## 路线图

- [x] 可选接入 FFmpeg 后端，进一步扩大格式覆盖（WMA / APE / DSD 等）
- [x] CUE 分轨
- [x] 更丰富的标签编辑能力
- [x] 自定义主题色与界面密度
- [x] 全局媒体键与系统媒体控制中心（SMTC）
- [x] 多层歌单与真实文件夹树、按层随机
- [x] 批量标签编辑与列表多选
- [x] 专辑 / 艺术家浏览与最近播放
- [x] 播放队列抽屉与断点续播
- [ ] 歌单曲目拖动排序、拖入文件 / 文件夹、全局搜索（0.3.0 规划）

欢迎在 Issue 里提出你希望优先做的功能。

## 许可证

本项目采用 [MIT License](LICENSE) 开源。

界面字体 Noto Sans SC 采用 [SIL OFL 1.1](licenses/NotoSansSC-OFL.txt)，是与本项目不同的独立许可证。

Copyright © 2026 **归尘回梦**（MoonDot / 月句）
