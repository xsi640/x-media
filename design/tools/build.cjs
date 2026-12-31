const fs = require("fs");
const path = require("path");

const root = path.resolve(__dirname, "..");
const symbols = fs.readFileSync(path.join(root, "_symbols.html"), "utf8");

const extraSymbols = `<svg class="sprite" width="0" height="0" aria-hidden="true" focusable="false"><defs>
  <symbol id="i-image" viewBox="0 0 24 24"><rect x="3.5" y="5" width="17" height="14" rx="2.6"/><circle cx="9" cy="10" r="1.7"/><path d="m4.5 17 5-4.5 3.5 3 2.5-2 4.5 3.5"/></symbol>
  <symbol id="i-video" viewBox="0 0 24 24"><rect x="3" y="5.5" width="13" height="13" rx="2.6"/><path d="m16 10 5-2.6v9.2L16 14z"/></symbol>
  <symbol id="i-live" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5"/><circle cx="12" cy="12" r="1.6" fill="currentColor" stroke="none"/></symbol>
  <symbol id="i-info" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 11v5.5M12 7.7v.1"/></symbol>
  <symbol id="i-slideshow" viewBox="0 0 24 24"><rect x="3" y="5" width="18" height="14" rx="2.6"/><path d="m10 9 5 3-5 3z" fill="currentColor" stroke="none"/></symbol>
  <symbol id="i-grid" viewBox="0 0 24 24"><rect x="4" y="4" width="6.5" height="6.5" rx="1.8"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.8"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.8"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.8"/></symbol>
  <symbol id="i-list" viewBox="0 0 24 24"><path d="M8 6.5h12M8 12h12M8 17.5h12M4 6.5h.01M4 12h.01M4 17.5h.01"/></symbol>
  <symbol id="i-sort" viewBox="0 0 24 24"><path d="M5 7h10M5 12h7M5 17h4M17 8v9M14 14l3 3 3-3"/></symbol>
  <symbol id="i-copy" viewBox="0 0 24 24"><rect x="8.5" y="8.5" width="11" height="11" rx="2.2"/><path d="M15.5 5.5a2 2 0 0 0-2-2h-7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2"/></symbol>
  <symbol id="i-pip" viewBox="0 0 24 24"><rect x="3" y="5" width="18" height="14" rx="2.6"/><rect x="11.5" y="11" width="7" height="5.5" rx="1.4"/></symbol>
  <symbol id="i-command" viewBox="0 0 24 24"><path d="M9 9h6v6H9zM9 9V7a2 2 0 1 0-2 2h2zm6 0h2a2 2 0 1 0-2-2v2zm0 6v2a2 2 0 1 0 2-2h-2zm-6 0H7a2 2 0 1 0 2 2v-2z"/></symbol>
  <symbol id="i-rotate" viewBox="0 0 24 24"><path d="M20 11a8 8 0 1 0-2.3 6M20 5v6h-6"/></symbol>
  <symbol id="i-layers" viewBox="0 0 24 24"><path d="m12 4 8.5 4.5L12 13 3.5 8.5z"/><path d="m4 12.5 8 4.3 8-4.3M4 16.5l8 4.3 8-4.3"/></symbol>
  <symbol id="i-wifi-off" viewBox="0 0 24 24"><path d="M3 3l18 18M8.5 13.5a6 6 0 0 1 6.6-1.2M5.5 10.2A10 10 0 0 1 12 8c2 0 3.9.6 5.5 1.6M3.2 6.8A14 14 0 0 1 12 4c3.4 0 6.5 1.1 9 3M12 19h.01"/></symbol>
</defs></svg>`;

const cover = (id) => `<svg viewBox="0 0 600 600"><use href="#${id}"/></svg>`;
const ic = (id, cls = "") => `<svg class="ic ${cls}"><use href="#${id}"/></svg>`;
const kbd = (text) => `<kbd class="glass-kbd">${text}</kbd>`;

function aurora(cls = "") {
  return `<div class="aurora-scene ${cls}" aria-hidden="true">
    <span class="au-blob b1"></span><span class="au-blob b2"></span><span class="au-blob b3"></span>
    <svg class="au-ribbon" viewBox="0 0 1600 1000" preserveAspectRatio="none">
      <defs>
        <linearGradient id="rib1" x1="0" y1="0" x2="1" y2=".6"><stop stop-color="#44FFC8" stop-opacity="0"/><stop offset=".35" stop-color="#4CFFCF" stop-opacity=".55"/><stop offset=".68" stop-color="#8D7BFF" stop-opacity=".45"/><stop offset="1" stop-color="#FF6DB3" stop-opacity="0"/></linearGradient>
        <filter id="blurRib"><feGaussianBlur stdDeviation="18"/></filter>
      </defs>
      <path d="M-80 690 C 210 360, 410 770, 690 450 S 1170 300, 1690 570" fill="none" stroke="url(#rib1)" stroke-width="115" filter="url(#blurRib)"/>
      <path d="M-80 650 C 250 380, 450 730, 740 430 S 1200 330, 1690 520" fill="none" stroke="url(#rib1)" stroke-width="18" opacity=".55"/>
    </svg>
    <span class="grain"></span>
  </div>`;
}

function winbar(sub, placeholder = "搜索当前文件夹") {
  return `<header class="winbar">
    <div class="wb-brand"><span class="x-mark">X</span><strong>X–MEDIA</strong><span class="wb-slash">/</span><span>${sub}</span></div>
    <div class="wb-history">${ic("i-chev-left")}${ic("i-chev-right", "dim")}</div>
    <div class="wb-search">${ic("i-search")}<span>${placeholder}</span><kbd>Ctrl K</kbd></div>
    <div class="wb-right">
      <span class="theme-chip"><i></i>极光玻璃</span>
      <button class="icon-btn" aria-label="命令面板">${ic("i-command")}</button>
      <button class="icon-btn" aria-label="设置">${ic("i-settings")}</button>
      <span class="avatar">R</span>
      <div class="win-controls">${ic("i-min")}${ic("i-max")}${ic("i-close")}</div>
    </div>
  </header>`;
}

