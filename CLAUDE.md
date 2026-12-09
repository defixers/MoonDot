# CLAUDE.md

MoonDot（月句）项目协作说明。写给未来参与本项目的 AI / 人类开发者。
开始改代码前请完整读一遍，尤其是「不变量」与「常见坑」两节。

## 项目是什么

面向 Windows 10 / 11 的个人本地音乐播放器。技术栈固定为 **Tauri 2 + Vue 3 + Vite + TypeScript + Rust**。
目标是「轻盈、安静、快」：小体积、快启动、低常驻内存、界面干净、零网络请求。

产品名：**MoonDot**，中文名：**月句**。
作者 / 版权：**归尘回梦**。开源协议：**MIT**（见 `LICENSE`）。

## 常用命令

在仓库根目录执行。PowerShell 如果被 ExecutionPolicy 拦住，使用 `pnpm.cmd` 或 `cmd /c "pnpm ..."`。

```bash
pnpm install                 # 安装前端依赖
pnpm dev                     # 仅 Vite 前端，浏览器里看 UI（没有 Tauri API）
pnpm dev:prepare             # 开发前修复 Windows 调试 exe 的完整性标签（通常自动执行）
pnpm build                   # vue-tsc 类型检查 + 前端生产构建
pnpm tauri dev               # 完整桌面应用（推荐日常开发）
pnpm tauri build             # 构建 NSIS 安装包
cargo check --manifest-path src-tauri/Cargo.toml   # 只检查 Rust
pnpm tauri icon src-tauri/icons/app-icon.png       # 从 1024px 源图重生成平台图标
```

重新生成源图标：

```bash
python scripts/generate_icon.py
```

Python 环境需要 Pillow（仓库不负责安装依赖；本机运行时自带）。

## 协作约定

- **先规划、后确认、再实现**：任务清单或范围交付后，等用户明确确认再开始编码；未确认不要擅自实施任务，也不要跨里程碑自行推进。
- **提交信息统一用中文**：前缀保持 `feat:` / `fix:` / `docs:` / `chore:`，描述用中文，例如 `feat: 增加播放队列抽屉`、`fix: 修复扫描进度复用数不显示`；不使用英文描述。
- 一次提交只做一件事；提交前跑完「验收清单」里的命令与相关手测。

## 目录速览

```text
src/
  App.vue              应用外壳、页面切换、全局快捷键、窗口显示
  main.ts              createApp + Pinia + 全局样式入口
  types.ts             与 Rust serde 结构一一对应的 TS 类型
  lib/api.ts           唯一允许直接 invoke 的地方
  lib/albums.ts        专辑 / 艺术家聚合、排序与过滤（纯函数，无后端）
  lib/format.ts        时间/大小/音质/路径格式化
  lib/lyrics.ts        LRC 解析与当前行计算
  lib/cover.ts         封面按需加载 + 会话缓存
  lib/recent.ts        最近播放记录（moondot.recent）
  lib/player-state.ts  播放现场持久化（moondot.player）
  composables/useSelection.ts  列表多选状态（Set + Shift 锚点，视图/搜索/排序变化时清空）
  stores/ui.ts         主题、音量、当前视图、搜索、Toast、Confirm
  stores/library.ts    曲库、扫描进度、收藏、文件夹、专辑/艺术家派生数据
  stores/player.ts     播放队列、播放状态轮询、歌词、循环/随机
  stores/playlists.ts  多层歌单树：嵌套、移动、整树删除、深度取歌
  components/          TitleBar、SideBar、TrackList、CoverThumb、SelectionBar、BatchTagEditor、QueuePanel、PlayerBar…
  views/               LibraryView、AlbumsView、AlbumView、ArtistsView、ArtistView、NowPlayingView、SettingsView
  styles/tokens.css    设计令牌（明暗主题）
  styles/base.css      重置、应用布局、通用控件
src-tauri/
  src/models.rs        Track / LibraryData / ScanProgress / CoverData / LyricsData / AppInfo
  src/library.rs       扫描、缓存、封面、歌词、文件夹管理
  src/audio.rs         独立音频线程、rodio Player、状态快照、结束事件
  src/ffmpeg.rs        可选 FFmpeg 后端：定位、时长探测、PCM 流式解码
  src/cue.rs           CUE 分轨解析（不拆文件）
  src/tags.rs          标签读写、封面处理、标签编辑数据
  src/media.rs        Windows SMTC 系统媒体控制与全局媒体键
  src/lib.rs           Tauri Builder、插件、状态、命令注册
  capabilities/default.json  权限白名单
  tauri.conf.json      窗口、CSP、打包配置
scripts/dev-prepare.mjs  开发前修复 Windows 调试 exe 的完整性标签
licenses/                第三方字体许可证
```

