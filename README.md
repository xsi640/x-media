# X Media

桌面端**文件夹优先**的本地媒体快速查看器：在一个窗口里，以最快、最好看的方式查看当前文件夹里的**照片、视频、iPhone 实况照片和音乐**。

不建库、不导入、不上传、不改动原文件。技术栈：Rust + GPUI。

## 文档

- [产品需求文档（PRD）](./docs/PRD.md)
- [设计规范 v0.3 · Aurora Glass](./docs/DESIGN.md)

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

设计评审中。M0 脚手架（Cargo workspace、字体、窗口空壳）已建立；下一步：M1 文件夹浏览与查看器核心功能，FFmpeg sidecar 待集成。
