---
name: moondot-dev
description: MoonDot（月句）项目开发与发布指南：Windows 上 Tauri 2 + Vue 3 + Rust 本地音乐播放器的架构、不变量、常见坑、验证清单与发布流程。修改 src/、src-tauri/、README 或发布配置时加载。
---

# MoonDot 开发指南

MoonDot（中文名「月句」）是面向 Windows 10 / 11 的个人本地音乐播放器。技术栈固定为 Tauri 2 + Vue 3 + Vite + TypeScript + Rust，产品目标是「轻盈、安静、快」：小体积、快启动、低常驻内存、界面干净、零网络请求。

- 仓库：<https://github.com/defixers/MoonDot>
- 作者 / 版权：归尘回梦；协议：MIT（见 `LICENSE`）
- 当前发布线：`v0.1.0` 公开测试版，仅 Windows x64
- 更完整的说明在 `CLAUDE.md`；本 Skill 是执行时的压缩版，冲突时以 `CLAUDE.md` 与代码为准

## 开始前

在仓库根目录执行。PowerShell 禁止 `pnpm.ps1` 时用 `pnpm.cmd` 或 `cmd /c "pnpm ..."`。

```bash
pnpm install
pnpm dev                     # 仅 Vite 前端，浏览器里没有 Tauri API
pnpm tauri dev               # 完整桌面应用，日常开发用这个
pnpm build                   # vue-tsc 类型检查 + 前端生产构建
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --lib --manifest-path src-tauri/Cargo.toml
pnpm tauri build             # NSIS 安装包
pnpm tauri build --no-bundle # 只出 moondot.exe（便携版）
```

`pnpm tauri dev` 会通过 `scripts/dev-prepare.mjs` 修复 Windows 调试 exe 的完整性标签。图标改动后要跑 `python scripts/generate_icon.py` 与 `pnpm tauri icon src-tauri/icons/app-icon.png`，只换 PNG 不会更新 `.ico`。

## 目录与数据流

```text
src/
  App.vue                应用外壳、页面状态机、全局快捷键
  types.ts               与 Rust serde 一一对应的类型
  lib/api.ts             唯一允许 invoke 的地方
  lib/{format,lyrics,cover}.ts
  stores/{ui,library,player,playlists}.ts
  components/            TitleBar、SideBar、PlaylistNode、FolderNode、TrackList、PlayerBar…
  views/                 LibraryView、NowPlayingView、SettingsView
  styles/tokens.css      设计令牌（明暗、主题色、密度）
src-tauri/src/
  models.rs              Track / LibraryData / ScanProgress / CoverData / LyricsData / AppInfo
  library.rs             扫描、缓存、封面、歌词、文件夹
  audio.rs               独立音频线程、rodio Player、状态快照
  ffmpeg.rs              可选 FFmpeg 后端
  cue.rs                 CUE 分轨解析（不拆文件）
  tags.rs                标签读写与封面处理
  media.rs               Windows SMTC 系统媒体控制
  lib.rs                 Builder、插件、状态、命令注册
```

- 扫描：`add_library_folder` → `walkdir` + `rayon` + `lofty` → 解析 `.cue` 展开虚拟曲目 → 每 25 首发 `library:scan-progress` → 写 `{app_data_dir}/library.json`（当前 `version = 3`）。
- 播放：前端 `audio_load` → `moondot-audio` 线程 → 前端每 250ms 拉 `audio_state`；自然结束发一次 `audio:ended`。
- 持久化：曲库 `library.json`；主题/密度/音量 `localStorage: moondot.ui`；收藏 `moondot.favorites`；歌单 `moondot.playlists`。`public/theme-init.js` 在首帧前应用主题，改 `moondot.ui` 字段必须同步它。

## 不变量（破坏即回归）

1. 播放引擎只活在 `moondot-audio` 线程：`MixerDeviceSink` / `Player` 不跨线程、不进 Tauri 全局状态，命令走 channel。
2. `audio.rs` 必须 `use rodio::Source;`，否则 `total_duration()` 不可用。
3. 前端不直接读文件系统：所有文件操作走 Rust 命令，封面走 base64 data URL。
4. 不引入网络请求：CSP 是 `default-src 'self'`，在线字体、图片、统计都会失败并违背产品定位。
5. 虚拟滚动行高由 `--row-height` 决定：`TrackRow` 用变量设高，`TrackList` 从计算样式读取，不要新增写死行高。
6. 主窗口 `visible: false`，由前端 `getCurrentWindow().show()` 显示，`lib.rs` 保留 3 秒兜底。
7. 快速切歌靠递增 `loadToken` 丢弃过期返回，不要删。
8. 收藏 / 歌单 / 主题的 localStorage key 不要改名；改存储格式要写迁移。
9. Rust 侧不阻塞主线程：扫描/解析用 async + rayon，命令保持轻量。
10. TypeScript 开启 `strict` 与 `noUnusedLocals`，不要用 `any` 绕过。
11. FFmpeg 必须可选：不进 Cargo 依赖、不进安装包；只影响额外格式，核心格式由 Symphonia 播放。播放用的 FFmpeg 进程只由音频线程创建和回收。
12. CUE 是虚拟曲目：不拆文件、不复制音频；`Track.path` 保留整轨镜像路径，`cue.start/end` 是秒；`audio_load` 的 `start`/`segment` 由 `player.ts` 传入。被 `.cue` 引用的音频文件不再作为普通曲目加入。
13. 标签编辑写原始值：`get_editable_tags` 返回文件真实标签，不能用展示回退值（如「未知艺术家」）当编辑初值；CUE 曲目只读；保留 `163 key(Don't modify):` 注释；替换/移除封面要清空所有图片类型。
14. 主题与密度首帧生效：新增/改名 `moondot.ui` 字段同步改 `ui.ts` 与 `public/theme-init.js`；自定义主题色只写 `--accent-base` / `--accent-contrast`。
15. SMTC 只在 `moondot-media` 线程初始化；更新显示顺序必须是 `DisplayUpdater::ClearAll()` → `SetType(Music)` → 属性 → `Update()`，否则 Windows 报 `0x80070032`；缩略图在 `media_update` 之后用 `media_cover` 单独同步。
16. 歌单是树：`Playlist.parentId` 是唯一层级来源；读取修复孤儿/环，移动拒绝移进自己的子树，删除整棵子树用 `removeTree()`；按层随机一律走 `trackIdsDeep()`。