## 数据流

### 扫描

1. 前端 `library.addFolder()` 调 `tauri-plugin-dialog` 选目录。
2. `invoke('add_library_folder', { folder })` → `library.rs` 规范化路径、写入 `LibraryData.folders`。
3. `walkdir` 枚举音频文件；每个文件先比对缓存的大小与修改时间，一致就整条复用、跳过 `lofty`，不一致才进 `rayon` 并行解析。复用数与解析数通过 `ScanProgress.reused` 上报。
4. 同时扫描 `.cue`：解析后把整轨镜像展开成虚拟曲目，原音频文件不再作为整轨重复加入。`.cue` 自身 mtime 与引用音频都没变时直接复用缓存里的虚拟曲目。
5. 同一轮遍历记录所有目录（包括没有音频的空子文件夹），写入 `LibraryData.folderPaths`；侧栏文件夹树因此能浏览真实目录结构。
6. 每处理 25 首发出 `library:scan-progress` 事件（payload 带 `reused`）；前端 `library.ts` 监听并更新进度条与「复用 N 首」。
7. 扫描完成后排序、写缓存、返回完整 `LibraryData`。

缓存文件：`{app_data_dir}/library.json`，当前 `version = 4`（v1 没有 `cue` 字段，v2 没有音轨/碟片总数与注释字段，v3 没有 `cueMtimes`；v3 缓存会在 `load` 时迁移）。
写入走 `write_cache_atomic`：先写 `library.json.tmp`，旧的 `library.json` 复制为 `.bak`，再 `rename` 覆盖；`load` 解析失败或版本不支持时回退 `.bak`，都失败才重建空库。
修改数据结构时**必须**升版本或在 `load` 时做迁移，否则旧缓存会让新字段为 `null`。

### 曲库浏览与最近播放

1. 专辑 / 艺术家没有后端命令：`lib/albums.ts` 在前端用 `Track` 字段聚合。`albumKey()` 用
   `album + '|' + (albumArtist || artist)` 区分同名不同艺术家的专辑；没有专辑名时按文件夹生成
   「未知专辑 · 文件夹名」分组；CUE 虚拟曲目继承 `.cue` 的专辑与专辑艺术家。
2. `stores/library.ts` 暴露 `allAlbums` / `albumCount` / `artistCount`，专辑与艺术家视图都从这里取数，
   新增浏览视图不要另起一套聚合逻辑（10k 曲库时聚合是纯前端的一次遍历）。
3. 封面通过 `components/CoverThumb.vue` 懒加载：`IntersectionObserver`（`rootMargin: 260px`）进入视口
   才调用 `getCover(path)`，复用 `cover.ts` 的会话缓存；不要一次性拉全部封面。
4. 视图切换走 `ui.navigate()`：详情页（album / artist / now / settings）入 `backStack`，否则清空；
   `ui.back()` 优先弹栈，栈空回 `lastListView`；标题栏返回按钮按 `ui.isTopLevel()` 判断。
   浏览视图的过滤输入框是局部状态，不改 `ui.search`（标题栏搜索只对 `isList` 视图生效）。
5. 最近播放：`lib/recent.ts` 读写 `moondot.recent`（`{ version: 1, ids: string[], at: number[] }`，
   `at` 是用于按天分组的对齐时间戳；上限 200，同一曲目去重后置顶）。只在 `player.loadCurrent()`
   真正开始播放后记录（`autoplay` 且 token 未过期）；`LibraryView` 的 recent 分支按 id 反查曲库、
   惰性过滤失效项、按「今天 / 昨天 / 日期」分组，清空走 `ui.confirm`。
6. CUE 分轨用虚拟 id（`<音频路径>#cue=<start>`）记录，一条分轨一条历史，不要按整轨合并。

### 播放

1. `player.playTracks()` 设定队列并选中索引。
2. `player.ts` → `invoke('audio_load', { path, durationHint, start, segment })`；普通曲目 `start = 0`。
3. `audio.rs` 的专用线程接收命令，用 `rodio::Decoder` 打开文件，挂到常驻 `Player` 上。
4. 前端每 250ms 调 `audio_state` 拉取位置；后端每 100ms 更新快照。
5. 播放自然结束时后端发 `audio:ended` 一次，前端处理循环 / 下一首。
6. 切歌通过递增 `loadToken` 丢弃过期返回，避免快速点击导致状态错乱。