function sidebar(opts = {}) {
  if (opts.empty) {
    return `<aside class="side">
    <div class="side-label"><span>文件夹</span><i>FOLDERS</i></div>
    <div class="side-folder tree">
      <a class="empty-folder">${ic("i-folder")}尚未打开文件夹</a>
    </div>
    <div class="side-label"><span>快速开始</span><i>TIPS</i></div>
    <div class="side-recent">
      <a><i></i>拖入文件夹即可开始</a>
      <a><i></i>Ctrl O 选择文件夹</a>
    </div>
    <div class="library-card">
      <div class="lc-top">${ic("i-folder")}<span>当前文件夹</span><i>未打开</i></div>
      <strong>0 <small>个项目</small></strong>
      <div class="storage"><span style="width:0%"></span></div>
      <p>0 B <span>/ 等待选择文件夹</span></p>
    </div>
  </aside>`;
  }
  return `<aside class="side">
    <div class="side-label"><span>文件夹</span><i>FOLDERS</i></div>
    <div class="side-folder tree">
      <a class="root active"><span class="tw">▾</span>${ic("i-folder")}旅行 / 2024 秋<span class="side-more">320</span></a>
      <a class="child">${ic("i-folder")}相机导出</a>
      <a class="child">${ic("i-folder")}实况</a>
      <a class="child">${ic("i-folder")}音乐</a>
      <a class="child">${ic("i-folder")}视频</a>
      <a class="child">${ic("i-folder")}截图</a>
    </div>
    <div class="side-label"><span>最近打开</span><i>RECENT</i></div>
    <div class="side-recent">
      <a><i></i>2023 家庭旅行</a>
      <a><i></i>毕业典礼</a>
    </div>
    <div class="library-card">
      <div class="lc-top">${ic("i-folder")}<span>当前文件夹</span><i>已读取</i></div>
      <strong>320 <small>个项目</small></strong>
      <div class="storage"><span style="width:37%"></span></div>
      <p>84.6 GB <span>/ 5 个子文件夹</span></p>
    </div>
  </aside>`;
}

function filterPills(active = "all", c = { all: "320", photo: "240", video: "36", live: "24", music: "20" }) {
  const items = [["all", "全部", c.all], ["photo", "照片", c.photo], ["video", "视频", c.video], ["live", "实况", c.live], ["music", "音乐", c.music]];
  return `<div class="filter-pills">${items.map(([id, label, n]) => `<button class="${active === id ? "on" : ""}">${label}<i>${n}</i></button>`).join("")}</div>`;
}

function waveBars(count = 58, ratio = 0.43) {
  const pattern = [8, 14, 22, 16, 30, 24, 36, 18, 28, 44, 32, 20, 38, 26, 48, 34, 22, 30, 42, 28, 18, 36, 50, 32, 24, 40, 28, 16, 34, 44, 26, 38, 20, 30, 46, 32, 22, 36, 28, 18, 40, 52, 34, 24, 42, 30, 20, 34, 26, 16, 30, 44, 28, 36, 22, 18, 28, 20];
  let out = "";
  for (let i = 0; i < count; i++) {
    const h = pattern[i % pattern.length];
    out += `<i class="${i < count * ratio ? "on" : ""}" style="--h:${h}%"></i>`;
  }
  return out;
}

function dock() {
  return `<footer class="glass-player">
    <div class="gp-track">
      <div class="gp-cover">${cover("cover-polaris")}</div>
      <div><strong>极光之后</strong><span>LUNE · After the Aurora</span></div>
      <span class="gp-like">${ic("i-more")}</span>
    </div>
    <div class="gp-center">
      <div class="gp-controls">
        <button>${ic("i-shuffle")}</button>
        <button>${ic("i-prev")}</button>
        <button class="gp-play">${ic("i-pause")}</button>
        <button>${ic("i-next")}</button>
        <button class="on">${ic("i-repeat")}</button>
      </div>
      <div class="gp-progress"><span>1:42</span><div class="wave-bars">${waveBars()}</div><span>4:08</span></div>
    </div>
    <div class="gp-tools">
      <button>${ic("i-volume")}</button>
      <span class="vol"><i></i></span>
      <button>${ic("i-queue")}</button>
      <button class="on">${ic("i-repeat")}</button>
      <button>${ic("i-expand")}</button>
    </div>
  </footer>`;
}

/* ---------------- board 1 & 8 background: library ---------------- */
const musicTile = (cov, title, artist, flex = 1, cls = "") => `<figure class="tile cover-tile ${cls}" style="flex:${flex} 1 0;margin:0">
  ${cover(cov)}
  <div class="cover-tile-info"><strong>${title}</strong><span>${artist}</span></div>
  <span class="tbadge">${ic("i-note")}音乐</span>
</figure>`;

function libraryStage() {
  const tile = (img, ratio, cls = "", extra = "") => `<figure class="tile ${cls}" style="flex:${ratio} 1 0;margin:0"><img src="assets/photos/${img}.jpg" alt="">${extra}</figure>`;
  const badge = (icon, text, cls = "") => `<span class="tbadge ${cls}">${ic(icon)}${text}</span>`;
  const folderChip = (name) => `<span class="folder-chip">${ic("i-folder")}${name}${ic("i-chev-right")}</span>`;
  return `<div class="stage full">
    ${sidebar()}
    <main class="main">
      <div class="page-head">
        <div class="page-title">
          <h1>旅行 / 2024 秋</h1>
          <p>Pictures <i>/</i> 旅行 <i>/</i> 2024 秋 <i>/</i> 320 个项目 <i>/</i> 84.6 GB <i>/</i> <b>只读</b></p>
        </div>
        <div class="page-tools">
          ${filterPills("all")}
          <span class="tool-chip">${ic("i-sort")}名称 A–Z${ic("i-chev-down", "chev")}</span>
          <button class="icon-btn" style="width:30px;height:30px;border-radius:9px" aria-label="沉浸浏览">${ic("i-expand")}</button>
          <button class="icon-btn" style="width:30px;height:30px;border-radius:9px" aria-label="更多">${ic("i-more")}</button>
        </div>
      </div>
      <div class="grid-panel glass">
        <div class="folder-row">
          ${folderChip("相机导出")}${folderChip("实况")}${folderChip("音乐")}${folderChip("视频")}${folderChip("截图")}
          <span class="folder-hint">5 个子文件夹</span>
        </div>
        <div class="just-row" style="height:144px">
          ${tile("p1015", 1.5)}
          ${tile("p1018", 0.8, "hover", `<div class="tile-info"><strong>IMG_4821.HEIC</strong><span>4032 × 3024 · 4.2 MB</span></div>`)}
          ${tile("p1016", 1.6)}
          ${tile("p429", 1.0)}
          ${tile("p1062", 0.8, "", badge("i-live", "实况", "live"))}
        </div>
        <div class="just-row" style="height:134px">
          ${tile("p1050", 1.778, "", badge("i-play", "00:42"))}
          ${tile("p1044", 0.8)}
          ${tile("p1074", 0.75)}
          ${tile("p1043", 1.5)}
          ${tile("p1035", 1.5)}
        </div>
        <div class="just-row" style="height:142px">
          ${tile("p439", 1.5)}
          ${tile("p431", 1.333)}
          ${tile("p435", 1.333)}
          ${tile("p452", 0.8)}
          ${musicTile("cover-polaris", "极光之后", "LUNE", 0.9)}
        </div>
        <div class="just-row" style="height:136px">
          ${tile("p1084", 1.5)}
          ${tile("p453", 1.0)}
          ${musicTile("cover-night", "夜航西飞", "陈婧霏", 0.85)}
          ${tile("p1019", 0.8)}
          ${tile("p1039", 1.4)}
        </div>
      </div>
    </main>
  </div>`;
}

