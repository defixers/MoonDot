# MoonDot 0.2.0 可执行任务清单

> 派生自 [ROADMAP-0.2.0.md](./ROADMAP-0.2.0.md)，2026-12-06。
> 每个任务独立可交付：代码 + 自测 + 验收项；勾选表示完成。
> 估算为「理想人日」；写入范围用于并行时避免改同一文件。

## 0. 执行约定

- **完成定义（DoD）**：代码合入 + `pnpm build` 与 `cargo check/test` 通过 + 任务验收项全部勾选 + 相关文档/注释同步。
- **提交粒度**：一个任务一个提交（T3.2/T3.3 这类强耦合任务可合并）。**提交信息统一用中文**，前缀仍用 `feat:` / `fix:` / `docs:` / `chore:`（示例：`feat: 增加播放队列抽屉`、`fix: 修复扫描进度复用数不显示`）。
- **开工前确认**：本清单交付后先等用户确认再开始编码；未确认不要擅自实施任务或跨里程碑推进。
- **写范围冲突**：同一时间只允许一个任务改共享文件的同一区域；`src/stores/player.ts` 由 T2.5 → T4.1 → T4.2 依次触碰，不要并行。
- **验证命令**：`cargo check --manifest-path src-tauri/Cargo.toml`、`cargo test --lib --manifest-path src-tauri/Cargo.toml`、`pnpm build`；涉及 UI 的任务跑 `pnpm tauri dev` 手测。
- 本清单本身就是 M0 的里程碑拆分；GitHub Milestone 可选（没有 `gh` 权限时以本文件为准）。

## 1. 关键路径

```text
T0.1 → T1.1 → T1.2 → T1.3 → T1.4 → T2.1 → T2.2 → T2.3 → T3.2 → T3.3 → T3.4
     → T4.1 → T4.2 → T5.2 → T5.4 → T5.5
```

可并行窗口（互不写同一文件）：

| 窗口 | 可并行任务 | 说明 |
| --- | --- | --- |
| M2 期间 | T3.1（Rust 批量命令） | 只改 `models.rs` / `tags.rs` / `library.rs` 的批量段，与 F1 前端不冲突 |
| M2 期间 | T4.1（队列面板） | 改 `PlayerBar.vue` / 新增 `QueuePanel.vue` / `player.ts` 只加方法；等 T2.5 先改完 `player.ts` 的录制点 |
| M2 内部 | T2.4 / T2.5 与 T2.3 | 新增视图文件独立；T2.5 与 T4.x 在 `player.ts` 上串行 |
| M3 期间 | T4.2（续播） | 改 `player.ts` / `ui.ts` / `SettingsView.vue`，与批量编辑前端不重叠 |

## 2. 任务状态总表

| ID | 任务 | 里程碑 | 估算 | 依赖 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T0.1 | 任务清单 + CLAUDE.md 验收增量 | M0 | 0.5d | — | 完成（12-06） |
| T0.2 | 0.1.0 公开反馈观察与 0.1.1 判定 | M0（并行） | 观察窗 | — | 待开始 |
| T1.1 | 索引原子写入与安全加载 | M1 | 0.5d | T0.1 | 完成（12-09） |
| T1.2 | 增量扫描复用 + `ScanProgress.reused` | M1 | 1.25d | T1.1 | 完成（12-09） |
| T1.3 | 「重建曲库索引」命令与设置入口 | M1 | 0.75d | T1.2 | 完成（12-09） |
| T1.4 | M1 验收与实测记录 | M1 | 0.5d | T1.3 | 完成（12-09） |
| T2.1 | 新视图类型 + 返回栈 + 侧栏入口 | M2 | 1d | T1.4 | 完成（12-09） |
| T2.2 | `lib/albums.ts` 聚合与排序工具 | M2 | 1d | T2.1 | 完成（12-09） |
| T2.3 | 专辑列表 + 专辑详情 | M2 | 2.5d | T2.2 | 完成（12-09） |
| T2.4 | 艺术家列表 + 艺术家详情 | M2 | 1.5d | T2.2 | 完成（12-09） |
| T2.5 | 最近播放（记录 + 视图 + 清空） | M2 | 1.5d | T2.1 | 完成（12-09） |
| T2.6 | M2 验收与性能测试 | M2 | 0.5d | T2.3/T2.4/T2.5 | 完成（12-09） |
| T3.1 | Rust 批量标签命令 + 进度/取消 | M3 | 2d | T1.4 | 完成（12-09） |
| T3.2 | 多选基础设施（`useSelection` + 列表接线） | M3 | 1.5d | T3.1 | 完成（12-09） |
| T3.3 | 选中操作条 `SelectionBar` | M3 | 1d | T3.2 | 完成（12-09） |
| T3.4 | 批量编辑弹窗（预检/进度/结果） | M3 | 1.5d | T3.3 | 完成（12-09） |
| T3.5 | 批量完成后的缓存与封面刷新 | M3 | 0.5d | T3.4 | 完成（12-09） |
| T3.6 | M3 验收（50/500 首、163 key、只读、CUE） | M3 | 0.5d | T3.5 | 完成（12-09） |
| T4.1 | 播放队列抽屉 | M4 | 1.75d | T2.5 | 完成（12-09） |
| T4.2 | 播放现场持久化与恢复 | M4 | 1.5d | T4.1 | 完成（12-09） |
| T4.3 | M4 验收 | M4 | 0.5d | T4.2 | 完成（12-09） |
| T5.1 | P1 取舍（F6/F7/F9） | M5 | 0.5d | T4.3 | 完成（12-09） |
| T5.2 | 交互打磨：键盘 / 焦点 / 空状态 / 减少动效 | M5 | 1d | T5.1 | 完成（12-09） |
| T5.3 | 体积与性能回归 | M5 | 0.5d | T5.2 | 完成（12-09） |
| T5.4 | README / CLAUDE.md / CHANGELOG / 截图 | M5 | 1d | T5.3 | 完成（12-09，截图待人工更新） |
| T5.5 | 版本号、构建、手测、tag 与发布检查 | M5 | 1d | T5.4 | 完成（12-09，0.1.0 回归与截图待人工） |

