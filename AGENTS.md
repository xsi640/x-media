# AGENTS.md

## 项目
X Media：Windows 桌面本地媒体快速查看器（Rust 2024 + GPUI 0.3.0 / gpui_platform）。
文件夹优先、只读、零上传：不建库、不索引、不导入、不修改源文件。
支持图片、视频、iPhone 实况照片、音乐；V1 仅 Aurora Glass 主题、中英双语、无歌词。

## 目录
- `crates/x-media-core`：纯数据与规则（MediaItem、Filter、SortKey、搜索/排序）
- `crates/x-media-engine`：文件夹读取、实况配对、缩略图/元数据、EXIF、旋转、音频播放（symphonia + cpal）、视频（FFmpeg raw BGRA + lofty）
- `crates/x-media-i18n`：中英文案
- `crates/x-media-app`：GPUI 界面、状态持久化（`storage.rs` → `%LOCALAPPDATA%\X Media\settings.json`）
- `docs/PRD.md`、`docs/DESIGN.md`、`docs/TASKS.md`：需求 / 设计 / 任务跟踪
- `design/`：高保真 10 张 + 低保真线框 13 张及生成脚本
- `vendor/ffmpeg/bin/`：本地 FFmpeg sidecar（exe 被 `.gitignore` 忽略）

## 常用命令
```powershell
cargo build -p x-media-app --offline
cargo test --workspace --offline
cargo run -p x-media-app -- <文件夹路径>
powershell -ExecutionPolicy Bypass -File scripts/fetch-ffmpeg.ps1
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

## 约束与约定
- 不改源文件：无删除/重命名/移动/收藏/歌单；右键菜单只读。
- 所有媒体默认混排在同一个 justified 网格；类型筛选只过滤同一网格，不做曲目表或专用列表页。
- 浏览界面不做音乐播放、无底部 Dock；音乐在独立 Now Playing 中播放，关闭即停止。
- 图片 / 实况 / 视频 / 音频单文件均支持最大化；F11 切换，Esc 先退最大化再关闭。
- FFmpeg 仅通过 sidecar 子进程调用：显式参数、无 shell 拼接、超时/取消、不联网。
- 修饰 GPUI 代码前先查本地 `gpui` 源码确认 API（不要猜签名）；Windows 路径使用 `Path`/`PathBuf`。
- 界面文案尽量走 `x-media-i18n`；新增功能同步更新 `docs/TASKS.md` 和 README 状态。
- 修改后至少跑 `cargo build -p x-media-app --offline` 和 `cargo test --workspace --offline`。
- 设计稿变更：`cd design/tools && node build.cjs && node render.mjs`；线框：`cd design/wireframes && node build.cjs && node tools/render.mjs`（需 Chrome / Playwright）。