const boardLibrary = `<div class="board" id="b-library">
  ${aurora()}
  ${winbar("2024 秋")}
  ${libraryStage()}
</div>`;

/* ---------------- film strip ---------------- */
function filmStrip(items, cur) {
  return `<div class="film">${items
    .map((it, i) => {
      const [size, src, badge] = it;
      let inner;
      if (src.startsWith("cover:")) inner = cover(src.slice(6));
      else inner = `<img src="assets/photos/${src}.jpg" alt="">`;
      const b = badge ? `<span class="mini-badge">${ic(badge)}</span>` : "";
      return `<span class="fthumb ${size} ${i === cur ? "cur" : ""}">${inner}${b}</span>`;
    })
    .join("")}</div>`;
}

/* ---------------- board 2: photo viewer ---------------- */
const photoFilm = [
  ["w", "p1019"], ["p", "p1018"], ["s", "p429"], ["w", "p1015"], ["w", "p1050", "i-play"], ["w", "p1035"],
  ["p", "p1039"], ["p", "p1044"], ["s", "p431"], ["s", "p435"], ["s", "cover:cover-polaris"], ["w", "p1043"],
];
const boardPhoto = `<div class="board" id="b-photo">
  <div class="blur-bg" style="background-image:url('assets/photos/p1015.jpg')"></div>
  ${aurora("dim")}
  ${winbar("照片")}
  <div class="view-bar">
    <div class="vb-left">
      <button class="glass-back" aria-label="返回">${ic("i-chev-left")}</button>
      <div class="vb-title"><strong>IMG_4821.HEIC</strong><span>4032 × 3024 · HEIC · 4.2 MB</span></div>
      <span class="vb-index">12 / 1,284</span>
    </div>
    <div class="vb-right">
      <button class="icon-btn on" aria-label="信息">${ic("i-info")}</button>
      <button class="icon-btn" aria-label="旋转">${ic("i-rotate")}</button>
      <button class="icon-btn" aria-label="幻灯片">${ic("i-slideshow")}</button>
      <button class="icon-btn" aria-label="全屏">${ic("i-expand")}</button>
      <button class="icon-btn" aria-label="更多">${ic("i-more")}</button>
    </div>
  </div>
  <div class="photo-wrap">
    <span class="nav-arrow left">${ic("i-chev-left")}</span>
    <div class="photo-halo" style="background-image:url('assets/photos/p1015.jpg')"></div>
    <div class="view-photo land"><img src="assets/photos/p1015.jpg" alt=""></div>
    <span class="nav-arrow right">${ic("i-chev-right")}</span>
    <span class="zoom-hud">缩放 <b>100%</b> · 适应窗口</span>
  </div>
  <aside class="info-panel">
    <div class="ip-head"><strong>信息</strong><span class="ip-chip">EXIF</span><button class="icon-btn" aria-label="关闭">${ic("i-close")}</button></div>
    <div class="ip-hero"><strong>iPhone 15 Pro</strong><span>主摄 · 26 mm 等效 · 4032 × 3024</span></div>
    <div class="ip-stats">
      <div><span>快门</span><strong>1/120 s</strong></div>
      <div><span>光圈</span><strong>f/1.8</strong></div>
      <div><span>ISO</span><strong>100</strong></div>
    </div>
    <div class="ip-sec">
      <h4>拍摄</h4>
      <div class="ip-row"><span class="k">拍摄时间</span><span class="v">2024年10月3日 17:42</span></div>
      <div class="ip-row"><span class="k">镜头</span><span class="v">24 mm · f/1.78 · 1/120 s</span></div>
      <div class="ip-row"><span class="k">位置</span><span class="v mono">30.2741° N, 120.1551° E</span><button class="icon-btn" style="width:22px;height:22px;border-radius:6px">${ic("i-copy")}</button></div>
    </div>
    <div class="ip-sec">
      <h4>文件</h4>
      <div class="ip-row"><span class="k">文件名</span><span class="v">IMG_4821.HEIC</span></div>
      <div class="ip-row"><span class="k">大小</span><span class="v mono">4.2 MB</span></div>
      <div class="ip-row"><span class="k">位置</span><span class="v">D:\\Pictures\\旅行\\2024 秋</span></div>
      <div class="ip-row"><span class="k">修改时间</span><span class="v">2024年10月3日 17:42</span></div>
    </div>
    <div class="ip-foot">
      <button class="ip-btn">${ic("i-folder")}在资源管理器中显示</button>
      <button class="ip-btn ghost">${ic("i-copy")}</button>
    </div>
  </aside>
  ${filmStrip(photoFilm, 3)}
</div>`;