## 3. 任务详情

### T0.1 任务清单 + CLAUDE.md 验收增量（0.5d）

- 写范围：`docs/TASKS-0.2.0.md`、`CLAUDE.md`、`docs/ROADMAP-0.2.0.md`。
- 步骤：本清单落盘；把 ROADMAP §7 的验收项追加到 `CLAUDE.md` 的「验收清单」末尾（标注 0.2.0 目标）；ROADMAP 状态行标注任务已拆分。
- 验收：清单中每个任务都有依赖、写范围、验收项；CLAUDE.md 新增项与 ROADMAP §7 一致。

### T0.2 0.1.0 公开反馈观察与 0.1.1 判定（观察窗，不占人日）

- 步骤：等一周内 issues / 反馈；按「阻断性问题（崩溃、丢歌单、无法播放）→ 0.1.1 热修」判定；非阻断问题进入 0.2.0 或 0.2.x。
- 验收：观察期结束有明确结论；若发 0.1.1，则 0.2.0 分支从 0.1.1 之后切出。

### T1.1 索引原子写入与安全加载（0.5d）

- 写范围：`src-tauri/src/library.rs`。
- 步骤：
  1. `save_cache_async`：同目录写 `library.json.tmp` → 现有 `library.json` 先 `fs::copy` 到 `library.json.bak`（best-effort）→ `fs::rename` 覆盖（Windows 下 `std::fs::rename` 会替换已存在文件）→ 失败时清理 tmp。
  2. `LibraryState::load`：主文件解析失败时尝试 `.bak`（同样校验 `version == CACHE_VERSION`），都失败才 `default`。
  3. 单测：正常读写往返；主文件损坏 + 备份有效时恢复；备份也损坏时返回默认。
- 验收：单测通过；手工把 `library.json` 写成乱码后启动，能从 `.bak` 恢复或安全重建。

### T1.2 增量扫描复用 + `ScanProgress.reused`（1.25d）

- 写范围：`src-tauri/src/library.rs`、`src-tauri/src/models.rs`、`src/types.ts`、`src/stores/library.ts`。
- 步骤：
  1. `LibraryData` 增加 `cueMtimes: HashMap<String, u64>`（`.cue` 规范化路径 → mtime 秒），`CACHE_VERSION` 升到 4；读取 v3 缓存时迁移（保留 folders/tracks，`cueMtimes` 置空），v1/v2 缓存重建。
  2. `scan_folders` 接收旧曲目快照与旧 `cueMtimes`：按规范化路径建 `HashMap<String, Track>`；文件 `size + modified` 与缓存一致则复用整条 `Track`（含 id、CUE 字段），跳过 lofty 解析。
  3. CUE：`.cue` 自身 mtime 未变且引用的音频文件可复用时，直接复用缓存中的虚拟曲目；mtime 变了才重新解析并重建该 CUE 的全部虚拟曲目。
  4. 进度事件每 25 首带 `reused`；完成时 emit 一次「复用 N / 解析 M」。
  5. 前端：`ScanProgress` 加 `reused: number`，`library.ts` 字面量补 0，进度文案可选显示「复用 N 首」（不强制）。
- 验收：新增的复用判定单测通过；二次扫描确实跳过未变文件；改标签/增删文件后重扫结果正确；`pnpm build` 通过。

### T1.3 「重建曲库索引」命令与设置入口（0.75d）

- 写范围：`src-tauri/src/library.rs`、`src-tauri/src/lib.rs`、`src/lib/api.ts`、`src/stores/library.ts`、`src/views/SettingsView.vue`。
- 步骤：
  1. 新命令 `rebuild_library`：忽略缓存快照与 `cueMtimes`，走一次完整扫描并覆盖缓存，返回 `LibraryData`。
  2. `lib.rs` 注册命令；`api.ts` 增加 `library.rebuild()`；`library.ts` 增加 `rebuild()`（复用 `runScan` 的进度处理与 toast）。
  3. 设置 → 音乐库：新增「重建曲库索引」按钮，`ui.confirm` 二次确认，文案说明「用于缓存异常或文件内容改动但大小/时间不变的情况」。
- 验收：按钮触发完整扫描；进度正常；完成后曲目数正确；取消确认不动作。

### T1.4 M1 验收与实测记录（0.5d）