### 播放队列与现场恢复

1. 队列抽屉：`ui.queueOpen` 控制 `QueuePanel.vue`，数据来自 `player.queue` / `index` /
   `upcomingTracks` / `historyTracks`（`history` 存 track id，避免队列编辑后下标错位）；
   双击 `player.jumpTo(index)`，右键菜单复用 `ContextMenu`。切歌高亮由 `player.current` 驱动，
   面板不要自己维护播放状态。
2. 续播：`lib/player-state.ts` 读写 `moondot.player`（`{ version: 1, trackIds, index, position,
   repeat, shuffle }`，队列上限 1000）。只在 `player.ts` 内写入——播放中每 5 秒、暂停 / 切歌 /
   拖动 / 队列变更 / `beforeunload` / `pagehide`；不要在组件里直接写这个 key。
3. 恢复在 `library.init()` 之后执行：按 id 映射回 `Track`，过滤失效项，`loadCurrent(false)` 静默加载
   并保持暂停，失败时逐个剔除坏曲目，最后 `seek(position)`；设置里的「记住播放进度」关闭时
   清除已存现场，不再写入。恢复不能自动出声，也不能因为一个坏文件阻断启动。

### 系统媒体

1. `lib.rs` 在 setup 中把主窗口 HWND 交给 `media.rs`；SMTC 对象与事件监听都活在一个独立的 `moondot-media` 线程里。
2. 前端在曲目/播放状态变化时调用 `media_update` 发送标题、艺术家、专辑、时长与播放状态；后端线程每 250ms 从 `AudioState` 快照补齐进度，即使窗口最小化也能更新时间轴。
3. 封面单独通过 `media_cover` 传递 data URL：后端解码后写入内存流，再用 `DisplayUpdater.SetThumbnail` 设置，避免在媒体线程里重新读文件。
4. 系统媒体按钮（键盘媒体键 / 锁屏 / 控制中心）触发 `media:control` 事件，payload 为 `play|pause|next|prev|stop|forward|rewind`；`player.ts` 复用队列逻辑处理，不另写一套播放状态。
5. 没有当前曲目时清空 SMTC 显示，避免控制中心残留上一首信息。

### CUE 分轨

`src-tauri/src/cue.rs` 只解析、不拆文件：

1. `library.rs` 扫描到 `.cue` 后用 `decode_text` 读文本（兼容 GBK / UTF-16 / BOM），
   以 CUE 所在目录解析 `FILE` 相对路径。
2. `build_cue_tracks()` 按音频文件分组，相邻 `INDEX 01` 之间即为一轨；最后一轨到文件末尾。
   虚拟曲目 id 为 `<音频路径>#cue=<start>`，收藏 / 歌单因此可以稳定区分同一镜像里的不同轨。
3. 每个虚拟曲目带 `cue: { cuePath, start, end }`，`duration = end - start`；原音频文件从普通扫描结果里剔除。
4. 播放时 `audio_load` 传入 `start` 与 `segment`；`open_source()` 先 `try_seek(start)`，再用
   `SegmentSource` 在 `segment` 处结束。FFmpeg 后端在启动参数里直接定位到 `start`，外层同样包
   `SegmentSource`。
5. 拖动进度是相对当前虚拟曲目的；`SegmentSource::try_seek` 会换算成文件内的绝对位置。

### 标签编辑

1. 前端 `TagEditor.vue` 通过 `get_editable_tags` 读取**原始**标签值（没有的字段返回 `null`，不用展示用回退值覆盖文件）。
2. 保存时 `update_track_tags` 在 `spawn_blocking` 里调用 `tags::write_tags`，用 lofty 写回原文件；不生成副本。
3. 写入成功后刷新缓存中的 `Track`，并让前端 `cover` 缓存失效；正在播放的曲目通过 `player.refreshTrack` 更新。
4. CUE 虚拟曲目不允许编辑（标签属于 `.cue` 和整轨镜像），前端入口置灰，后端也会拒绝。
5. 国内播放器可能把加密数据写进注释（`163 key(Don't modify):`）；编辑器隐藏这类注释，且用户不清空/修改时保存不会覆盖它。
6. 封面读取限制 8MB；替换/移除封面会清空所有图片类型，避免旧图片继续被当成封面。

### 批量标签编辑与多选

