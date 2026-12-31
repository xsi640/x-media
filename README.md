# X Media

桌面端**文件夹优先**的本地媒体快速查看器：在一个窗口里，以最快、最好看的方式查看当前文件夹里的**照片、视频、iPhone 实况照片和音乐**。

不建库、不导入、不上传、不改动原文件。技术栈：Rust + GPUI。

## 文档

- [产品需求文档（PRD）](./docs/PRD.md)
- [设计规范 v0.4 · Aurora Glass](./docs/DESIGN.md)
- [任务跟踪（TASKS.md）](./docs/TASKS.md)

## 设计图（Aurora Glass，与 X-MUSIC 同一视觉家族）

- 可浏览研究页：[`design/index.html`](./design/index.html)
- 高清预览（Aurora Glass，1920 × 1200；已按混排网格 / 无 Dock / 独立 Now Playing 更新）：
  - [01 文件夹浏览](./design/previews/01-library.png)
  - [02 照片查看器](./design/previews/02-photo-viewer.png)
  - [03 实况照片](./design/previews/03-live-photo.png)
  - [04 视频播放](./design/previews/04-video-viewer.png)
  - [05 音乐筛选 · 同一网格](./design/previews/05-music-grid.png)
  - [06 正在播放（无 Dock）](./design/previews/06-now-playing.png)
  - [07 空状态](./design/previews/07-empty-state.png)
  - [08 命令面板](./design/previews/08-command-palette.png)
  - [09 沉浸浏览](./design/previews/09-immersive-browse.png)
  - [10 单文件最大化（照片 / 视频 / 音频）](./design/previews/10-single-file-max.png)
- 生成与导出：
  - `cd design/tools && node build.cjs` 生成 `design/index.html`
  - `node render.mjs` 导出全部 PNG（需要 Playwright / Chrome）

## 低保真线框图（布局 / 组件 / 交互）

- 可浏览线框页：[`design/wireframes/index.html`](./design/wireframes/index.html)
- 13 张画板（1280×800 屏幕 + 编号图例，覆盖页面布局、组件与基础交互）：
  - [W01 空状态 / Onboarding](./design/wireframes/previews/w01-empty.png)
  - [W02 文件夹浏览主界面](./design/wireframes/previews/w02-folder-browse.png)
  - [W03 浏览状态与交互覆盖（拖入 / 搜索 / 右键 / 空与错误）](./design/wireframes/previews/w03-browse-states.png)
  - [W04 照片查看器](./design/wireframes/previews/w04-photo-viewer.png)
  - [W05 实况照片状态](./design/wireframes/previews/w05-live-states.png)
  - [W06 视频播放状态](./design/wireframes/previews/w06-video-states.png)
  - [W07 混排网格与筛选规则](./design/wireframes/previews/w07-mixed-filters.png)
  - [W08 正在播放（Now Playing，独立播放，无 Dock）](./design/wireframes/previews/w08-now-playing.png)
  - [W09 命令面板与快捷键面板](./design/wireframes/previews/w09-overlays.png)
  - [W10 设置面板与反馈 / 异常态](./design/wireframes/previews/w10-settings-feedback.png)
  - [W11 响应式与布局规则](./design/wireframes/previews/w11-responsive.png)
  - [W12 窗口最大化与沉浸浏览](./design/wireframes/previews/w12-immersive-browse.png)
  - [W13 单文件最大化查看](./design/wireframes/previews/w13-single-file-max.png)
- 生成与导出：
  - `cd design/wireframes && node build.cjs` 生成 `design/wireframes/index.html`
  - `node tools/render.mjs` 导出全部线框 PNG（需要 Playwright / Chrome）

## 素材说明