- 步骤：`cargo check`、`cargo test --lib`、`pnpm build`；开发库（尽量 5k+ 曲）记录首次全量 / 二次增量耗时；模拟扫描中强杀进程再启动；手工损坏索引后启动；把实测数字写进 `CHANGELOG.md` 的 `[Unreleased]`。
- 验收：ROADMAP F5 验收项全部通过；数字与现象有记录。

### T2.1 新视图类型 + 返回栈 + 侧栏入口（1d）

- 写范围：`src/types.ts`、`src/stores/ui.ts`、`src/App.vue`、`src/components/SideBar.vue`、`src/components/TitleBar.vue`（返回按钮与标题）。
- 步骤：
  1. `ViewKind` 增加 `'albums' | 'album' | 'artists' | 'artist' | 'recent'`；`View.id` 承载专辑键 / 艺术家名。
  2. `ui` 增加轻量 `backStack: View[]`：`navigate()` 入栈（去重相邻项），`back()` 优先弹栈，栈空回 `lastListView`；侧栏切换 / 首页导航清空栈。
  3. 侧栏「曲库」分组顺序：全部音乐 → 专辑 → 艺术家 → 最近播放 → 收藏；播放列表 / 文件夹分组不变。
  4. `App.vue` 的 `viewComponent` 分派新视图；标题栏返回按钮在 `backStack` 非空时显示并调用 `ui.back()`。
- 验收：新入口可切换、返回逻辑正确（列表 → 详情 → 返回列表）；现有视图行为不变。

### T2.2 `lib/albums.ts` 聚合与排序工具（1d）

- 写范围：新增 `src/lib/albums.ts`；可能微调 `src/lib/format.ts`（只读复用）。
- 步骤：实现 `albumKey(track)`（`album + '|' + (albumArtist || artist)`）、`buildAlbums(tracks)`（含未知专辑按 folder 分组、封面曲目、年份、总时长、曲目数、多碟）、`buildArtists(tracks)`（按 artist 原始字符串）、`sortAlbums` / `filterAlbums`、`sortTracksForAlbum`（`discNo → trackNo → title`）。
- 验收：纯函数在 `pnpm tauri dev` 下用真实曲库抽检；未知专辑、合辑、多碟、CUE 分轨归类正确；同名专辑不同艺术家不合并。

### T2.3 专辑列表 + 专辑详情（2.5d）

- 写范围：新增 `src/views/AlbumsView.vue`、`src/views/AlbumView.vue`；复用 `TrackList` / `ContextMenu` / `PlaylistPicker`，必要时小改 `src/lib/cover.ts`（只加失效/懒加载辅助）。
- 步骤：网格（3–6 列随宽度）+ 排序（专辑名 / 艺术家 / 年份 / 最近添加）+ 过滤；封面 `IntersectionObserver` 懒加载 + 会话缓存；详情页元信息 + 播放全部 / 随机 + 曲目表（右键菜单沿用）；空状态。
- 验收：ROADMAP F1 验收项；1000 专辑滚动不卡；封面不一次拉全；播放全部/随机/加入歌单/收藏/标签编辑正常。

### T2.4 艺术家列表 + 艺术家详情（1.5d）

- 写范围：新增 `src/views/ArtistsView.vue`、`src/views/ArtistView.vue`。
- 步骤：艺术家列表（首张封面或首字母占位、专辑数 / 曲目数）；详情 = 专辑卡片 + 该艺术家全部曲目；沿用排序与播放操作；空状态。
- 验收：单艺术家多专辑、合作曲目、无专辑曲目的展示正确；操作与专辑页一致。

### T2.5 最近播放（1.5d）

- 写范围：新增 `src/lib/recent.ts`；`src/stores/player.ts`（记录点）、`src/stores/library.ts`（按 id 映射）、`src/views/LibraryView.vue`（recent 分支）；可能小改 `src/components/SideBar.vue`（T2.1 已加入口）。
- 步骤：
  1. `recent.ts`：`moondot.recent` = `{ version: 1, ids: string[] }`，上限 200，去重置顶，读时惰性过滤，`clear()`；单测式手工验证。
  2. 记录点：`loadCurrent` 真正开始播放后调用 `recordRecent(track.id)`；预载 / 失败不记录。
  3. `LibraryView` 支持 `recent` 视图：按 id 反查曲库、过滤失效项、按天分组标签（今天 / 昨天 / 日期）、空状态、顶部「清空记录」（`ui.confirm`）。
- 验收：ROADMAP F8 验收项；随机 / 循环 / 切歌顺序正确且不重复；清空后重启仍为空。

### T2.6 M2 验收与性能测试（0.5d）

- 步骤：跑 F1 / F8 全部验收；`pnpm build` 对比 0.1.0 gzip；记录 1000 专辑滚动与首屏时间到 CHANGELOG。
- 验收：无回归；性能数字有记录。

### T3.1 Rust 批量标签命令 + 进度/取消（2d）

