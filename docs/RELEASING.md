# 发布流程

面向维护者。MoonDot 目前只发布 Windows x64 构建，当前版本为 `0.2.0`（测试版）。

## 1. 准备版本

版本号以 `0.2.0` 为例，需要同步修改：

- `package.json` 的 `version`
- `src-tauri/Cargo.toml` 的 `version`
- `src-tauri/tauri.conf.json` 的 `version`

然后更新 `CHANGELOG.md`，补上该版本的日期、变更与已知问题。GitHub Release 的发布说明直接取自该版本
的 CHANGELOG 段落，再补一句「测试版 / 未签名 / 安装前备份」提醒。

发布前确认 `docs/screenshots/` 是最新界面：0.2.0 新增了专辑、艺术家、最近播放、队列抽屉与批量编辑弹窗，
当前目录里仍是 0.1.0 的截图，需要人工重新截取。`README.md` 顶部的下载链接指向当前版本的 Release，
截图没更新时不要删掉旧图，直接替换同名文件即可。

> `src-tauri/Cargo.lock` 里 `moondot` 的版本会在下一次 `cargo check` / 构建时自动更新，提交前确认它同步了。

## 2. 本地验证

```bash
pnpm install --frozen-lockfile
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --lib --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

手动检查清单见 `CLAUDE.md` 的「验收清单」。测试重点：

- 安装到默认目录 `%LOCALAPPDATA%\MoonDot`，不残留测试安装路径。
- 启动、扫描、播放、CUE、标签编辑、歌单树、媒体键、主题色与密度。
- 安装包与便携版都能启动。

## 3. 构建产物

推荐在干净环境构建，避免把开发机的测试数据带进包内。

```bash
# 前端 + Rust release
pnpm tauri build

# 如果只需要可执行文件
pnpm tauri build --no-bundle
```

产物：

- `src-tauri/target/release/bundle/nsis/MoonDot_<version>_x64-setup.exe`
- `src-tauri/target/release/moondot.exe`（重命名为 `MoonDot.exe` 后作为便携版）

便携版压缩包由 CI 自动生成（`release.yml` 的 portable zip 步骤），本地手动打包时保持同样结构：

```text
MoonDot_<version>_x64_portable/
├─ MoonDot.exe
├─ LICENSE
├─ README.txt          # 来自 docs/PORTABLE-README.txt
└─ licenses/
   └─ NotoSansSC-OFL.txt
```

> 打包前确认 `MoonDot.exe` 不是低完整性文件：`icacls MoonDot.exe` 末尾应为
> `Medium Mandatory Level`，否则先执行 `icacls MoonDot.exe /setintegritylevel medium`。

### Windows 构建注意事项

- 从低完整性环境复制的 exe 可能带 `Low Mandatory Level`，启动会崩溃（`0xc0000409`）；执行
  `icacls MoonDot.exe /setintegritylevel medium` 修复，再打包。测试安装后清理
  `HKCU\Software\归尘回梦\MoonDot`，否则安装包会记住测试目录。
- 首次构建 NSIS 需要下载 `nsis_tauri_utils`；网络受限时设置 `NSIS_PATH` 指向本机 NSIS 目录。
- 安装包目前未签名，发布说明中要提示 SmartScreen。

## 4. 打 tag 并发布

```bash
git add -A
git commit -m "chore: release v0.2.0"
git tag v0.2.0
git push origin main
git push origin v0.2.0
```

推送 `v*` tag 会触发 `.github/workflows/release.yml`：

1. 在 `windows-latest` 上构建 NSIS 安装包。
2. 创建 **draft + prerelease** 的 GitHub Release。
3. 上传安装包和便携版 zip。

也可以在 Actions 页面手动 `workflow_dispatch`，填入已存在的 tag；工作流会 checkout 该 tag 再构建，避免把 main 的代码发成旧版本。

在 GitHub Release 页面检查：

- [ ] 版本号与 tag 一致
- [ ] 安装包、便携版都在
- [ ] 发布说明包含「测试版 / 未签名 / 备份标签」提醒
- [ ] 标记为 pre-release
- [ ] 下载并实际安装一次

确认后再点 **Publish release**。

## 5. 发布后

- 从 Release 下载安装包与便携版，分别启动验证。
- 在 README 顶部确认 release 徽章与下载链接可用。
- 记录本次构建的 SHA256，必要时附在 Release 说明里：

```powershell
Get-FileHash release\MoonDot_0.2.0_x64-setup.exe -Algorithm SHA256
Get-FileHash release\MoonDot_0.2.0_x64_portable.zip -Algorithm SHA256
```

## 回滚

测试版出现问题时可：

1. 把 Release 标记为 pre-release 或在说明顶部加警告。
2. 修复后在 `CHANGELOG.md` 记录，发布新的 patch 版本。
3. 不要删除旧 tag；新版本重新构建即可。