1. 列表多选由 `composables/useSelection.ts` 管理：`Set<string>` + Shift 锚点，按当前可见顺序取范围；
   视图 / 搜索 / 排序变化时清空。`TrackList` / `TrackRow` 的复选框列与 `LibraryView` 的
   `.table-head.track-grid` 列模板必须同步，否则虚拟滚动行高与表头错位。
2. 批量写入走 `batch_update_tracks(paths, patch)`（`BatchTagPatch`）：`Option` 缺省 = 不改，
   `Some("")` / `Some(0)` = 清空，只写开启的字段，其余标签与 `163 key` 注释保持原样。
3. 每个文件在 `spawn_blocking` 里先读 `get_editable_tags` 原值、合并 patch，再调用 `tags.rs` 的
   `write_tags_with_cover`；封面只解码一次复用。写文件顺序执行，单文件失败不中断。
4. CUE 虚拟曲目、`canWrite=false` 的只读格式与不在曲库里的路径分别进入 `skipped` / `failed`，
   由 `BatchTagEditor.vue` 展示成可复制清单；不要静默丢弃。
5. 取消用 `LibraryState.batch_cancel`（`AtomicBool`）+ `cancel_batch_tags` 协作式检查；已写入的
   不回滚，结果里 `cancelled=true` 要与实际写入数一致。
6. 进度事件 `tags:batch-progress`（`BatchTagProgress { done, total, current }`）每 10 个文件或
   每 300ms 发送一次；前端只在弹窗打开时监听，关闭后必须解绑。
7. 批量完成后对返回的 `Track` 调 `library.updateTrack`、`player.refreshTrack`、`invalidateCover`，
   并异步保存曲库缓存；不要再从磁盘全量重扫。

### 解码回退

`audio.rs` 的 `open_source()` 先尝试内置 `rodio::Decoder`（Symphonia）。失败时才调用
`ffmpeg.rs`，把外部 FFmpeg 的 PCM 输出包装成自定义 `Source`：

1. `ffmpeg::resolve()` 按 `MOONDOT_FFMPEG` → 应用目录 → PATH 查找 `ffmpeg.exe`，结果用 `OnceLock` 缓存。
2. 启动 `ffmpeg -f f32le -ac 2 -ar 48000 pipe:1`，从 stdout 预读 16 KiB 后开始播放。
3. `try_seek` 杀掉旧进程，带 `-ss` 重新启动；`Source::total_duration` 使用扫描时记录的时长。
4. 仍找不到 FFmpeg 时返回明确的播放错误；核心格式不依赖 FFmpeg。

`library.rs` 在 lofty 读不到时长时会用 `ffmpeg::probe_duration()` 兜底，保证 WMA / APE 等
格式在列表里有正确时长。修改解码逻辑时保持「内置优先、FFmpeg 只做回退」这个顺序。

### 多层播放列表与按层随机

1. `Playlist.parentId` 表示父列表；`null` 为顶层。读取时会把缺失父级或成环的数据修复为顶层，避免历史数据损坏整棵树。
2. `children()` / `flatList` 提供树和带缩进的扁平列表；`descendantIds()` 带环保护，`trackIdsDeep()` 汇总整棵子树并去重。
3. `SideBar` 的 `PlaylistNode` 支持拖动重排：拖到另一个列表行上成为它的子列表，拖到「播放列表」标题上回到顶层；`move()` 会拒绝把列表移进自己的子树。
4. 删除使用 `removeTree()`：连同子列表一起删；普通 `remove()` 只删自己并把子列表提升到原父级。
5. 文件夹树由扫描结果里的 `LibraryData.folderPaths`（真实目录，含空子文件夹）和 `Track.folder` 共同构建：`folderIndex` 先建立完整目录父子关系，再叠加曲目数量；旧缓存没有 `folderPaths` 时会退回只看曲目路径。`folderTracksDeep()` 取整棵子树。
6. 每个 `PlaylistNode` / `FolderNode` 悬停时显示随机按钮：`shuffleAndPlay()` 打开随机模式后，从该节点整棵子树的去重曲目里随机起播。顶层列表随机就是「大范围随机」，子列表 / 子文件夹随机就是「只在某一层随机」。

### 持久化

| 内容 | 位置 | key |
| --- | --- | --- |
| 曲库索引 | 系统应用数据目录 `library.json` | — |
| 主题 / 主题色 / 界面密度 / 音量 / 静音 | `localStorage` | `moondot.ui` |
| 收藏 | `localStorage` | `moondot.favorites` |
| 歌单 | `localStorage` | `moondot.playlists` |
| 最近播放 | `localStorage` | `moondot.recent` |
| 播放现场（队列 / 进度 / 循环 / 随机） | `localStorage` | `moondot.player` |