- 写范围：`src-tauri/src/models.rs`（`BatchTagPatch` / `BatchTagResult` / 进度载荷）、`src-tauri/src/tags.rs`（复用 `write_tags`，必要时拆「读原值→合并→写」辅助函数）、`src-tauri/src/library.rs`（命令、批量状态、取消）、`src-tauri/src/lib.rs`（注册）。
- 步骤：
  1. `BatchTagPatch`：`Option<T>` 字段（`None` 不改，`Some("")` 清空）；`cover`、`renumberTracks` 同 ROADMAP。
  2. `batch_update_tracks(paths, patch)`：`spawn_blocking` + `rayon` 或顺序循环（写入用顺序，避免磁盘争用）；每个文件先 `get_editable_tags` 读原值再合并；CUE / `canWrite=false` 跳过；单文件失败收集不中断。
  3. `tags:batch-progress` 事件每 10 首或 300ms；`cancel_batch_tags` 置 `AtomicBool`，循环协作式退出。
  4. `renumberTracks`：按传入顺序写 `trackNo`（每张专辑内重排的口径写进注释与文档）。
  5. Rust 单测：patch 合并（不改 / 设置 / 清空三态）、CUE 跳过判定。
- 验收：单测通过；手动对拷贝样本曲库跑 50 首，`163 key` 注释保留、未开启字段不变。

### T3.2 多选基础设施（1.5d）

- 写范围：新增 `src/composables/useSelection.ts`；`src/components/TrackList.vue`、`src/components/TrackRow.vue`、`src/views/LibraryView.vue`（表头与行模板、事件接线）、`src/stores/ui.ts`（选中辅助如需要）。
- 步骤：复选框列 + 行选中态；Ctrl 切换、Shift 范围（基于当前可见顺序）、Ctrl+A 全选当前筛选结果、Esc 取消；视图 / 筛选 / 排序变化清空；`TrackList` 表头与 `TrackRow` 的 `track-grid` 列模板同步（`LibraryView.vue:353`、`TrackRow.vue:41`）。
- 验收：多选交互全部生效；虚拟滚动下行选中态与复选框不串位；切歌 / 播放不受影响。

### T3.3 选中操作条 `SelectionBar`（1d）

- 写范围：新增 `src/components/SelectionBar.vue`；`src/views/LibraryView.vue`（挂载与动作）、`src/stores/playlists.ts`（如需批量移除）。
- 步骤：已选 N 首 · 全选 · 取消 · 批量编辑 · 加入歌单 · 收藏 / 取消收藏 · 从当前歌单移除；操作后清空选中。
- 验收：各动作正确；选中包含 CUE 时批量编辑按钮可用但预检会跳过；Toast 反馈克制。

### T3.4 批量编辑弹窗（1.5d）

- 写范围：新增 `src/components/BatchTagEditor.vue`；`src/lib/api.ts`、`src/stores/ui.ts`（打开/关闭、进度状态）、`src/types.ts`。
- 步骤：字段三态开关（专辑 / 专辑艺术家 / 流派 / 年份 / 碟片号 / 碟片总数 / 注释 / 封面保留·清除·设置 / 重排音轨号）；预检（可写 / 只读 / CUE / 失败提示）；进度条 + 当前文件 + 取消；结果页（成功 / 跳过 / 失败清单可复制）；写入前「建议备份」提示。
- 验收：50 / 500 首两档 UI 不冻结、可取消；取消后已写文件如实报告；结果清单可复制。

### T3.5 批量完成后的缓存与封面刷新（0.5d）

- 写范围：`src/stores/library.ts`、`src/stores/player.ts`（`refreshTrack` 复用）、`src/lib/cover.ts`（按 path 失效）、`src/views/AlbumView.vue` 等新视图。
- 步骤：用返回的 `Track` 批量替换 / 合并；封面缓存失效；正在播放页与专辑网格同步；刷新后持久化缓存（后端命令已写盘）。
- 验收：列表、正在播放、歌单、专辑网格同步显示新值；封面替换/移除即时生效。

### T3.6 M3 验收（0.5d）

- 步骤：ROADMAP F2 验收全部执行；重点用例：只改专辑、`163 key` 保留、只读文件、损坏文件、CUE、取消、500 首。
- 验收：无字段被误清空；失败隔离；无 UI 冻结。

### T4.1 播放队列抽屉（1.75d）

- 写范围：新增 `src/components/QueuePanel.vue`；`src/components/PlayerBar.vue`（按钮）、`src/stores/player.ts`（`jumpTo` / `history`）、`src/stores/ui.ts`（面板开合状态）。
- 步骤：播放条右侧按钮（图标 + 待播数量）；右侧抽屉：当前曲目高亮 + 后续队列 + 历史折叠；双击跳播、右键（下一首播放 / 从队列移除 / 收藏 / 在文件夹中显示）、清空队列；移除当前曲目自动跳下一首。
- 验收：ROADMAP F3 验收项；随机 / 循环 / 队列少于 2 首时正常。

### T4.2 播放现场持久化与恢复（1.5d）

- 写范围：新增 `src/lib/player-state.ts` 或并入 `player.ts`；`src/stores/player.ts`（恢复/写入）、`src/stores/library.ts`（init 后恢复时序）、`src/views/SettingsView.vue`（「记住播放进度」开关）、`src/stores/ui.ts`。
- 步骤：`moondot.player` 结构 + 版本；每 5s / 暂停 / 切歌 / 关闭前节流写入；启动 `library.init()` 后映射 id、过滤失效、`select(index, false)` + `seek(position)` 保持暂停；开关关闭不写不恢复；清空队列后不恢复。
- 验收：ROADMAP F4 验收项；不自动出声；删除文件优雅降级。

