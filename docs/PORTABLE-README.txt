MoonDot（月句）0.2.0 便携版
============================

解压后双击 MoonDot.exe 即可运行，不需要安装，也不会写入安装目录。
数据（曲库索引、收藏、歌单、设置）保存在系统应用数据目录，与安装版共用：

  %APPDATA%\com.moondot.player\

系统要求
--------
- Windows 10 / 11 x64
- WebView2 Runtime（Windows 11 自带；Windows 10 通常已随 Edge 安装）

首次使用
--------
1. 打开「设置 → 音乐文件夹」，添加存放音乐的目录。
2. 等待扫描完成，回到「全部音乐」即可播放。
3. 同目录的 .cue 会自动展开为分轨；同名 .lrc 会作为歌词显示。

FFmpeg（可选）
--------------
MP3、FLAC、WAV、OGG、Opus、M4A/AAC、ALAC、AIFF 等由内置解码器播放。
WMA、APE、WavPack、DSD 等格式需要本机安装 FFmpeg，并按以下顺序查找：
  1. 环境变量 MOONDOT_FFMPEG 指向 ffmpeg.exe
  2. 与 MoonDot.exe 同目录的 ffmpeg.exe（或 ffmpeg\ffmpeg.exe）
  3. 系统 PATH 中的 ffmpeg.exe

注意事项
--------
- 这是公开测试版，标签编辑会直接写回音乐文件，操作前请先备份。
- 批量标签编辑会一次写入多个文件且无法撤销，正式整理前请先备份音乐文件。
- 程序未签名，SmartScreen 可能提示「未知发布者」，可选择「更多信息 → 仍要运行」。
- 应用完全离线，不包含自动更新、账号或统计。
- 问题反馈：https://github.com/defixers/MoonDot/issues

许可证
------
MoonDot 采用 MIT License，完整文本见 LICENSE。
界面字体 Noto Sans SC 采用 SIL OFL 1.1，许可证见 licenses\NotoSansSC-OFL.txt。

Copyright © 2026 归尘回梦（MoonDot / 月句）