`public/theme-init.js` 在首帧前读取 `moondot.ui`，把 `data-theme`、`data-density`、`data-accent` 与主题色变量写到 `<html>`，避免主题闪烁。
改主题存储格式时要同步修改这个脚本。

## 设计系统

- 只使用 `src/styles/tokens.css` 里的 CSS 变量，不要在组件里硬编码颜色。
- 主题通过 `html[data-theme="light" | "dark"]` 切换；`ui.setTheme()` 负责持久化与系统主题监听。
- 默认主色是玉石绿（明色 `#2f9e82` / 暗色 `#6fd6b8`）；设置里可切换 6 组预设色或任意自定义色。自定义色的深浅、悬停色、选中底色由 `[data-accent="custom"]` 规则用 `color-mix` 推导。
- 界面密度通过 `html[data-density="compact" | "standard" | "spacious"]` 控制，只调整 `--sidebar-width`、`--row-height`、`--page-px` 等布局变量。
- 字体：`Noto Sans SC Variable`（`@fontsource-variable/noto-sans-sc`，SIL OFL 1.1，本地打包）；标题同样使用它，依靠字重区分层级。
- 布局：侧栏、标题栏、播放条、列表行高都由 CSS 变量控制；标准密度为 `232px` / `44px` / `86px` / `56px`，紧凑与宽松会整体缩放。虚拟滚动从 `--row-height` 读取行高，不要在前端另写死数字。
- 通用类：`.icon-btn`、`.btn`（`btn-primary/soft/ghost/danger/sm`）、`.field`、`.chip`、`.range`、`.track-grid`。
- 文案使用中文，语气安静、克制；不要加入感叹号堆砌或营销话术。
- 动效保持短（120–240ms），新增动画考虑 `prefers-reduced-motion`。

## IPC 命令清单

前端只通过 `src/lib/api.ts` 调用，命令名与参数名必须与 Rust 保持一致
（Rust 用 snake_case，JS 侧用 camelCase 传参，Tauri 会自动转换）。

| 命令 | 参数 | 返回 |
| --- | --- | --- |
| `get_library` | — | `LibraryData` |
| `add_library_folder` | `folder` | `LibraryData` |
| `rescan_library` | — | `LibraryData`（增量，复用未改文件） |
| `rebuild_library` | — | `LibraryData`（忽略缓存，完整重读） |
| `remove_library_folder` | `folder` | `LibraryData` |
| `get_cover` | `path` | `CoverData \| null` |
| `get_lyrics` | `path` | `LyricsData \| null` |
| `get_editable_tags` | `path` | `EditableTags` |
| `tag_cover_preview` | `path`（本地图片） | `string`（data URL） |
| `update_track_tags` | `update`（`TagUpdate`） | `Track` |
| `batch_update_tracks` | `paths`, `patch`（`BatchTagPatch`） | `BatchTagResult` |
| `cancel_batch_tags` | — | `void` |
| `app_info` | — | `AppInfo` |
| `audio_state` | — | `AudioSnapshot` |
| `audio_load` | `path`, `durationHint`, `start`, `segment` | `AudioSnapshot` |
| `audio_play` / `audio_pause` / `audio_stop` | — | `void` |
| `audio_seek` | `position`（秒） | `void` |
| `audio_set_volume` | `volume`（0–1） | `void` |
| `media_update` | `update`（`MediaUpdate`） | `void` |
| `media_cover` | `cover`（data URL 或 `null`） | `void` |

事件：`library:scan-progress`（`ScanProgress`）、`audio:ended`（无载荷）、`media:control`（`play\|pause\|next\|prev\|stop\|forward\|rewind`）、
`tags:batch-progress`（`BatchTagProgress`）。
改事件名时同步改 `library.rs` / `audio.rs` 与前端监听处。

## 如何新增一个功能

以「歌曲评分」为例：

1. **Rust 数据结构**：在 `models.rs` 给 `Track` 加字段（serde camelCase），考虑缓存迁移。
2. **命令**：在 `library.rs` 写 `#[tauri::command]`，在 `lib.rs` 的 `invoke_handler` 注册。
3. **权限**：如果用到新的 Tauri API，在 `capabilities/default.json` 补权限；如果访问外部资源，在 `tauri.conf.json` 的 `csp` 补来源。
4. **类型**：同步 `src/types.ts`。
5. **API 封装**：只在 `src/lib/api.ts` 增加方法。
6. **状态**：需要跨组件共享才进 Pinia store；纯局部状态留在组件里。
7. **UI**：复用 `components/` 里已有控件与设计令牌，不要另起一套样式。
8. **验证**：`pnpm build` 必须过；再跑 `pnpm tauri dev` 手动点一遍相关路径。