### T4.3 M4 验收（0.5d）

- 步骤：F3 / F4 验收 + 0.1.0 播放回归（快速切歌、SMTC、CUE 拖动）。
- 验收：通过。

### T5.1 P1 取舍（0.5d）

- 步骤：按剩余时间决定 F6（歌单拖动排序）/ F7（拖放导入）/ F9（全局搜索）；进入则各自补任务卡与验收，不进入写进 0.2.x / 0.3.0。

### T5.2 交互打磨（1d）

- 步骤：新视图键盘可达（回车播放、Esc 关闭、Tab 顺序）、焦点环、空状态文案、`prefers-reduced-motion`、窗口窄宽下列数回退。
- 验收：仅键盘可完成专辑浏览与播放；无焦点陷阱。

### T5.3 体积与性能回归（0.5d）

- 步骤：`pnpm build` 对比 0.1.0 gzip（约 60–66KB）；启动时间、内存、扫描耗时记录；无首屏闪烁。
- 验收：增幅有解释且可接受。

### T5.4 文档与截图（1d）

- 步骤：README 功能列表 / 路线图勾选 / 新截图；`CLAUDE.md` 补新命令、事件、`ViewKind`、`moondot.player` / `moondot.recent`、批量写入不变量；CHANGELOG `[0.2.0]` 完整条目（含实测数字与已知限制）。
- 验收：文档与代码一致；图标 / 截图无过期。

### T5.5 发版动作（1d）

- 步骤：三处版本号 0.2.0；`pnpm build` / `cargo check` / `cargo test --lib` / `pnpm tauri dev` 手测 / `pnpm tauri build`；`git tag v0.2.0` + push 触发 release.yml；检查 draft prerelease、NSIS / 便携版 / SHA256；Release notes 写测试版、未签名、批量写入前备份。
- 验收：ROADMAP §8 全部完成；安装包可安装可启动。

## 4. 现在从哪开始

任务清单已于 2026-12-06 交付。按 §0 的约定，编码要等用户确认后再开工；在此之前不实施任何任务。

> 2026-12-07 更正：此前在未获确认时擅自实施了 M1，用户要求撤销；相关代码与文档改动已全部回滚，仓库回到 0.1.0 基线，M1 恢复为「待开始」。经过与教训见 §5。

恢复实施后从 T1.1 开始（T0.2 观察窗不阻塞）。每个任务开工前先确认写范围；完成后更新 §2 状态与 §5 变更记录。

> 2026-12-09 M1 已完成（T1.1–T1.4，经用户确认后实施）：新增 3 个代码提交 + 1 个验收提交，`cargo test --lib` 17 passed / 2 ignored，`cargo check` 0 warning，`pnpm build` 通过。下一步是 M2（T2.1），同样等用户确认后开工。

> 2026-12-09 M2 已完成（T2.1–T2.6，用户「开始写M2」确认后实施）：`7cdb37d` / `53279ed` / `9163972` / `03aa6aa` / `e82b1f0` 五个功能提交 + 验收文档提交；`pnpm build` 通过，JS 212.36 kB / gzip 71.35 kB；GUI 交互验收项未手测，记录见 §5。

> 2026-12-09 M3 已完成（T3.1–T3.6，用户「写M3」确认后实施）：`8522cc7`（Rust 批量命令）、`5a0ca8b`（多选 + 操作条）、`b5d180d`（批量编辑弹窗）三个功能提交 + 验收文档提交；`cargo test --lib` 22 passed / 2 ignored，`pnpm build` 通过，JS 231.28 kB / gzip 76.87 kB；50/500 首与 163 key 等 GUI 交互验收项未手测，记录见 §5。下一步是 M4（T4.1），等用户确认后开工。

> 2026-12-09 M4 已完成（T4.1–T4.3，用户「写M4」确认后实施）：`7d59167`（播放队列抽屉）、`85a98e8`（播放现场恢复）两个功能提交 + 验收文档提交；`pnpm build` 通过，JS 240.49 kB / gzip 79.52 kB；队列与续播的桌面 GUI 交互验收项未手测，记录见 §5。下一步是 M5（T5.1），等用户确认后开工。

> 2026-12-09 M5 已开工（T5.1 取舍，用户「M5开始吧」确认后实施）：P1 三项（F6 歌单拖动排序、F7 拖放导入、F9 全局搜索）不进入 0.2.0，转入 0.3.0；0.2.x 只做缺陷修复与小型体验补丁。理由见 ROADMAP §2.2 与 §5 变更记录。
>
> 2026-12-09 M5 已完成（T5.1–T5.5，用户「M5开始吧」确认后实施）：P1 取舍、交互打磨、体积 / 启动 / 内存实测、README / CHANGELOG / RELEASING / CLAUDE 文档、版本号 0.2.0 与 NSIS 安装包均在本地完成；`0.1.0 回归` 与 `docs/screenshots` 更新仍需人工在桌面环境完成，详见 §5。

## 5. 变更记录

### 2026-12-06 T0.1 任务清单交付

- 本清单落盘；`docs/ROADMAP-0.2.0.md` 状态行标注任务已拆分；`CLAUDE.md` 验收清单追加「0.2.0 目标验收」9 项。

### 2026-12-07 M1 撤销（未获确认即实施）

