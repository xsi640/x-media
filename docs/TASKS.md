# X Media 任务跟踪

> 更新日期：2026-12-31
> 状态图例：`[x]` 已完成 · `[~]` 部分完成 / 有已知缺口 · `[ ]` 未开始
> 验收基准：`docs/PRD.md` v0.2、`docs/DESIGN.md` v0.4、`design/wireframes/`、`design/previews/`


## 交接摘要（2026-12-31）

### 当前任务目标
完成 X Media V1 的剩余功能并达到可交付状态：文件夹浏览、图片/实况/视频/音乐查看与播放、搜索排序、沉浸与最大化、设置/命令面板、持久化、打包分发。
当前代码已可构建运行，但存在一个**高优先级界面缩放/布局缺陷**（见「已知问题」），需要先在真实高 DPI 环境下修复后再做最终验收。

### 仓库与提交状态
- 当前分支：`main`，最近提交：`9a58add feat: complete playback controls, live preview, media keys, WIC decode, and task tracking`
- **存在未提交工作树改动**（在 `9a58add` 之后继续开发，尚未 commit）：
  - `.gitignore`：忽略 `/dist/` 发布目录
  - `crates/x-media-app/src/main.rs`：接入 `media_keys` 模块；Windows 单实例互斥（`CreateMutexW` + 前置已有窗口）
  - `crates/x-media-app/src/app.rs`：媒体键事件循环接入、视频信息面板（编码/帧率/码率/音轨）、`,`/`.` 逐帧，以及上一轮未提交的若干 UI/控制逻辑（以 `git diff` 为准）
  - `crates/x-media-app/Cargo.toml`：Windows `windows` crate 增加 `Win32_System_Threading` / `Win32_Security`
  - `crates/x-media-engine/src/lib.rs`：`probe_video_details`、`grab_video_frame`
  - `docs/TASKS.md`、`README.md`：任务与状态更新
- 本地 `vendor/ffmpeg/bin/{ffmpeg,ffprobe}.exe` 已存在但被 `.gitignore` 忽略（单个约 106 MB，超过 GitHub 100 MB 限制）；`scripts/fetch-ffmpeg.ps1` 可重新下载。
- `dist/` 已生成本地发布包并忽略：`dist/x-media-windows-x64.zip`（约 86 MB，包内 exe 冒烟启动通过）。

### 已完成的工作（代码现状）
- 工程：Rust 2024 workspace（core/i18n/engine/app）、GPUI 0.3 自绘标题栏、字体/极光背景内嵌
- 浏览：文件夹读取/拖放/打开文件、历史前进后退、最近打开、子文件夹卡片、筛选胶囊（1–5 快捷键）、搜索（文件名 + 音频标签）、六态排序、justified 网格、悬停信息、右键只读菜单、Toast、键盘网格导航
- 图片：查看器、缩放/平移、旋转 R/Shift+R、胶片带、信息面板 + JPEG EXIF + 资源管理器定位/复制路径、幻灯片（3/5/8s 可设）、单文件最大化、F11 沉浸浏览（HUD 自动隐藏）
- 实况：同文件夹同名配对、HEIC 优先、配对片段记录；查看器内叠加播放配对 MOV；网格悬停 400ms 静音预览（设置可关）
- 视频：FFmpeg sidecar 探测/抽帧；raw BGRA 24fps 帧流 → GPUI 纹理；播放/暂停/恢复、20 分段点击 seek、音量/静音、倍速 0.5–2×、J/L 快退快进、,/` . ` 逐帧、M 静音、Space、单击播放暂停、双击最大化、控制条自动隐藏、重播、自动连播设置、信息面板编码信息；无 FFmpeg 时回退系统播放器
- 音频/Now Playing：lofty 标签/封面、symphonia 全格式解码 + cpal 输出、FFmpeg 音频转码兜底、队列、点击分段 seek、音量/静音、四种播放模式与播完推进、Now Playing 最大化、空间/方向键/Esc/F11
- 系统：WIC 回退解码 HEIC/HEIF（依赖系统 HEIF 扩展）、Windows 全局媒体键热键、单实例、设置/会话持久化（`%LOCALAPPDATA%\X Media\settings.json`）、中英切换（部分文案未国际化）、清理缓存、快捷键面板 `?`、命令面板 Ctrl+K、打包脚本与 FFmpeg 下载脚本