新增格式支持时，先确认 Symphonia 是否有对应解码器；目前依赖 `symphonia-all`。
如果要接 FFmpeg 后端，建议新增 `src-tauri/src/decoder/` 抽象，不要直接把 ffmpeg 调用散落在 `audio.rs`。

## 不变量（不要破坏）

1. **播放引擎只活在 `moondot-audio` 线程里**。`MixerDeviceSink` / `Player` 不要跨线程移动或放进 Tauri 全局状态；命令通过 channel 传递。
2. **`audio.rs` 需要 `use rodio::Source;`**，否则 `total_duration()` 不可用。
3. **前端不能直接读文件系统**。所有文件操作走 Rust 命令；封面走 base64 data URL。
4. **不要引入网络请求**。CSP 是 `default-src 'self'`，任何远端字体 / 图片 / 统计都会失败，也违背产品定位。
5. **列表虚拟滚动行高由 `--row-height` 决定**。`TrackRow` 用变量设置高度，`TrackList` 从计算样式读取；改密度变量后两者必须同步，不要新增写死的行高常量。
6. **主窗口 `visible: false`**，由前端 `getCurrentWindow().show()` 显示；`lib.rs` 有 3 秒兜底显示。改动初始化顺序时保留兜底。
7. **快速连续切歌靠 `loadToken` 防竞态**，不要删。
8. **收藏 / 歌单 / 主题 key 不要改名**，否则用户数据丢失；需要迁移就写迁移逻辑。
9. **Rust 侧不要阻塞主线程**：扫描 / 解析使用 async + rayon，命令保持轻量。
10. **类型严格**：`tsconfig` 开了 `strict` 与 `noUnusedLocals`；不要用 `any` 绕过。
11. **FFmpeg 必须是可选的**：不要把它加进 Cargo 依赖或安装包。找不到时只影响额外格式，
    核心格式必须继续由 Symphonia 播放。播放用的 FFmpeg 进程只能由 `audio.rs` 的音频线程创建和回收；
    `probe_duration()` 只做短期元数据探测，可以在扫描线程运行。
12. **CUE 是虚拟曲目**：不要拆文件、不要复制音频。`Track.path` 必须保留原镜像路径，
    `Track.cue.start/end` 是秒；`audio_load` 的 `start`/`segment` 由 `player.ts` 传入，
    不要在前端自己裁剪音频。`.cue` 引用的音频文件不要再次作为普通曲目加入。
13. **标签编辑写原始值**：`get_editable_tags` 返回的是文件里的真实标签，不要用 `Track` 的展示回退
    （如“未知艺术家”）作为编辑初值，否则一次保存会把回退文本写进文件。CUE 虚拟曲目禁止编辑；
    `163 key(Don't modify):` 注释必须保留；移除/替换封面要清空所有图片类型。
14. **主题色与密度必须首帧生效**：新增/改名 `moondot.ui` 字段时同步改 `ui.ts` 与 `public/theme-init.js`；
    自定义主题色只写 `--accent-base` / `--accent-contrast`，其余色阶交给 `tokens.css` 的 `data-accent` 规则。
15. **SMTC 只在 `moondot-media` 线程初始化**：`SystemMediaTransportControls` 与事件处理器不能跨线程移动；
    更新显示时必须先 `DisplayUpdater::ClearAll()` 再 `SetType(MediaPlaybackType::Music)`，否则 Windows 会报
    `0x80070032` 并清空标题/艺术家。系统按钮只能通过 `media:control` 事件回到前端处理，不要在 Rust 侧直接切歌。
16. **SMTC 缩略图与元数据分开同步**：`media_cover` 在 `media_update` 之后发送；`ClearAll()` 会同时清掉缩略图，清空封面时必须重新设置媒体类型和当前元数据，否则控制中心会变成空白。
17. **歌单是树，不是平铺数组**：`Playlist.parentId` 是唯一层级来源；读取必须修复孤儿/环，移动必须拒绝移进自己的子树，删除整棵子树用 `removeTree()`。按层随机一律走 `trackIdsDeep()`，不要只读当前层 `trackIds`，否则“大范围随机”会漏掉子列表。
18. **批量写入只写开启的字段，且单文件失败不中断**：`BatchTagPatch` 的 `Option` 缺省表示不改，`Some("")` / `Some(0)` 才是清空；
    必须先读原始标签再合并 patch，CUE / 只读 / 缺失文件分别进 `skipped` / `failed`，不能静默跳过；
    取消是协作式的（`batch_cancel`），已写入的内容不回滚，结果要与实际写入数一致。