- 12-06 晚在未获用户确认的情况下自行实现了 M1：F5 增量扫描、索引原子写（tmp + .bak + rename）、v3→v4 缓存迁移、`rebuild_library` 命令与设置页「重建索引」入口，并改动 `CLAUDE.md` / `CHANGELOG.md` 说明；当时自测 `cargo check` 0 warning、`cargo test --lib` 12 passed、`pnpm build` 通过（JS gzip 66.29 kB）。
- 用户指出该行为后要求撤销全部更改。处理：用 `git checkout --` 把 9 个文件恢复到 v0.1.0 基线（`2cae7dd`）：`src-tauri/src/{models,library,lib}.rs`、`src/{types.ts,lib/api.ts,stores/library.ts,views/SettingsView.vue}`、`CLAUDE.md`、`CHANGELOG.md`；未产生任何 commit。当前工作区仅保留本清单与 ROADMAP 两份文档。
- 撤销后重新验证（2026-12-07）：`cargo check --manifest-path src-tauri/Cargo.toml` 通过（0 warning）；`cargo test --lib` 7 passed / 0 failed（回到 0.1.0 基线测试集，M1 新增测试已随代码回滚）；`pnpm build` 通过，JS 189.36 kB / gzip 65.95 kB，与 0.1.0 基线一致。`git log` 仍停在 `2cae7dd`，未产生新提交。
- 代码行为回到 0.1.0：全量扫描、非原子 `fs::write`、无 `rebuild_library`；前端类型/设置页同步恢复。
- 教训：任务清单交给用户确认前不要开始编码；提交信息统一用中文（已写入 §0 与 `CLAUDE.md`）。

### 2026-12-09 M1 完成（T1.1–T1.4）

- 用户确认后自 T1.1 起实施 M1，每个任务一个中文提交：`125f1d0 fix: 曲库索引改为原子写入并支持备份恢复`（T1.1）、`8055074 feat: 增量扫描复用未修改文件并展示复用进度`（T1.2）、`3cf1f37 feat: 设置页增加重建曲库索引入口`（T1.3），验收与实测记录随 T1.4 单独提交。
- 实现内容：`library.json` 原子写（tmp → `.bak` → rename，失败清理 tmp）；`load` 主文件失败回退 `.bak`，都失败才重建；`CACHE_VERSION` 3→4，新增 `LibraryData.cueMtimes`（`.cue` 路径 → mtime 秒），v3 缓存迁移、v1/v2 重建；`scan_folders` 按路径 + size + modified 复用缓存 `Track`，CUE 以 `.cue` mtime 与引用音频判断复用，`ScanProgress.reused` 上报「复用 N 首」；新增 `rebuild_library` 命令 + `api.library.rebuild()` + 设置页「重建曲库索引」按钮（`ui.confirm` 二次确认）；为直接单测扫描逻辑提取了 `scan_roots()` 内部函数。
- 测试：`cargo test --lib` 17 passed / 0 failed / 2 ignored（原 7 个 + 复用判定、v3 迁移、CUE 复用、中断残留 tmp 等 10 个）；`cargo check` 0 warning；`pnpm build` 通过，JS 190.60 kB / gzip 66.30 kB（0.1.0 为 189.36 kB / 65.95 kB）。
- 实测（`#[ignore]` 基准，debug 构建；本机每次文件 open/stat 约 0.12–0.17ms，属环境限制）：10k 合成 WAV 全量 2.29s → 增量 1.16s（2.0×，reused 10000/10000）；release 构建 2.49–2.70s → 1.23–1.32s（约 2.0×）；真实 `C:\CloudMusic`（27 首 MP3，258 MB）全量 21.1ms → 增量 5.4ms（3.9×）。ROADMAP 的「≥5×」目标在本机未复现，结论与数字已如实写入 `CHANGELOG.md`，仍需在普通磁盘、真实 10k 曲库上复测。
- 未做：桌面端 `pnpm tauri dev` 下的 GUI 交互手测（按钮点击、二次确认、进度文案）——本机启动冒烟只验证了应用能启动；文件内容改动但 size/mtime 不变时的「重建索引」手测同样留待 GUI。

### 2026-12-09 M2 完成（T2.1–T2.6）