/* ---------------- board 3: live photo ---------------- */
const liveFilm = [
  ["p", "p1018"], ["w", "p1015"], ["s", "p429"], ["p", "p1062"], ["w", "p1050", "i-play"], ["p", "p1044"],
  ["w", "p1043"], ["p", "p1039"], ["s", "p431"], ["s", "cover:cover-polaris"],
];
const boardLive = `<div class="board" id="b-live">
  <div class="blur-bg" style="background-image:url('assets/photos/p1062.jpg')"></div>
  ${aurora("rose")}
  ${winbar("实况照片")}
  <div class="view-bar">
    <div class="vb-left">
      <button class="glass-back" aria-label="返回">${ic("i-chev-left")}</button>
      <div class="vb-title"><strong>IMG_5032.HEIC</strong><span>3024 × 4032 · HEIC · 3.8 MB</span></div>
      <span class="vb-index">24 / 64</span>
    </div>
    <div class="vb-right">
      <button class="icon-btn" aria-label="信息">${ic("i-info")}</button>
      <button class="icon-btn on" aria-label="实况播放">${ic("i-live")}</button>
      <button class="icon-btn" aria-label="幻灯片">${ic("i-slideshow")}</button>
      <button class="icon-btn" aria-label="全屏">${ic("i-expand")}</button>
      <button class="icon-btn" aria-label="更多">${ic("i-more")}</button>
    </div>
  </div>
  <div class="photo-wrap">
    <span class="nav-arrow left">${ic("i-chev-left")}</span>
    <div class="photo-halo" style="background-image:url('assets/photos/p1062.jpg')"></div>
    <div class="view-photo port">
      <img src="assets/photos/p1062.jpg" alt="">
      <span class="live-pill"><i></i>${ic("i-live")}LIVE 实况</span>
      <div class="live-playback">
        <span class="live-ring">${ic("i-play")}</span>
        <div class="live-copy"><strong>实况播放中</strong><span>0:02 / 0:03 · 有声音</span></div>
        <div class="live-wave">${[6, 12, 20, 10, 24, 16, 8, 18, 26, 14, 9, 22, 12, 16, 7].map((h) => `<i style="height:${h}px"></i>`).join("")}</div>
        <span class="live-kbd">${kbd("Space")} 停止</span>
      </div>
    </div>
    <span class="nav-arrow right">${ic("i-chev-right")}</span>
  </div>
  <aside class="info-panel live-panel">
    <div class="ip-head"><strong>实况</strong><span class="ip-chip">LIVE</span><button class="icon-btn" aria-label="关闭">${ic("i-close")}</button></div>
    <div class="ip-hero"><strong>实况照片</strong><span>主图与 3 秒视频已自动配对，点击或按空格回放。</span></div>
    <div class="ip-sec" style="border-top:0;padding-top:11px">
      <h4>配对片段</h4>
      <div class="pair-card">
        <span class="pair-thumb"><img src="assets/photos/p1062.jpg" alt=""></span>
        <div class="pair-copy"><strong>IMG_5032.MOV</strong><span>00:03 · 18.4 MB · HEVC</span><span>兼容代理 6.2 MB · 已缓存</span></div>
        <span class="pair-play">${ic("i-play")}</span>
      </div>
    </div>
    <div class="ip-sec">
      <h4>主图</h4>
      <div class="ip-row"><span class="k">文件名</span><span class="v">IMG_5032.HEIC</span></div>
      <div class="ip-row"><span class="k">分辨率</span><span class="v mono">3024 × 4032 · 3.8 MB</span></div>
      <div class="ip-row"><span class="k">设备</span><span class="v">iPhone 15 Pro</span></div>
      <div class="ip-row"><span class="k">拍摄时间</span><span class="v">2024年10月3日 17:45</span></div>
    </div>
    <div class="ip-sec">
      <h4>播放</h4>
      <div class="live-note">${ic("i-volume")}带声音播放<span class="toggle" style="margin-left:auto"></span></div>
    </div>
    <div class="ip-foot">
      <button class="ip-btn">${ic("i-folder")}显示实况片段</button>
      <button class="ip-btn ghost">${ic("i-copy")}</button>
    </div>
  </aside>
  ${filmStrip(liveFilm, 3)}
</div>`;

/* ---------------- board 4: video viewer ---------------- */
const videoFilm = [
  ["w", "p1015"], ["p", "p1018"], ["w", "p1016"], ["p", "p1039"], ["w", "p1050", "i-play"], ["p", "p1044"],
  ["w", "p1035"], ["s", "p429"], ["p", "p1062", "i-live"], ["w", "p1043"], ["s", "cover:cover-polaris"],
];
const boardVideo = `<div class="board" id="b-video">
  <div class="blur-bg" style="background-image:url('assets/photos/p1050.jpg')"></div>
  ${aurora("dim")}
  ${winbar("视频")}
  <div class="view-bar">
    <div class="vb-left">
      <button class="glass-back" aria-label="返回">${ic("i-chev-left")}</button>
      <div class="vb-title"><strong>clip_0248.MOV</strong><span>3840 × 2160 · 60 fps · HEVC</span></div>
      <span class="vb-index">8 / 180</span>
    </div>
    <div class="vb-right">
      <span class="vb-index" style="color:#9dffe9;border-color:rgba(123,255,223,.28);background:rgba(92,255,220,.07)">${ic("i-check")} 兼容代理已就绪</span>
      <button class="icon-btn" aria-label="信息">${ic("i-info")}</button>
      <button class="icon-btn" aria-label="幻灯片">${ic("i-slideshow")}</button>
      <button class="icon-btn" aria-label="全屏">${ic("i-expand")}</button>
      <button class="icon-btn" aria-label="更多">${ic("i-more")}</button>
    </div>
  </div>
  <div class="video-wrap">
    <div class="video-frame">
      <img src="assets/photos/p1050.jpg" alt="">
      <div class="video-topchips">
        <span class="vchip mint">${ic("i-check")}HEVC 源 → H.264 兼容播放</span>
        <span class="vchip"><span class="dot"></span>录制 4K · 60 fps</span>
      </div>
      <div class="v-controls">
        <div class="vc-progress">
          <span>01:12</span>
          <div class="vtrack"><span class="buf"></span><span class="fill"></span><span class="knob"></span><span class="tip">01:24</span></div>
          <span>03:45</span>
        </div>
        <div class="vc-row">
          <button class="vc-play" aria-label="暂停">${ic("i-pause")}</button>
          <button class="vc-skip" aria-label="后退 5 秒">${ic("i-prev")}5</button>
          <button class="vc-skip" aria-label="前进 5 秒">${ic("i-next")}5</button>
          <span class="vc-spacer"></span>
          <span class="vc-vol">${ic("i-volume")}<span class="bar"><i></i></span></span>
          <span class="vc-pill">1.0× ${ic("i-chev-down")}</span>
          <button class="vc-icon" aria-label="画中画">${ic("i-pip")}</button>
          <button class="vc-icon" aria-label="全屏">${ic("i-expand")}</button>
        </div>
      </div>
    </div>
  </div>
  ${filmStrip(videoFilm, 4)}
</div>`;