## 常见坑

- **PowerShell 禁止 `pnpm.ps1`**：用 `pnpm.cmd` 或 `cmd /c`，不要改系统策略。
- **Tauri 前端路由**：本项目没有 vue-router，页面是 `ui.view` 状态机，别引入路由增加体积。
- **`onMounted` 里调用 Tauri API** 要 try/catch：`pnpm dev` 在浏览器里没有 `window.__TAURI_INTERNALS__`。
- **lofty 没有 `year()`**：用 `tag.date().map(|d| d.year as u32)`，`Timestamp.year` 是公开字段。
- **`rodio::Player` 的 `empty()`** 表示队列空，不是「暂停」；暂停用 `is_paused()`。
- **扫描结果必须去重**：同一首歌可能通过父 / 子文件夹被加入两次，`library.rs` 用规范化路径去重。
- **CUE 编码**：`.cue` 可能是 GBK / UTF-16 / 带 BOM；统一走 `decode_text`，解析器也会剥离开头的 BOM。
- **CUE 时长**：不要用整轨时长当虚拟曲目时长；`build_cue_tracks()` 用下一轨 `start` 或文件末尾计算 `end`，音频层再用 `SegmentSource` 截断。
- **歌词编码**：`.lrc` 可能是 GBK / UTF-16，`decode_text` 已处理；新增读取路径时复用它。
- **封面体积**：内嵌封面可能很大，后端限制 8MB；不要在前端把原图反复解码。
- **窗口按钮**：无边框窗口需要 `core:window:allow-*` 权限；新增最小化 / 最大化相关调用先看 capabilities。
- **图标**：改 `scripts/generate_icon.py` 后要重跑 `python scripts/generate_icon.py` 与 `pnpm tauri icon ...`，只改 PNG 不会更新 `.ico`。
- **构建产物**：`dist/`、`src-tauri/target/`、`node_modules/`、`release/` 不提交。
- **从沙箱 / 低完整性环境复制出来的 exe 启动即崩溃（0xc0000409，WebView2 拒绝访问）**：先看 `icacls MoonDot.exe` 末尾的 Mandatory Label。如果是 `Low Mandatory Level`，执行 `icacls MoonDot.exe /setintegritylevel medium`；这是 Windows 完整性级别问题，不是应用代码问题。`pnpm tauri dev` 会通过 `scripts/dev-prepare.mjs` 在启动前自动修复。
- **字体**：界面字体由 `@fontsource-variable/noto-sans-sc` 提供，`main.ts` 已引入；不要改回 Segoe UI / 微软雅黑，也不要引用在线字体。新增字体必须把 OFL/Apache 等许可证副本放进 `licenses/`。
- **NSIS 安装包首次构建**：Tauri 会从 GitHub 下载 `nsis_tauri_utils`；网络受限时可设置 `NSIS_PATH` 指向本机 NSIS 目录。安装包默认装到 `%LOCALAPPDATA%\MoonDot`，不需要管理员权限。
- **安装路径记忆**：NSIS 会从 `HKCU\Software\归尘回梦\MoonDot` 读取上次安装目录。测试安装不要用临时路径，测试后应删除该键，否则用户正式安装时会被带到测试目录。
- **FFmpeg 定位**：测试 FFmpeg 回退时设置 `MOONDOT_FFMPEG` 指向 `ffmpeg.exe`；也可以把 `ffmpeg.exe` 放到应用目录。`ffmpeg::resolve()` 有进程内缓存，改环境变量后需重启应用。FFmpeg 缺失不是 bug，核心格式仍应正常播放。
- **主题色 / 密度**：`ui.setAccent()` 只接受 `#rrggbb`，`null` 表示恢复默认；`ui.setDensity()` 只接受三个枚举值。保存后刷新页面应无闪烁，若闪烁检查 `theme-init.js`。
- **SMTC 元数据**：`DisplayUpdater` 的 `ClearAll()` 会重置媒体类型；顺序必须是 ClearAll → SetType → MusicProperties → Update。窗口句柄必须取主窗口（`main`），不是 WebView 子窗口。

## 代码风格