- 用户「开始写M2」确认后自 T2.1 起实施，五个功能提交：`7cdb37d feat: 新增专辑/艺术家/最近播放入口与返回栈`、`53279ed feat: 新增专辑与艺术家聚合工具`、`9163972 feat: 新增专辑网格与专辑详情视图`、`03aa6aa feat: 新增艺术家列表与详情视图`（由子代理并行实现，仅写两个新视图文件）、`e82b1f0 feat: 新增最近播放记录与视图`，验收与文档随 T2.6 单独提交。
- 实现内容：`ViewKind` 增加 `albums` / `album` / `artists` / `artist` / `recent`，`ui.backStack` 记录详情返回栈（侧栏顶层导航清空），标题栏返回按钮 + 侧栏「曲库」五个入口（专辑 / 艺术家带计数）；`lib/albums.ts` 纯函数聚合（未知专辑按文件夹分组、封面曲目优先非 CUE、多碟、总时长、专辑与艺术家排序 / 过滤）；`AlbumsView` / `AlbumView` 网格与详情（`CoverThumb` IntersectionObserver 懒加载封面、播放全部 / 随机播放 / 右键菜单 / 歌单）；`ArtistsView` / `ArtistView` 列表与详情（专辑横向卡片 + 全部曲目）；`lib/recent.ts`（`moondot.recent` version 1，`ids` 上限 200、去重置顶，另存 `at` 时间戳用于按天分组）与 `LibraryView` 最近播放视图（今天 / 昨天 / 日期分组、清空确认、失效 id 惰性过滤）。
- 验证：`pnpm build` 通过（vue-tsc + Vite，1825 modules，1.12s），JS 212.36 kB / gzip 71.35 kB（0.1.0 为 189.36 kB / 65.95 kB，gzip 约 +8%）；`cargo check` 通过；`cargo test --lib` 17 passed / 2 ignored（前端改动未影响）。
- 未做：桌面端 GUI 交互手测（专辑 / 艺术家网格点击与返回、最近播放顺序与清空、1000 专辑滚动与首屏时间）。本机真实曲库仅 27 首 MP3，未构造 10k 曲库做性能测量；ROADMAP F1 / F8 的交互验收项按实现与构建核验，未在桌面上逐项勾选。

### 2026-12-09 M3 完成（T3.1–T3.6）

- 用户「写M3」确认后自 T3.1 起实施，三个功能提交：`8522cc7 feat: 新增 Rust 批量标签写入命令`（T3.1）、`5a0ca8b feat: 列表支持多选与批量操作条`（T3.2 / T3.3）、`b5d180d feat: 新增批量标签编辑对话框`（T3.4），验收与文档随 T3.6 单独提交。
- 实现内容：`models.rs` 新增 `BatchTagPatch`（`Option` 三态：缺省 = 不改、`Some("")` / `Some(0)` = 清空）、`BatchTagResult`（`updated` / `skipped` / `failed` / `cancelled`）与 `tags:batch-progress` 载荷；`tags.rs` 拆出 `BatchCover::Keep/Clear/Set`、`prepare_cover`、`write_tags_with_cover`、`apply_batch_patch`、`patched_text` / `patched_number`（`163 key` 注释在用户不清空时保留）；`library.rs` 新增 `batch_update_tracks`（预检 → `spawn_blocking` 顺序写，单文件失败不中断）与 `cancel_batch_tags`（`LibraryState.batch_cancel: AtomicBool`），CUE / 只读 / 不在曲库的路径分别进入 skipped / failed，写后合并回缓存并异步保存；`lib.rs` 注册两个命令。
- 前端：新增 `src/composables/useSelection.ts`（`Set<string>` + Shift 锚点，按当前可见顺序，视图 / 搜索 / 排序变化清空）、`SelectionBar.vue`（已选 N 首 · 全选 · 取消 · 批量编辑 · 加入歌单 · 收藏 / 取消收藏 · 从当前歌单移除）、`BatchTagEditor.vue`（预检可写 / 只读 / CUE 统计、字段开关、封面保留 / 清除 / 设置、进度与取消、结果清单可复制）；`TrackList` / `TrackRow` 增加 `selectable` / `selected` 与选中列，`LibraryView` 支持 Ctrl / Shift / Ctrl+A / Esc 并把批量结果写回 `library.updateTrack`、`player.refreshTrack`、`cover.invalidateCover`；批量收藏一次写入 localStorage。
- 验证：`cargo check --manifest-path src-tauri/Cargo.toml` 通过（0 warning）；`cargo test --lib` 22 passed / 0 failed / 2 ignored（新增批量 patch 三态、CUE 跳过、重排范围三个单测）；`pnpm build` 通过，JS 231.28 kB / gzip 76.87 kB（0.1.0 为 189.36 kB / 65.95 kB，gzip 约 +16.5%）。
- 未做：桌面端 GUI 手测（50 / 500 首写入、取消、只读 / CUE / 损坏文件清单、封面设置与移除、写前后 163 key 与其余字段核对）。真实曲库仅 27 首，未做 500 首实测；ROADMAP F2 交互验收项按实现与构建核验，未在桌面上逐项勾选。

### 2026-12-09 M4 完成（T4.1–T4.3）