## 常见坑

- `lofty` 没有 `year()`：用 `tag.date().map(|d| d.year as u32)`。
- `rodio::Player::empty()` 表示队列空，不是暂停；暂停用 `is_paused()`。
- 扫描结果按规范化路径去重，同一首歌可能通过父/子文件夹被加入两次。
- `.cue` 与 `.lrc` 可能是 GBK / UTF-16 / 带 BOM，统一走 `decode_text`。
- CUE 时长用下一轨 `start` 或文件末尾计算，不要用整轨时长。
- 内嵌封面限制 8MB，不要在前端反复解码原图。
- 无边框窗口按钮需要 `core:window:allow-*` 权限，先看 `capabilities/default.json`。
- 从低完整性环境复制的 exe 启动即崩（`0xc0000409`）时，用 `icacls MoonDot.exe /setintegritylevel medium` 修复；测试安装后清理 `HKCU\Software\归尘回梦\MoonDot`，否则会记住测试目录。
- 首次 NSIS 构建要下载 `nsis_tauri_utils`；网络受限时设 `NSIS_PATH` 指向本机 NSIS。
- `dist/`、`src-tauri/target/`、`node_modules/`、`release/`、`.tmp/` 不提交。

## 新增功能的顺序

1. `models.rs` 加数据结构（serde camelCase），考虑缓存版本与迁移。
2. `library.rs` 写 `#[tauri::command]`，在 `lib.rs` 的 `invoke_handler` 注册。
3. 需要新 Tauri API 时补 `capabilities/default.json`；外部资源补 `tauri.conf.json` 的 CSP。
4. 同步 `src/types.ts`，只在 `src/lib/api.ts` 增加封装。
5. 跨组件状态才进 Pinia；纯局部状态留在组件。
6. UI 复用 `components/` 与设计令牌，不硬编码颜色。
7. 跑 `pnpm build` 与 `cargo check`，再 `pnpm tauri dev` 手动点一遍相关路径。

## 验证

提交前至少：

```bash
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --lib --manifest-path src-tauri/Cargo.toml
```

手动抽查（完整清单见 `CLAUDE.md` 的「验收清单」）：

- 冷启动无白屏/主题闪烁；关闭、最小化、最大化正常。
- 中文路径扫描；MP3 / FLAC / M4A / OGG 播放、暂停、拖动、切歌、自动下一首。
- CUE 专辑只显示分轨、时长与切轨正确；标签编辑只读 CUE，保存后列表与正在播放页同步。
- 收藏 / 多层歌单 / 文件夹树重启后仍在；每个节点随机只取该子树。
- 明暗/跟随系统、主题色、三档密度即时生效且重启保持。
- 快速连点下一首不崩、不串歌。
- SMTC 显示曲名/艺术家/封面，媒体键在最小化后仍有效。
- 前端产物 gzip 体积无明显膨胀（当前 JS 约 66KB gzip）。

## 发布流程（v0.1.0 及后续）

1. 同步版本号：`package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`；更新 `CHANGELOG.md` 的版本、日期与说明。`Cargo.lock` 会在 `cargo check` 时自动更新，提交前确认。
2. 本地验证：

   ```bash
   pnpm install --frozen-lockfile
   pnpm build
   cargo check --manifest-path src-tauri/Cargo.toml
   cargo test --lib --manifest-path src-tauri/Cargo.toml
   pnpm tauri build
   ```

3. 产物：
   - `src-tauri/target/release/bundle/nsis/MoonDot_<version>_x64-setup.exe`
   - `src-tauri/target/release/moondot.exe` → 重命名为 `MoonDot.exe`
   - 便携版目录结构：`MoonDot_<version>_x64_portable/{MoonDot.exe, LICENSE, README.txt, licenses/}`，压缩为 `MoonDot_<version>_x64_portable.zip`
4. 打 tag 并推送：

   ```bash
   git add -A
   git commit -m "chore: release v0.1.0"
   git tag v0.1.0
   git push origin main
   git push origin v0.1.0
   ```

   推送 `v*` tag 触发 `.github/workflows/release.yml`：在 `windows-latest` 上构建 NSIS、创建 **draft + prerelease** Release、上传安装包与便携版 zip。`workflow_dispatch` 手动触发时必须填已存在的 tag，工作流会 checkout 该 tag。
5. 在 GitHub Release 页面核对：版本与 tag 一致；安装包、便携版都在；说明包含「测试版 / 未签名 / 备份标签」提醒；标记 pre-release；下载并实际安装一次，确认后再 Publish。
6. 发布后从 Release 重新下载安装包与便携版启动验证；确认 README 顶部 release/CI 徽章与下载链接可用；可附 SHA256。

Windows 构建注意：从低完整性环境复制的 exe 需先 `icacls ... /setintegritylevel medium`；安装包未签名，发布说明要提示 SmartScreen；不要删除旧 tag，修复后发新的 patch。