/* ---------------- board 5: music filter (same justified grid) ---------------- */
const musicCovers = [
  ["cover-polaris", "极光之后", "LUNE"],
  ["cover-night", "夜航西飞", "陈婧霏"],
  ["cover-tidal", "云与海", "周深"],
  ["cover-rain", "潮湿的房间", "陈逾"],
  ["cover-amber", "逆光", "孙燕姿"],
  ["cover-orbit", "软轨道", "木星电台"],
  ["cover-signal", "霓虹脉冲", "KIRA"],
  ["cover-static", "琥珀色午后", "Mira Vale"],
  ["cover-night", "静态绽放", "North 47"],
  ["cover-polaris", "夜行频率", "KIRA"],
  ["cover-rain", "凌晨四点", "Blue Hour"],
  ["cover-tidal", "透明海岸", "Glass Coast"],
  ["cover-polaris", "极地信标", "Polar Beacon"],
  ["cover-orbit", "低空飞行", "Low Pass"],
  ["cover-static", "月面漫步", "Moonwalk"],
  ["cover-amber", "余温", "Afterglow"],
  ["cover-night", "北纬 47°", "North 47"],
  ["cover-signal", "频谱", "Spectrum"],
  ["cover-rain", "深蓝回响", "Blue Echo"],
  ["cover-orbit", "等风来", "Wait for Wind"],
];
function musicGridStage() {
  const row = (items, height, last = false) => `<div class="just-row" style="height:${height}px">${items
    .map(([cov, title, artist], i) => last
      ? `<figure class="tile cover-tile" style="flex:0 0 ${height}px;width:${height}px;margin:0">${cover(cov)}<div class="cover-tile-info"><strong>${title}</strong><span>${artist}</span></div><span class="tbadge">${ic("i-note")}音乐</span></figure>`
      : musicTile(cov, title, artist, 1, i === 1 ? "hover" : ""))
    .join("")}</div>`;
  const rows = [
    row(musicCovers.slice(0, 6), 146),
    row(musicCovers.slice(6, 12), 146),
    row(musicCovers.slice(12, 18), 146),
    row(musicCovers.slice(18, 20), 146, true),
  ].join("");
  return `<div class="stage full">
    ${sidebar()}
    <main class="main">
      <div class="page-head">
        <div class="page-title">
          <h1>旅行 / 2024 秋</h1>
          <p>当前筛选 <i>/</i> 音乐 <i>/</i> 20 首 <i>/</i> 1 小时 24 分 <i>/</i> <b>同一网格</b></p>
        </div>
        <div class="page-tools">
          ${filterPills("music")}
          <span class="tool-chip">${ic("i-sort")}名称 A–Z${ic("i-chev-down", "chev")}</span>
          <button class="icon-btn" style="width:30px;height:30px;border-radius:9px" aria-label="沉浸浏览">${ic("i-expand")}</button>
          <button class="icon-btn" style="width:30px;height:30px;border-radius:9px" aria-label="更多">${ic("i-more")}</button>
        </div>
      </div>
      <div class="grid-panel glass">
        ${rows}
      </div>
    </main>
  </div>`;
}

const boardMusic = `<div class="board" id="b-music">
  ${aurora()}
  ${winbar("2024 秋")}
  ${musicGridStage()}
</div>`;

/* ---------------- board 6: now playing ---------------- */
const boardNow = `<div class="board" id="b-now">
  <div class="np-bg-cover">${cover("cover-polaris")}</div>
  ${aurora("rose")}
  ${winbar("正在播放")}
  <div class="np-stage">
    <div class="np-hero">
      <div class="np-cover-wrap">
        <span class="np-halo"></span>
        <div class="np-cover">${cover("cover-polaris")}</div>
        <span class="np-now-chip">NOW PLAYING <b>03</b> / 20</span>
      </div>
      <div class="np-copy">
        <div class="np-kicker"><b>正在播放</b><i></i><span>来自专辑《极光之后》</span><i></i><span>第 3 首，共 20 首</span></div>
        <h1>极光之后</h1>
        <div class="np-artist"><span>LUNE</span><em>After the Aurora</em></div>
        <div class="np-tags"><span>氛围电子</span><span>Dream Pop</span><span>2026</span><em>FLAC · 24bit / 96kHz</em></div>
        <div class="np-progress">
          <span>1:42</span>
          <div class="wave-bars">${waveBars()}</div>
          <span>4:08</span>
        </div>
        <div class="np-controls">
          <button class="np-circle small" aria-label="随机播放">${ic("i-shuffle")}</button>
          <button class="np-circle" aria-label="上一首">${ic("i-prev")}</button>
          <button class="np-play" aria-label="暂停">${ic("i-pause")}</button>
          <button class="np-circle" aria-label="下一首">${ic("i-next")}</button>
          <button class="np-circle small on" aria-label="循环模式">${ic("i-repeat")}</button>
          <span class="np-sep"></span>
          <button class="np-circle small" aria-label="音量">${ic("i-volume")}</button>
          <span class="vol"><i></i></span>
          <button class="np-circle small" aria-label="播放队列">${ic("i-queue")}</button>
          <button class="np-circle small" aria-label="最大化 Now Playing">${ic("i-expand")}</button>
        </div>
      </div>
    </div>
    <div class="np-panel glass">
      <div class="np-tabs">
        <button class="on">播放队列 <i>20</i></button>
        <button>歌曲信息</button>
        <span class="right">仅 Now Playing 内有效${kbd("Esc 关闭并停止")}</span>
      </div>
      <div class="np-queue-src">${ic("i-folder")}来自 旅行 / 2024 秋 <i>· 20 首 · 按当前排序</i></div>
      <div class="np-queue">
        <div class="np-qrow cur"><span class="qn">03</span><strong>极光之后</strong><small>LUNE</small><span class="qd">4:08</span></div>
        <div class="np-qrow"><span class="qn">04</span><strong>夜航西飞</strong><small>陈婧霏</small><span class="qd">3:42</span></div>
        <div class="np-qrow"><span class="qn">05</span><strong>云与海</strong><small>周深</small><span class="qd">4:08</span></div>
        <div class="np-qrow"><span class="qn">06</span><strong>潮湿的房间</strong><small>陈逾</small><span class="qd">4:21</span></div>
        <div class="np-qrow"><span class="qn">07</span><strong>逆光</strong><small>孙燕姿</small><span class="qd">4:54</span></div>
      </div>
    </div>
  </div>
</div>`;