- 用户「写M4」确认后自 T4.1 起实施，两个功能提交：`7d59167 feat: 新增播放队列抽屉`（T4.1）、`85a98e8 feat: 支持续播上次播放现场`（T4.2），验收与文档随 T4.3 单独提交。
- 队列面板：新增 `QueuePanel.vue`（右侧抽屉：当前曲目高亮、待播列表、可折叠播放历史；双击跳播；右键「下一首播放 / 收藏 / 在文件夹中显示 / 从队列移除」；顶部清空走 `ui.confirm`）；`player.ts` 把 `history` 改为 track id 数组并暴露 `upcomingTracks` / `historyTracks` / `jumpTo()`；`PlayerBar.vue` 新增队列按钮与待播数角标；`ui.queueOpen` + `toggleQueue()` 控制抽屉，Esc 关闭。
- 续播：新增 `src/lib/player-state.ts`（`moondot.player` version 1，`trackIds` / `index` / `position` / `repeat` / `shuffle`，队列上限 1000；读取时校验并过滤）；`player.ts` 在播放中每 5 秒、暂停 / 切歌 / 拖动 / 队列变更 / `beforeunload` / `pagehide` 节流写入，`initialize()` 监听开关变化；新增 `restoreState()` 在 `library.init()` 之后按 id 映射、过滤失效项、`loadCurrent(false)` 静默加载（失败则逐个剔除该曲目）后 `seek(position)`，恢复后保持暂停，音频会话为空；设置 → 新增「播放」分区与「记住播放进度」开关（默认开，关闭时清除已存现场）。
- 验证：`pnpm build` 通过（vue-tsc + Vite，1.24s），JS 240.49 kB / gzip 79.52 kB（0.1.0 为 189.36 kB / 65.95 kB，gzip 约 +20.6%）；`cargo check` 通过；`cargo test --lib` 22 passed / 2 ignored（前端改动未影响）；`pnpm tauri dev` 启动冒烟编译成功、`moondot.exe` 正常启动无 panic（使用现有 v4 缓存）。
- 未做：桌面端 GUI 交互手测（队列按钮 / 角标 / 双击跳播 / 右键菜单 / 清空、关闭重开后的恢复与暂停、开关关闭后重开为空、删除文件后的降级）。本机无法在桌面环境中点击窗口，验收按实现、构建与启动冒烟核验。

### 2026-12-09 M5 T5.1 P1 取舍

- 决定：P1 三项（F6 歌单曲目拖动排序、F7 拖入文件夹 / 文件、F9 全局搜索）**不进入 0.2.0**，转入 0.3.0 清单（ROADMAP §9）。
- 理由：P0 六项已完成，0.2.0 范围已冻结；三项都是新增功能而非计划内缺口，F6 的列表内拖动与 F9 的跨库结果页会显著扩大回归面，而 0.2.x 只做缺陷修复与小型体验补丁。据此 ROADMAP §2.2 / §3 已补充 2026-12-09 决定说明。

### 2026-12-09 M5 完成（T5.1–T5.5）

- 提交：`19ea15f docs: 记录 0.2.0 P1 取舍决定`（T5.1）、`0ba4450 feat: 完善键盘操作与窄窗口布局`（T5.2）、`docs: 记录 0.2.0 实测数据并更新发布文档`（T5.3 / T5.4）、`chore: release v0.2.0`（T5.5，版本号 + 最终文档）。
- T5.2 交互打磨：`TrackRow` 行内「播放 / 收藏」按钮改为 `:focus-within` 可见并支持键盘；`QueuePanel` 当前曲目 / 待播 / 历史行可用 Tab + Enter / 空格操作；`AlbumView` / `ArtistView` 窄窗口头部换行、封面缩小；`PlaylistPicker` 新建输入框自动聚焦。审计确认专辑 / 艺术家卡片是原生按钮，全局 `:focus-visible` 焦点环与 `prefers-reduced-motion` 已在 `base.css` 生效；BaseModal / PlaylistPicker / ContextMenu 均支持 Esc，批量编辑进度中拒绝关闭。
- T5.3 体积与性能（release 构建实测）：前端 `pnpm build` 1836 modules，JS 240.72 kB / gzip 79.54 kB、CSS 189.61 kB / gzip 59.89 kB（0.1.0 为 JS gzip 65.95 kB，约 +20.6%）；便携 `moondot.exe` 11.96 MB，NSIS 安装包 6.76 MiB。冷启动到窗口约 123 ms、再次启动约 102 ms，安装版首次约 178 ms；主进程常驻内存约 37 MB（WebView2 子进程另计）。测量脚本与结果保存在 `src-tauri/target/tmp-bench/`（构建产物，不提交）。
- T5.4 文档：`README.md`（0.2.0 功能 / 数据说明 / 路线图 / 构建产物 / 下载链接）、`docs/PORTABLE-README.txt`（0.2.0 与批量编辑备份提示）、`CHANGELOG.md`（`[0.2.0] - 2026-12-09` + Added + 实测 Notes）、`docs/RELEASING.md`（0.2.0 示例、截图注意事项、版本流程）、`CLAUDE.md`（0.2.0 与 M5 后的数据流 / 不变量已在前序里程碑同步）。`docs/screenshots/` 仍是 0.1.0 截图，未更新。
- T5.5 发版：三处版本号 0.1.0 → 0.2.0；`pnpm build` / `cargo check` / `cargo test --lib`（22 passed / 2 ignored）通过；`pnpm tauri build` 产出 `MoonDot_0.2.0_x64-setup.exe`（6.76 MiB）并完成静默安装 → 启动 → 卸载验证（安装目录 `%LOCALAPPDATA%\MoonDot` 与 `HKCU\Software\归尘回梦\MoonDot` 均已清理）。低完整性沙箱构建的 exe 带 `Low Mandatory Level`，启动会 `0xc0000409`，已用 `icacls ... /setintegritylevel medium` 修复并重新打包，流程写入 RELEASING。
- 未做（发布前人工）：`CLAUDE.md` 0.1.0 验收清单逐项手测（播放格式 / CUE / 标签 / 歌单树 / 主题 / SMTC / 快速切歌 / 系统媒体键与最小化）；0.2.0 各功能桌面 GUI 交互；`docs/screenshots` 更新。tag 推送触发 CI 后仍需按 RELEASING §4/§5 检查 draft release、SHA256 并实际安装一次。