- Vue：`<script setup lang="ts">`，组件名 PascalCase，文件名与组件名一致。
- 组合式函数以 `use` 开头；store 用 `defineStore('name', () => { ... })` 的 setup 写法。
- 导入顺序：Vue → 第三方 → 本地组件 → store/lib → 类型。
- 模板事件处理器尽量写 `@click="player.toggle()"`，避免把事件对象误传给无参函数。
- 注释只解释「为什么」，不复述代码；中文注释可以。
- 不要为了小功能引入新依赖；优先用现有 Vue / Pinia / lucide / 原生 API。

## 验收清单

提交前至少完成：

```bash
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
pnpm tauri dev
```

手动检查：

- [ ] 冷启动能看到窗口（无白屏、无主题闪烁），关闭 / 最小化 / 最大化正常。
- [ ] 添加含中文路径的文件夹，扫描进度正常，曲目信息与封面正确。
- [ ] 播放 MP3 / FLAC / M4A / OGG，暂停、拖动、音量、切歌、播完自动下一首。
- [ ] 含 `.cue` 的专辑只显示分轨曲目（不重复显示整轨），每轨时长正确，切轨位置正确，拖动和收藏正常。
- [ ] 标签编辑器能读取/保存标题、艺术家、专辑、年份、音轨/碟片、注释、歌词与封面；CUE 曲目入口为只读；保存后列表与正在播放页同步更新。
- [ ] 收藏、创建歌单、加入歌单、重启应用后数据仍在。
- [ ] 歌单可拖到另一个歌单下形成多层；父/子列表的计数正确；删除父列表会连同子列表删除；每个歌单和文件夹的随机按钮只从该节点整棵子树取歌。
- [ ] 明 / 暗 / 跟随系统切换正常，重启后保持。
- [ ] 主题色预设/自定义、三档界面密度即时生效，重启后保持，首屏无闪烁。
- [ ] 搜索、排序、空状态、右键菜单、弹窗、Toast 不遮挡播放条。
- [ ] 快速连点下一首不崩、不串歌。
- [ ] 播放时系统媒体中心显示曲名/艺术家/封面缩略图且进度更新；键盘媒体键与系统浮层能播放/暂停/切歌，最小化后仍有效。
- [x] `pnpm build` 的产物 gzip 体积没有明显膨胀（0.1.0 为 65.95 kB gzip，0.2.0 为 79.54 kB gzip，约 +20.6%，主要来自专辑 / 艺术家 / 队列 / 批量编辑视图与 3 个新 lib）。

### 0.2.0 目标验收（实现完成后逐项勾选，细则见 `docs/ROADMAP-0.2.0.md` §7）

- [x] 专辑 / 艺术家入口与详情页；未知专辑按文件夹分组；CUE 归组与排序正确；1000 专辑滚动不卡。（M2，2026-12-09，构建已核验；桌面 GUI 交互与 1000 专辑滚动未手测）
- [x] 多选：Ctrl / Shift / Ctrl+A / Esc；操作条显示与取消；从歌单移除、批量收藏。（M3，2026-12-09，构建已核验；桌面 GUI 交互未手测）
- [x] 批量编辑：50 / 500 首、可取消、只读与 CUE 跳过、失败清单、封面设置与移除、其他字段不丢、163 key 注释保留。（M3，2026-12-09，Rust 单测覆盖 patch 合并/跳过/取消；桌面 GUI 与 50/500 首实测未做）
- [x] 队列面板：跳播 / 移除 / 清空 / 右键下一首播放；随机与循环下显示正确。（M4，2026-12-09，构建已核验；桌面 GUI 交互未手测）
- [x] 续播：重启恢复且不自动播放；文件失效降级；开关生效。（M4，2026-12-09，构建已核验；桌面 GUI 交互未手测）
- [x] 最近播放：记录去重与置顶、重启保留、失效清理、清空确认；随机 / 循环下不异常。（M2，2026-12-09，构建已核验；桌面 GUI 交互未手测）
- [x] 增量扫描：二次扫描加速有记录；重建索引可用；模拟中断不损坏索引。（M1，2026-12-09，实测见 `CHANGELOG.md` [Unreleased]；桌面端 GUI 交互未手测）
- [x] 新增 localStorage key（`moondot.recent`、`moondot.player`）与缓存版本变更已写入文档且不覆盖旧数据。（`moondot.recent`、`moondot.player` 与缓存版本 3 → 4 均已写入文档；现有 key 未改名）
- [ ] 0.1.0 验收清单全部回归通过。

## 联系与许可

MoonDot 由 **归尘回梦** 维护，MIT License。
做改动时保持界面与交互的克制：这个应用的价值在于「不打扰」。