### 尚未完成的工作
- **P0（阻塞交付）**：高 DPI/窄窗口布局与缩放修复（见「已知问题」）；真实 HEIC 文件验证；视频 GUI 端完整手动验收（声画同步、倍速音轨等）；实况悬停/内嵌播放手动验收
- 视频：画中画（PiP）；HEVC/不兼容编码代理转码缓存；完整错误态与重试 UI；`/` 界面里未确认的边界状态
- 音频/Now Playing：Windows SMTC（标题/封面/进度同步，目前只有全局媒体热键）；无法解码格式转码实测；进度条拖动 seek（目前为 20 分段点击）
- 界面：完整英文国际化（许多硬编码中文）；可折叠懒加载完整文件夹树；网格滚动位置恢复；最大化隐藏光标；100% 缩放精确对应；双击图片 100%/适应；Ctrl+滚轮缩放；平移边界限制；完整动画/减少动效/无障碍
- 系统/发布：大目录 500/5000 项性能实测；`scripts/package.ps1` 在干净机器/桌面实测；发布包体积与许可最终核对；`settings.json` 路径含 `\\?\` 前缀（可读但不够美观）
- 测试：GUI 人工验收清单（见 PRD §9）

### 修改过的主要文件及目的
- `crates/x-media-app/src/app.rs`：主 UI 与状态机；查看器、音频/视频播放、Now Playing、设置/命令/快捷键面板、持久化、媒体键、新控制逻辑
- `crates/x-media-app/src/main.rs`：窗口初始化、字体/背景、读取持久化 bounds/上次文件夹、单实例
- `crates/x-media-app/src/storage.rs`：`PersistedState` 原子读写
- `crates/x-media-app/src/media_keys.rs`：Windows 全局媒体键热键线程（RegisterHotKey）
- `crates/x-media-app/src/theme.rs` / `icons.rs`：Aurora 主题令牌/字体/图标
- `crates/x-media-engine/src/lib.rs`：目录读取/实况配对/缩略图/ffprobe/EXIF/WIC/旋转/音频元数据/视频详情/单帧抓取/转码
- `crates/x-media-engine/src/audio.rs`：symphonia 解码 + cpal 输出线程
- `crates/x-media-engine/src/video.rs`：FFmpeg rawvideo 帧流（`-readrate`、24fps、最大 960 宽）
- `crates/x-media-core/src/lib.rs`：MediaItem/Filter/SortKey/搜索排序/Duration/时间格式化
- `crates/x-media-app/Cargo.toml`、`crates/x-media-engine/Cargo.toml`：新增 serde/serde_json/windows/lofty/symphonia/cpal 依赖与 feature
- `scripts/fetch-ffmpeg.ps1`、`scripts/package.ps1`：sidecar 下载与打包
- `vendor/ffmpeg/`：LICENSE/README（exe 本地忽略）
- `docs/PRD.md`、`docs/DESIGN.md`、`design/`、`README.md`、`AGENTS.md`：需求/设计/文档

### 当前实现思路与重要技术决策
- 所有媒体默认混排同一 justified 网格，类型筛选只过滤不换布局；无清单页/曲目表/Dock；音乐在独立 Now Playing 中播放，关闭即停。
- FFmpeg 仅作为 sidecar 子进程（显式参数、无 shell、超时/终止；`vendor/ffmpeg/bin` 自动搜索，env 可覆盖）；视频帧经由后台线程读 raw BGRA，每 40ms 定时器更新 GPUI RenderImage；音频用 symphonia + cpal 专用音频线程。
- 窗口状态/设置持久化用 `serde_json` 原子写（临时文件 + rename）；窗口 bounds 500ms 防抖。
- 媒体键用 Windows `RegisterHotKey` 全局热键线程经 mpsc 送入 UI 定时器。
- 单实例用 Windows 命名互斥量（`Local\XMediaSingleInstance`）；重复启动尝试 `FindWindowW("X Media")` 前置已有窗口（未转发新文件路径）。
- 渲染全部用 GPUI 自绘（无 webview）；列表目前非虚拟化（一次性构建所有行）。

### 已知问题 / 错误 / 风险
1. **【P0／未修复】高 DPI（屏幕 2560×1440，150% 缩放）下界面错位**
   - 现象（`F:\屏幕录像` 实测截图）：标题栏/页面标题紧贴顶部、文字显得很小；侧栏保持 236px 宽而非紧凑模式；无缩略图的视频 tile 在内容区左侧挤成多列竖线伪影，网格没有正确铺满面板。
   - 初步判断：`window.viewport_size()` 返回的宽度（疑似 1455/物理或未按 scale 换算）与 GPUI 逻辑坐标/实际可绘制逻辑宽度（约 960–970）不一致，导致 `compact = width < 1180` 未触发、`panel_inner_w` / `render_main` 的可用宽度计算偏大、tile 宽度与窗口溢出。**继续开发前优先验证 `viewport_size()` / `window.bounds()` / `scale_factor()` 的关系并统一使用逻辑尺寸**；修复后重新检查标题栏高度/字体缩放（用户反馈文字太小）。
2. **未验证代码**：
   - 媒体键全局热键未在真实键盘上验证（只确认线程与编译）。
   - 视频 GUI 端播放/音画同步/倍速音画漂移未逐一人工验收（引擎测试通过）。
   - HEIC WIC 解码仅用 PNG 验证 WIC 管线，尚无真实 HEIC 文件（且依赖系统 HEIF 扩展）。
   - 实况网格悬停预览/查看器内嵌播放未在真实实况样本上验收。
   - 单实例第二次启动前置窗口行为未实测（窗口标题匹配依赖 `X Media`）。
   - 打包 zip 仅包内 exe 启动冒烟；未在另一台干净机器测试。
3. `settings.json` 的 `last_folder`/`recent` 保存为 `\\?\F:\...`（canonicalize 前缀），功能可用但显示/兼容性可清理。
4. 视频逐帧/seek 以 20 分段/单帧抓取实现，存在精确 seek 与性能边界；音频暂停继续在 1× 以外已停音轨。
5. 没有虚拟化，大目录（数千项）渲染/滚动性能有风险；`window` 双重尺度下 `viewer_available_size` 等尺寸计算也可能受上述 P0 影响。
6. 部分硬编码中文未走 i18n，切英文后仍显示中文；文件夹树只显示当前目录直接子文件夹。
7. `find_ffmpeg` 使用祖先目录+vendor 搜索；打包时脚本会复制 sidecar 到 exe 同目录。

### 下一步优先级
1. **P0**：修复高 DPI/缩放布局（标题栏、文字尺寸、紧凑断点 1180、面板/网格宽度、无缩略图 tile 占位渲染）；用 150% 缩放的 2560×1440 屏幕复测截图；恢复窗口 bounds 时统一逻辑/物理像素。
2. **P0**：真实资源验收：真实 HEIC、实况 MOV、MP4 视频与 WAV/MP3/FLAC 音频；修正暴露的问题；补无障碍/减少动效。
3. **P1**：视频 PiP、HEVC 代理转码缓存、错误态 UI、进度条拖动；SMTC 元数据同步；完整英文国际化；可折叠懒加载文件夹树；网格滚动恢复与光标隐藏。
4. **P1**：性能测试（500/5000 文件）、清理 `settings.json` 路径、修正 `viewer_available_size` 依赖窗口 DPI；补齐 UI 自动化/手动验收清单。
5. **P2**：在干净机器验证 `dist/x-media-windows-x64.zip`；如需 Inno Setup 安装包。

### 继续工作上下文
- 构建：`cargo build -p x-media-app --offline`；测试：`cargo test --workspace --offline`（最近结果 core 4、engine 5 通过；engine 视频测试会用 `vendor/ffmpeg/bin/ffmpeg.exe` 生成样片，无 FFmpeg 会自动跳过）
- 运行：`target\debug\x-media-app.exe <文件夹>`（sidecar 自动查找 `vendor/ffmpeg/bin`；注意若已有实例会因单实例互斥退出）
- 调试窗口：可用 PowerShell `Get-Process x-media-app` 查 PID；`PrintWindow` 可截图（注意当前 DPI 缩放问题需截图验证）。
- 不要提交 `vendor/ffmpeg/bin/*.exe` / `dist/`（已在 `.gitignore`）；`app-shot.png` 等临时文件勿留仓库。
- 设计基准：`design/previews/`（高保真 10 张）、`design/wireframes/`（线框 13 张）、`docs/PRD.md`、`docs/DESIGN.md`。


## 当前进度概览

- [x] 设计交付：高保真 10 张（`design/previews/`）、低保真 13 张（`design/wireframes/previews/`）、PRD / DESIGN / README
- [x] 工程骨架：Rust 2024 workspace（core / i18n / engine / app）、字体与极光背景内嵌
- [x] 核心可运行链路：文件夹浏览、图片查看、音频播放与 Now Playing、FFmpeg 视频播放、沉浸/最大化、搜索/排序/历史、设置/命令面板、持久化
- [~] V1 验收仍有缺口：**高 DPI 布局错位（P0）**、完整国际化、视频 PiP/代理转码、SMTC、文件夹树、滚动恢复、性能实测
- 自动化测试：`cargo test --workspace --offline`（core 4、engine 5，含真实 FFmpeg 样片测试）

---

## 0. 基础设施与工程

- [x] Cargo workspace：`x-media-core` / `x-media-i18n` / `x-media-engine` / `x-media-app`
- [x] `rust-toolchain.toml`（Rust 1.100.1，edition 2024）
- [x] 字体子集内嵌（Sora / Manrope / Share Tech Mono / Cormorant Italic）
- [x] 极光背景预渲染纹理（`crates/x-media-app/assets/backgrounds/aurora.jpg`）
- [x] 自绘标题栏、拖拽区、原生最小化/最大化/关闭
- [x] `.gitignore`、README、PRD、DESIGN、设计图与线框图入库
- [x] FFmpeg sidecar 下载到 `vendor/ffmpeg/bin/`（ffmpeg.exe / ffprobe.exe）
- [x] `scripts/fetch-ffmpeg.ps1` 可重新下载 sidecar
- [x] GitHub 100 MB 限制处理：exe 本地保留、`.gitignore` 忽略，许可与 README 入库
- [x] `scripts/package.ps1` 实测（release 构建 + zip 打包，包内 exe 启动冒烟通过）
- [x] 单实例（Windows 命名互斥量；重复启动时尝试前置已有窗口）
- [ ] 设置/缓存 LRU 上限和容量控制（当前只支持手动清理缓存）
- [ ] Windows 高对比模式 / 减少动效 / 完整无障碍走查

---

## 1. 文件夹与浏览

### 1.1 文件夹读取（core / engine）

- [x] V1 扩展名分类（图片 / 视频 / 音频，大小写不敏感）
- [x] 当前文件夹读取（不递归、忽略点文件/系统目录/node_modules）
- [x] 图片宽高读取与网格真实比例
- [x] 实况照片配对：同文件夹同名，唯一候选直接配对；多候选按 mtime 最近；HEIC 优先；同名 JPG 保留
- [x] 记录配对视频路径 `live_video`
- [x] 修改时间 `modified_ms` 写入媒体项
- [x] 文件大小字体统计、子文件夹数量
- [x] 缩略图缓存（图片、视频抽帧、封面）＋并发 4 工作线程
- [x] 视频宽高/时长 ffprobe 元数据
- [x] 音频标题/艺术家/专辑/时长/内嵌封面（lofty）
- [~] HEIC/HEIF 解码：已接 Windows WIC 回退；依赖系统 HEIF 扩展，需在真实 HEIC 文件上验收并补失败态提示
- [x] 图片解码后回退 WIC；查看器 HEIC 自动转缓存 JPEG

### 1.2 打开与导航（app）

- [x] 选择文件夹（系统选择器）
- [x] 选择文件（Ctrl+Shift+O）→ 打开所在文件夹并定位文件
- [x] 拖入文件夹 → 作为新根打开
- [x] 拖入文件 → 打开所在文件夹并高亮定位
- [x] 最近打开（最多 8 个，去重）与侧栏 / 空状态列表
- [x] 历史前进/后退（按钮 + Alt+←/→）
- [x] 返回上级（Alt+↑）
- [x] F5 重新读取当前文件夹（保留筛选/排序/搜索）
- [~] 侧栏文件夹树：当前只展示当前目录的直接子文件夹；缺少懒加载展开/收起完整树
- [ ] 拖入多个跨文件夹文件时以第一个为准 + Toast 提示其余未打开
- [ ] 拖放悬停视觉反馈（整窗角标 + 「松手即可打开」）

### 1.3 筛选、排序、搜索

- [x] 类型筛选胶囊：全部 / 照片 / 视频 / 实况 / 音乐，计数仅当前文件夹
- [x] 数字键 1–5 快速筛选
- [x] 六态排序循环：名称 A–Z/Z–A、修改时间 新→旧/旧→新、大小 大→小/小→大
- [x] 搜索只作用于当前文件夹，匹配文件名
- [x] 搜索匹配音频标题 / 艺术家 / 专辑
- [x] 搜索无结果空态与 Esc 清除
- [x] Ctrl+F 聚焦搜索
- [ ] 统一 IME 输入（中文候选、组合输入）
- [ ] 搜索框光标移动 / 选区 / 复制粘贴
- [ ] 匹配片段高亮
- [ ] 排序/筛选菜单或提示增强（当前排序单按钮循环）

### 1.4 网格与交互

- [x] justified 等行高网格（目标行高约 150px，间距 7px）
- [x] 子文件夹卡片仅「全部」下显示、不吸顶
- [x] 懒加载缩略图与占位图标
- [x] 悬停薄荷描边 + 底部渐变信息（文件名/分辨率/大小/时长/艺术家）
- [x] 徽标：实况、视频时长、音乐
- [x] 键盘方向键移动焦点，Enter/Space 打开
- [x] 右键只读菜单：系统打开 / 资源管理器定位 / 复制路径 / 查看信息
- [x] Toast 反馈（复制路径、定位等，2.2 秒自动消失）
- [x] 空文件夹/无结果/读取错误提示
- [x] 音乐卡片进入 Now Playing
- [x] 图片/视频卡片进入查看器
- [x] 实况照片网格悬停 400ms 静音预览（循环播放配对片段）
- [x] 悬停实况开关（设置）
- [ ] 网格虚拟化（当前一次渲染全部行，超大文件夹性能待验证）
- [ ] 网格滚动位置会话恢复

---

## 2. 查看器（图片 / 实况 / 视频）

### 2.1 通用与窗口模式

- [x] 查看器覆盖内容区（保留标题栏）
- [x] 单文件最大化：工具栏按钮 / F11，隐藏标题栏与非必要面板
- [x] 最大化 HUD 与自动隐藏（2.5 秒，鼠标/按键恢复）
- [x] Esc 分层：最大化 → 普通查看器 → 网格；上下文菜单/焦点分层
- [x] 窗口最大化状态与 bounds 持久化（启动恢复）
- [~] 双击标题栏最大化/还原：依赖 Windows 原生命中，需实机复核
- [ ] 最大化时隐藏光标
- [ ] 相邻媒体预加载
- [ ] 共享元素放大过渡 / 减少动效适配

### 2.2 图片查看器

- [x] 图片 contain 显示
- [x] 上一个/下一个（←/→），Home/End
- [x] 胶片带（前后各 12 项、当前高亮、点击跳转）
- [x] 信息面板：文件名、类型、分辨率、大小、修改时间、所在文件夹
- [x] EXIF：相机/镜头/拍摄时间/快门/光圈/ISO/焦距
- [x] 信息面板「在资源管理器中显示」「复制路径」按钮
- [x] 临时旋转 R / Shift+R（缓存，不写回，切换重置）
- [x] 缩放：+/-、0 适应、1 实际大小、比例显示、缩放后拖拽平移
- [x] 幻灯片：S 开始、Space 暂停/继续、Esc 退出、全文件夹图片、间隔 3/5/8 秒设置并持久化
- [~] 双击 100% / 适应（当前通过 0/1 键，双击未接）
- [ ] Ctrl+滚轮以光标为中心缩放 / 触控板捏合
- [ ] 平移边界限制
- [ ] 100% 缩放与真实像素精确对应验证
- [ ] EXIF Orientation 自动方向
- [ ] 图片损坏时的占位与「用系统默认应用打开」错误态

### 2.3 实况照片

- [x] 网格显示实况徽标与配对信息
- [x] 信息面板显示配对片段文件名
- [x] 查看器内点击徽标 / Space 叠加播放配对 MOV（视频帧 + 尝试音频）
- [x] 播放结束回到静止主图
- [x] 查看器内联播放配对 MOV（画面叠加 + 音轨尝试）
- [~] 实况播放环形进度 / 声波 UI（当前为播放中提示 + 控制条）
- [ ] 网格悬停静音循环预览
- [ ] HEVC 实况代理准备状态与缓存
- [ ] 查看器内「显示实况片段」按钮

### 2.4 视频查看器

- [x] 视频卡片时长徽标
- [x] 视频查看器打开（封面 + 播放控件）
- [x] FFmpeg sidecar 帧解码管线（BGRA 24fps ≤960 宽，`-re` 实时）
- [x] 播放 / 暂停 / 暂停后从当前位置恢复
- [x] 进度条（20 分段点击 seek）/ 当前时间 / 总时长
- [x] 视频音轨尝试通过 AudioHost 同步播放
- [x] 视频最大化显示当前帧
- [x] 无 FFmpeg 时回退封面 + 系统播放器并可点击打开
- [x] 真实 MP4 引擎测试（探测、抽帧、逐帧读取）
- [~] GUI 端真实播放与音画同步验收（需手动/录屏验证）
- [~] 进度条点击 seek（20 分段）；拖动 seek 未做
- [x] 音量 -/+ 与静音
- [x] 倍速 0.5× / 1.0× / 1.5× / 2.0×（`[` / `]` 或控制条按钮）
- [ ] 画中画待做
- [x] 视频画面点击/双击切换播放与最大化
- [x] 播放中鼠标静止 2.5 秒控制条自动隐藏
- [x] 播放结束停在最后一帧 + 中央重播按钮（从 0 重播）
- [x] 自动播放下一个视频（默认关，设置项并持久化）
- [ ] HEVC/不兼容编码自动代理转码与缓存
- [x] 视频信息面板补充编码/帧率/码率/音轨编码（ffprobe）
- [~] 键盘 J/L、,/.、M、[ ] 已完成；P 画中画待做
- [ ] 视频播放错误态（原因 + 系统播放器 + 重试）

---

## 3. 音乐与 Now Playing

- [x] 音频标签/封面读取与缓存
- [x] 音频卡片标题/时长/封面显示
- [x] 点击音乐卡片打开 Now Playing（独立视图，无常驻 Dock）
- [x] 内置解码（symphonia 全格式）与 cpal 输出
- [x] 播放/暂停/停止、上一首/下一首、队列列表（当前文件夹音乐）
- [x] 封面/曲名/艺术家/专辑/进度时间/时长展示
- [x] Space 暂停/继续、←/→ 切歌、F11 最大化、Esc 退出/关闭并停止
- [x] Now Playing 最大化（隐藏标题栏，排版自适应）
- [x] 失败错误文案展示
- [x] 不支持格式 FFmpeg 转码 WAV 兜底
- [~] 播放进度来源外部时钟（cpal 回调计数），暂停/恢复/切歌已接线，需实机听感验收
- [~] 进度条点击 seek（20 分段点击已实现；拖动 seek 未做）
- [x] 音量 -/+ 与静音（音量与模式持久化）
- [x] 播放模式：顺序 / 列表循环 / 单曲循环 / 随机
- [x] 播放结束按模式自动推进/重播/随机，顺序模式到末尾停止
- [~] 系统媒体键：全局热键 播放暂停/上一首/下一首/停止 已接入；SMTC 标题/封面/进度同步未做
- [ ] 播完自动推进与队列来源更新细节
- [ ] 无损/格式徽标与音频信息区（码率/采样率/位深）
- [ ] 无播放设备/解码失败完整 UI 状态覆盖

---

## 4. 沉浸浏览与窗口体验

- [x] F11 / 工具栏 ⛶ 进入文件夹沉浸浏览（全屏隐藏标题栏/侧栏）
- [x] 沉浸网格铺满窗口、独立 HUD（品牌/文件夹/计数/筛选/退出）
- [x] HUD 与底部提示 2.5 秒自动隐藏，鼠标/按键恢复
- [x] Esc 退出沉浸恢复进入前窗口状态
- [x] 标题栏拖拽区
- [x] 无边框全屏进出恢复（toggle_fullscreen）
- [~] 沉浸模式光标自动隐藏未做
- [ ] 沉浸浏览网格滚动位置保持验收
- [ ] 窗口 bounds 夹取到可见屏幕区域（多显示器/拔显示器）

---

## 5. 设置、命令面板、快捷键

- [x] 设置面板：语言（中/英）、幻灯片间隔、清理缓存、恢复上次会话、版本信息
- [x] 设置即时保存到 `settings.json`
- [x] 命令面板 Ctrl+K（过滤、↑↓、Enter、Esc、随时开关）
- [x] 快捷键面板 `?`
- [x] 命令项：打开文件夹/文件、重新读取、沉浸、筛选、排序、设置、快捷键、查看器操作、Now Playing 关闭
- [x] 快捷键：Ctrl O / Ctrl Shift O / Ctrl K / Ctrl F / Ctrl , / F5 / F11 / Alt←→↑ / 1–5 / R / I / S / Space / +/-/0/1 / Home/End
- [~] 英文 UI 覆盖不完整：大量硬编码中文（设置/查看器/Now Playing/命令面板/Toast 等）
- [~] 设置项：悬停实况预览、自动播放下一个视频已完成；滚轮行为待做
- [ ] 命令面板文件搜索结果与筛选预览
- [~] `Ctrl+,` 键位在部分键盘布局需实测（`,` 键名解析）

---

## 6. 持久化与状态恢复

- [x] `%LOCALAPPDATA%\X Media\settings.json` 原子写入
- [x] 保存/恢复：窗口位置与尺寸、最大化状态、上次文件夹、最近打开、筛选、排序与方向、信息面板开关、语言、幻灯片间隔、恢复会话开关
- [x] 窗口 resize/max 变化 500ms 防抖保存
- [x] 损坏/缺失设置文件回退默认
- [ ] 网格滚动位置恢复
- [ ] 启动恢复后筛选/排序 UI 与列表一致性验证
- [ ] 上次窗口最大化还原 bounds 实机验证

---

## 7. 系统集成与只读操作

- [x] 系统默认应用打开
- [x] 资源管理器中显示 / 选择
- [x] 复制文件路径到剪贴板
- [x] 只读原则：无删除、重命名、移动、收藏、歌单
- [ ] 文件/文件夹右键菜单（当前只对媒体 tile）
- [ ] 缩略图/代理缓存 LRU 自动淘汰与容量上限
- [~] 系统媒体键全局热键已接入；Windows SMTC 元数据同步未做
- [ ] 单实例唤醒
- [ ] 系统主题/高对比/减少动效适配

---

## 8. 测试与验收

- [x] core 单测：格式分类、大小格式化、时间戳、筛选/排序/标签搜索
- [x] engine 单测：WAV 解码重采样、EXIF 合成解析、图片旋转、WIC 解码、真实 FFmpeg 视频探测/抽帧/逐帧
- [x] 构建检查：`cargo build -p x-media-app --offline`
- [x] 启动冒烟测试（图片目录、音频目录、合成 MP4 目录）
- [ ] 大文件夹性能测试：500 / 5,000 项首屏与缩略图
- [ ] GUI 端视频播放/音画同步/卡顿测试
- [ ] 音频实际听感与音量/暂停/切歌测试
- [ ] 多显示器窗口位置恢复与最大化/还原手工测试
- [ ] 中英文完整走查与布局截断检查
- [ ] 只读行为验证（不写源文件夹）
- [ ] 无网络请求验证
- [ ] Windows 干净环境安装/解压运行验证

---

## 9. 打包发布

- [x] `scripts/fetch-ffmpeg.ps1`
- [x] `scripts/package.ps1`（release 构建 + 复制 exe/ffmpeg/ffprobe/许可/README + zip）
- [x] 运行 `scripts/package.ps1` 生成 `dist/x-media-windows-x64.zip`（86 MB）并验证包内程序可启动
- [ ] 应用图标 / 版本资源 / 文件关联（按需）
- [ ] Inno Setup 安装包（如需）
- [ ] FFmpeg 许可与源码获取说明最终核对

---

## 建议下一步顺序

1. 视频查看器完整控件（seek、音量、倍速、PiP、自动隐藏、结束重播、错误态）与 GUI 实测
2. Now Playing 进度 seek、音量、播放模式、系统媒体键 SMTC
3. 实况照片网格悬停预览 + 代理准备态 + 环形进度 UI
4. 国际化全量收口 + IME 搜索 + 网格滚动恢复
5. 性能/大文件夹测试、打包脚本实测与干净环境验收