/* ---------------- board 7: empty state ---------------- */
const boardEmpty = `<div class="board" id="b-empty">
  ${aurora()}
  ${winbar("文件夹")}
  <div class="stage">
    ${sidebar({ empty: true })}
    <main class="main">
      <div class="empty-panel glass">
        <span class="corner tl"></span><span class="corner tr"></span><span class="corner bl"></span><span class="corner br"></span>
        <div class="empty-copy">
          <span class="empty-chip"><i></i>本地媒体浏览器 · 只读 · 零上传</span>
          <h1>把文件夹拖到这里，<br><mark>照片、视频、实况和音乐</mark><br>一次看完。</h1>
          <p>文件只在本机读取，不会被移动或改动。实况照片自动配对，HEVC 视频自动生成兼容播放。</p>
          <div class="empty-cta">
            <button class="pill-btn">${ic("i-folder")}选择文件夹</button>
            <button class="ghost-btn">${ic("i-image")}选择文件</button>
          </div>
          <div class="format-row">
            <span>${ic("i-image")}HEIC</span>
            <span>${ic("i-video")}4K HEVC</span>
            <span>${ic("i-live")}实况自动配对</span>
            <span>${ic("i-note")}FLAC 24bit</span>
            <span>${ic("i-wifi-off")}零网络请求</span>
          </div>
          <div class="recent-block">
            <h4>最近打开</h4>
            <div class="recent-list">
              <div class="recent-item">${ic("i-folder")}<strong>旅行 / 2024 秋</strong><span>D:\Pictures\旅行</span><span class="go">${ic("i-arrow-ur")}</span></div>
              <div class="recent-item">${ic("i-folder")}<strong>相机导出</strong><span>D:\Pictures\相机导出</span><span class="go">${ic("i-arrow-ur")}</span></div>
            </div>
          </div>
        </div>
        <div class="collage">
          <span class="c-cover-halo"></span>
          <div class="c-card c-photo">
            <img src="assets/photos/p1018.jpg" alt="">
            <div class="c-label"><strong>IMG_4821.HEIC</strong><span>4032 × 3024</span></div>
          </div>
          <div class="c-card c-cover">${cover("cover-polaris")}</div>
          <div class="c-card c-video">
            <img src="assets/photos/p1050.jpg" alt="">
            <span class="play-dot">${ic("i-play")}</span>
            <div class="c-label"><strong>clip_0248.MOV</strong><span>4K · 00:42</span></div>
          </div>
          <span class="c-float live">${ic("i-live")}实况 · 3 秒</span>
          <span class="c-float hevc">${ic("i-check")}HEVC 代理已就绪</span>
          <span class="c-float flac">${ic("i-note")}FLAC 24bit / 96kHz</span>
        </div>
      </div>
    </main>
  </div>
</div>`;

/* ---------------- board 8: command palette ---------------- */
const cmdItem = (icon, label, key, desc, sel = false, thumb = "") => `<div class="cmd-item ${sel ? "sel" : ""}">
  ${thumb ? `<span class="cmd-thumb"><img src="assets/photos/${thumb}.jpg" alt=""></span>` : ic(icon)}
  <span>${label}</span>${desc ? `<span class="cmd-desc">${desc}</span>` : ""}
  ${key ? `<span class="cmd-key">${key}</span>` : ""}
</div>`;
const boardCmd = `<div class="board dimmed" id="b-cmd">
  ${aurora()}
  ${winbar("2024 秋")}
  ${libraryStage()}
  <div class="cmd-scrim"></div>
  <div class="cmd-palette">
    <div class="cmd-input">${ic("i-search")}<span class="caret"></span><span class="cmd-placeholder">输入操作或文件名…</span><kbd>Ctrl K</kbd></div>
    <div class="cmd-scroll">
      <div class="cmd-group">
        <h5>操作</h5>
        ${cmdItem("i-folder", "打开文件夹…", kbd("Ctrl O"), "", true)}
        ${cmdItem("i-image", "打开文件…", kbd("Ctrl Shift O"))}
        ${cmdItem("i-folder", "打开上级文件夹", kbd("Alt ↑"))}
        ${cmdItem("i-rotate", "重新读取当前文件夹", kbd("F5"))}
        ${cmdItem("i-slideshow", "开始幻灯片", kbd("S"))}
      </div>
      <div class="cmd-group">
        <h5>筛选当前文件夹</h5>
        ${cmdItem("i-image", "照片", "", "240")}
        ${cmdItem("i-live", "实况", "", "24")}
        ${cmdItem("i-note", "音乐", "", "20")}
      </div>
      <div class="cmd-group">
        <h5>文件</h5>
        ${cmdItem("", "IMG_4821.HEIC", "", "4032 × 3024 · 4.2 MB", false, "p1015")}
        ${cmdItem("", "clip_0248.MOV", "", "00:42 · 4K HEVC", false, "p1050")}
      </div>
    </div>
    <div class="cmd-foot">
      <span class="hint">${kbd("↑ ↓")}选择</span>
      <span class="hint">${kbd("Enter")}打开</span>
      <span class="hint">${kbd("Esc")}关闭</span>
      <span class="right">X-MEDIA COMMAND PALETTE · v0.1</span>
    </div>
  </div>
</div>`;