- 示例照片来自 [Lorem Picsum](https://picsum.photos)（Unsplash）。
- 专辑封面与字体子集沿用 X-MUSIC 设计研究的开源字体（Sora / Manrope / Noto Sans SC / Share Tech Mono / Instrument Serif 等）。

## 状态

设计完成，进入实现阶段。已完成：Cargo workspace / 字体 / 外壳窗口、文件夹读取与实况配对、justified 网格与懒加载缩略图、图片查看器（胶片带、信息面板、幻灯片、Home/End、缩放平移）、窗口最大化与 F11 沉浸浏览、单文件最大化（Esc 分层退出）、搜索（Ctrl F）、六态排序、前进后退历史、拖放定位、会话与窗口状态持久化、右键菜单（系统打开 / 资源管理器定位 / 复制路径 / 查看信息）、音频标签与封面读取（lofty）、内置音频解码与 cpal 播放、Now Playing（队列 / 暂停 / 切歌 / 最大化 / Space / Esc）、命令面板（Ctrl K）、设置面板（中英切换 / 缓存清理）、键盘网格导航与数字 1–5 快速筛选。视频通过 ffprobe sidecar 读取尺寸/时长并生成缩略图；未检测到 FFmpeg 时视频查看器显示封面并回退到系统播放器。还支持：快捷键面板（?）、幻灯片间隔设置（3/5/8s 并持久化）、搜索匹配音频标题/艺术家/专辑、空状态最近文件夹列表、信息面板资源管理器定位/复制路径按钮、底部 Toast 反馈（复制路径 / 定位文件等）。另已支持：JPEG EXIF 基础解析（相机/镜头/拍摄时间/曝光/ISO/焦距）、图片临时旋转（R / Shift+R，不写回文件）、快捷键 Ctrl+Shift+O 打开文件、FFmpeg 音频转码回退（WMA/APE 等）、实况照片配对片段记录（信息面板显示，Space / 点击在系统播放器打开）；symphonia 启用全部解码格式（MP3/AAC/ALAC/AIFF 等）。


视频播放：已接入 FFmpeg sidecar 帧解码管线（raw BGRA 帧 → GPUI 纹理，24 fps，-re 实时输出），支持播放 / 暂停 / 恢复 / 进度显示，并尝试用同一 AudioHost 播放视频音轨；未检测到 FFmpeg 时自动回退到封面 + 系统播放器。已用真实 MP4 样片验证 ffprobe 探测、缩略图抽帧与逐帧读取。

其他补充：图片解码在 image crate 之后回退到 Windows WIC（支持已安装 HEIF 扩展时的 HEIC/HEIF，查看器自动转缓存 JPEG）；实况照片支持在查看器内叠加播放配对 MOV；网格悬停显示文件名/分辨率/大小信息；设置新增「恢复上次会话」开关；新增 `scripts/package.ps1` 生成 dist/x-media-windows-x64.zip（含 exe 与 ffmpeg/ffprobe）。

## FFmpeg sidecar

本地开发用 FFmpeg 9.1 essentials 构建已放在 `vendor/ffmpeg/bin/`（`ffmpeg.exe` 约 106 MB、`ffprobe.exe` 约 106 MB），应用会从可执行文件的祖先目录与当前目录自动查找 `vendor/ffmpeg/bin/`，也可用 `X_MEDIA_FFMPEG` / `X_MEDIA_FFPROBE` 指定。由于单个二进制超过 GitHub 100 MB 限制，`.gitignore` 忽略 `vendor/ffmpeg/bin/*.exe`；可用 `powershell -ExecutionPolicy Bypass -File scripts/fetch-ffmpeg.ps1` 重新下载，许可与说明保留在 `vendor/ffmpeg/`。


最近补充：Now Playing 支持 20 分段点击 seek、音量 -/+ 与静音、四种播放模式（顺序 / 列表循环 / 单曲循环 / 随机）及播完自动推进；视频查看器支持分段点击 seek、音量控制、J/L 快退快进、M 静音与播完从头重播；设置中「恢复上次会话」可切换。


补充：实况照片网格悬停 400ms 后静音循环预览（可在设置关闭），设置新增「自动播放下一个视频」；视频查看器支持单击播放/暂停、双击最大化、控制条 2.5 秒自动隐藏与中央重播按钮；点击/悬停活动会重新显示控制条。


补充：视频支持倍速 0.5×/1.0×/1.5×/2.0×（`[` `]` 或控制条按钮）、单击画面播放/暂停、双击最大化、控制条 2.5 秒自动隐藏、中央重播与自动连播设置；实况照片网格悬停 400ms 静音循环预览并可在设置关闭；系统媒体键通过 Windows 全局热键接入播放/暂停、上一首/下一首、停止（SMTC 元数据同步仍待做）。


补充：已实现单实例互斥（重复启动尝试前置已有窗口）；视频信息面板显示编码/帧率/码率/音频编码；`,`/`.` 暂停逐帧（FFmpeg 取单帧）；媒体键全局热键线程已接回应用事件循环。


补充：单实例互斥、视频信息面板（编码/帧率/码率/音轨编码）、`,`/`.` 逐帧（FFmpeg 单帧抓取）、视频倍速 `[`/`]`、自动连播与自动隐藏控制条、实况网格悬停预览、系统媒体键全局热键均已接入；已实测 `scripts/package.ps1` 生成 `dist/x-media-windows-x64.zip`（约 86 MB）且包内程序可启动。