/* ---------------- board 9: immersive browse ---------------- */
const immTile = (img, ratio, badge = "") => `<figure class="tile" style="flex:${ratio} 1 0;margin:0"><img src="assets/photos/${img}.jpg" alt="">${badge}</figure>`;
const immCover = (cov, title, artist, ratio = 0.85, cls = "") => `<figure class="tile cover-tile ${cls}" style="flex:${ratio} 1 0;margin:0">
  ${cover(cov)}
  <div class="cover-tile-info"><strong>${title}</strong><span>${artist}</span></div>
  <span class="tbadge">${ic("i-note")}音乐</span>
</figure>`;
const immRow = (h, tiles) => `<div class="imm-row" style="height:${h}px">${tiles.join("")}</div>`;
const boardImmersive = `<div class="board" id="b-immersive">
  ${aurora()}
  <div class="imm-grid">
    ${immRow(152, [
      immTile("p1015", 1.6),
      immTile("p1018", 0.85, `<div class="tile-info"><strong>IMG_4821.HEIC</strong><span>4032 × 3024 · 4.2 MB</span></div>`),
      immTile("p1016", 1.5),
      immCover("cover-polaris", "极光之后", "LUNE", 0.9),
      immTile("p1062", 0.8, `<span class="tbadge live">${ic("i-live")}实况</span>`),
      immTile("p1050", 1.5, `<span class="tbadge">${ic("i-play")}00:42</span>`),
    ])}
    ${immRow(142, [
      immTile("p1044", 0.8),
      immTile("p1074", 0.75),
      immTile("p1043", 1.5),
      immTile("p1035", 1.4),
      immCover("cover-night", "夜航西飞", "陈婧霏", 0.85, "hover"),
      immTile("p439", 1.3),
      immTile("p431", 1.1),
    ])}
    ${immRow(150, [
      immTile("p435", 1.3),
      immTile("p452", 0.8),
      immTile("p453", 1.0),
      immCover("cover-amber", "琥珀色午后", "Mira Vale", 0.9),
      immTile("p1039", 1.3),
      immTile("p1019", 0.8),
      immTile("p1084", 1.4),
    ])}
    ${immRow(146, [
      immCover("cover-rain", "潮湿的房间", "陈逾", 0.85),
      immTile("p1015", 1.5),
      immTile("p1035", 1.4),
      immCover("cover-orbit", "软轨道", "木星电台", 0.85),
      immTile("p439", 1.4),
      immCover("cover-static", "静态绽放", "North 47", 0.85),
      immTile("p1074", 0.8),
    ])}
    ${immRow(146, [
      immTile("p1043", 1.5),
      immCover("cover-signal", "霓虹脉冲", "KIRA", 0.85),
      immTile("p1084", 1.4),
      immTile("p453", 1.0),
      immCover("cover-tidal", "云与海", "周深", 0.85),
      immTile("p1062", 0.8),
      immTile("p1039", 1.2),
    ])}
  </div>
  <div class="imm-hud">
    <div class="imm-chip"><span class="x-mark">X</span><strong>X–MEDIA</strong><span class="sep">/</span><span>旅行 / 2024 秋</span><i>320 项</i></div>
    <div class="imm-pills">
      <button class="on">全部<i>320</i></button>
      <button>照片<i>240</i></button>
      <button>视频<i>36</i></button>
      <button>实况<i>24</i></button>
      <button>音乐<i>20</i></button>
    </div>
    <div class="imm-chip imm-exit">${ic("i-expand")}<span>F11 / Esc 退出</span></div>
  </div>
  <div class="imm-hint">${ic("i-grid")}<span>移动鼠标显示工具栏</span><i></i><span>静止 2.5 秒自动隐藏 HUD 与光标</span><i></i><span>点击媒体进入查看器 · 音乐进入 Now Playing</span></div>
</div>`;

/* ---------------- board 10: single-file maximized ---------------- */
const boardMaxed = `<div class="board" id="b-max">
  ${aurora("dim")}
  <div class="max-wrap">
    <div class="max-panel max-photo">
      <div class="blur-bg" style="background-image:url('assets/photos/p1015.jpg')"></div>
      <div class="max-top"><span class="max-chip"><strong>IMG_4821.HEIC</strong> · 12 / 1,284</span><span class="max-chip">${ic("i-expand")}Esc 退出最大化</span></div>
      <div class="max-label">照片 / 实况 · 最大化</div>
      <div class="max-photo-wrap"><div class="max-photo"><img src="assets/photos/p1015.jpg" alt=""></div></div>
      <span class="tbadge live" style="left:16px;bottom:46px;z-index:8">${ic("i-live")}实况 · Space 播放</span>
      <div class="max-bottom-hint">Ctrl+滚轮缩放 · 双击 100% / 适应 · F11 还原 · 信息面板 / 胶片带已隐藏</div>
    </div>
    <div class="max-panel max-video">
      <div class="max-video-stage"><img src="assets/photos/p1050.jpg" alt=""></div>
      <div class="max-top"><span class="max-chip"><strong>clip_0248.MOV</strong> · 4K · 60 fps</span><span class="max-chip">${ic("i-expand")}Esc 退出最大化</span></div>
      <div class="max-label">视频 · 最大化</div>
      <div class="v-controls">
        <div class="vc-progress"><span>01:12</span><div class="vtrack"><span class="buf"></span><span class="fill"></span><span class="knob"></span><span class="tip">01:24</span></div><span>03:45</span></div>
        <div class="vc-row">
          <button class="vc-play" aria-label="暂停">${ic("i-pause")}</button>
          <button class="vc-skip" aria-label="后退 5 秒">${ic("i-prev")}5</button>
          <button class="vc-skip" aria-label="前进 5 秒">${ic("i-next")}5</button>
          <span class="vc-spacer"></span>
          <span class="vc-vol">${ic("i-volume")}<span class="bar"><i></i></span></span>
          <span class="vc-pill">1.0× ${ic("i-chev-down")}</span>
          <button class="vc-icon" aria-label="画中画">${ic("i-pip")}</button>
          <button class="vc-icon" aria-label="还原">${ic("i-expand")}</button>
        </div>
      </div>
      <div class="max-bottom-hint">双击画面 / F11 还原 · 静止 2.5 秒控制条与光标自动隐藏</div>
    </div>
    <div class="max-panel max-audio">
      <div class="np-bg-cover" style="position:absolute;inset:-30%">${cover("cover-polaris")}</div>
      ${aurora("rose")}
      <div class="max-top"><span class="max-chip"><strong>正在播放</strong> · Now Playing</span><span class="max-chip">${ic("i-expand")}Esc 退出最大化</span></div>
      <div class="max-label">音频 / Now Playing · 最大化</div>
      <div class="max-audio-body">
        <div class="max-cover">${cover("cover-polaris")}</div>
        <div class="max-audio-title">极光之后</div>
        <div class="max-audio-artist">LUNE <em>After the Aurora</em></div>
        <div class="np-tags"><span>氛围电子</span><span>2026</span><em>FLAC · 24bit / 96kHz</em></div>
        <div class="np-progress"><span>1:42</span><div class="wave-bars">${waveBars(36, 0.43)}</div><span>4:08</span></div>
        <div class="np-controls">
          <button class="np-circle" aria-label="随机">${ic("i-shuffle")}</button>
          <button class="np-circle" aria-label="上一首">${ic("i-prev")}</button>
          <button class="np-play" aria-label="暂停">${ic("i-pause")}</button>
          <button class="np-circle" aria-label="下一首">${ic("i-next")}</button>
          <button class="np-circle on" aria-label="循环">${ic("i-repeat")}</button>
          <span class="np-sep"></span>
          <button class="np-circle" aria-label="音量">${ic("i-volume")}</button>
          <span class="vol"><i></i></span>
        </div>
        <div class="max-audio-queue">
          <div class="qhead"><b>播放队列 20</b><span>歌曲信息</span></div>
          <div class="qsrc">${ic("i-folder")}来自 旅行 / 2024 秋 · 20 首</div>
          <div class="qrow cur"><span>03</span><strong>极光之后</strong><small>LUNE</small><i>4:08</i></div>
          <div class="qrow"><span>04</span><strong>夜航西飞</strong><small>陈婧霏</small><i>3:42</i></div>
          <div class="qrow"><span>05</span><strong>云与海</strong><small>周深</small><i>4:08</i></div>
          <div class="qrow"><span>06</span><strong>潮湿的房间</strong><small>陈逾</small><i>4:21</i></div>
          <div class="qrow"><span>07</span><strong>逆光</strong><small>孙燕姿</small><i>4:54</i></div>
          <div class="qrow"><span>08</span><strong>软轨道</strong><small>木星电台</small><i>4:12</i></div>
          <div class="qrow"><span>09</span><strong>霓虹脉冲</strong><small>KIRA</small><i>3:18</i></div>
        </div>
      </div>
    </div>
  </div>
</div>`;

/* ---------------- gallery page ---------------- */
const pieces = [
  ["library", "01", "文件夹浏览", "Folder View", "文件夹即视图：图片、视频、实况、音乐全部混排在同一个 justified 网格里，音乐以 1:1 封面卡片出现；浏览界面不做音乐播放，没有底部 Dock。", boardLibrary],
  ["photo", "02", "照片查看器", "Photo Viewer", "查看器沿用同一套极光语言：当前照片作为环境光被重度模糊，浮动工具条、EXIF 信息面板与胶片带都使用玻璃材质；工具条 ⛶ / F11 可进入单文件最大化（见 10）。", boardPhoto],
  ["live", "03", "实况照片", "Live Photo", "当前文件夹内同名主图与 MOV 自动配对：点击或按空格带声音播放，环形进度、声波与 LIVE 徽标同时反馈状态；最大化后保留实况播放与缩放，只隐藏外壳面板。", boardLive],
  ["video", "04", "视频播放", "Video Player", "HEVC / 4K 视频自动生成兼容代理，控制条复刻音乐播放器的玻璃质感：进度、音量、倍速、画中画与最大化；最大化时画面 contain 不裁切，控件静止 2.5 秒自动隐藏。", boardVideo],
  ["music", "05", "音乐筛选 · 同一网格", "Music Filter · Same Grid", "筛选「音乐」仍沿用同一个 justified 网格：20 张 1:1 封面卡片只显示当前文件夹的音乐；不切换曲目表，没有「播放全部」或底部 Dock，点击封面进入独立 Now Playing。", boardMusic],
  ["now", "06", "正在播放", "Now Playing", "全屏沉浸视图：模糊封面背景、专辑封面光晕与大字号曲名；进度 / 波形与传输控制内置于本视图，不依赖底部常驻 Dock；⛶ / F11 可最大化隐藏标题栏（见 10），V1 不做歌词。", boardNow],
  ["empty", "07", "空状态", "Empty State", "取景框角标勾勒出拖放区，右侧三张倾斜的媒体卡片预告照片、视频、音乐与实况；下方保留最近打开的文件夹。", boardEmpty],
  ["cmd", "08", "命令面板", "Command Palette", "Ctrl K 唤起玻璃命令面板：操作、筛选当前文件夹与文件名搜索同屏，键帽与选中项薄荷侧条强化键盘优先体验；背景为无 Dock 的混排网格。", boardCmd],
  ["immersive", "09", "沉浸浏览", "Immersive Browse", "F11 或工具栏 ⛶ 进入沉浸浏览：隐藏标题栏与侧栏，混排网格铺满窗口；顶部 HUD 与底部提示在鼠标静止 2.5 秒后自动隐藏，移动或按键恢复；Esc 退出回到普通窗口浏览。", boardImmersive],
  ["max", "10", "单文件最大化", "Maximized Single File", "打开单个文件后的查看 / 播放界面也可以最大化：照片与实况按比例铺满窗口，视频带自动隐藏控制条，音频 Now Playing 重新排布封面、控制与队列；进入后隐藏标题栏与非必要面板，Esc 先还原到普通查看器。", boardMaxed],
];

const gallery = `<!doctype html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>X-MEDIA · 界面设计研究</title>
  <link rel="stylesheet" href="assets/fonts.css">
  <link rel="stylesheet" href="boards.css">
</head>
<body>
  ${symbols}
  ${extraSymbols}
  <header class="gallery-bar">
    <div class="gallery-brand"><span class="gallery-mark">X</span><div><strong>X–MEDIA</strong><span>Interface Studies · Aurora Glass · 2026</span></div></div>
    <nav class="gallery-nav">
      ${pieces.map((p) => `<a href="#${p[0]}">${p[2]}</a>`).join("")}
    </nav>
    <span class="gallery-tip">与 X-MUSIC 同一视觉家族 · 1280 × 800</span>
  </header>
  <main class="gallery">
    ${pieces
      .map(
        (p) => `<section class="piece" id="${p[0]}">
      <div class="piece-head">
        <div><span class="piece-no">${p[1]}</span><h2>${p[2]} <i>${p[3]}</i></h2></div>
        <p>${p[4]}</p>
      </div>
      ${p[5]}
    </section>`
      )
      .join("\n")}
  </main>
</body>
</html>`;

fs.writeFileSync(path.join(root, "index.html"), gallery);
console.log("built design/index.html", gallery.length, "bytes");
