const fs = require("fs");
const path = require("path");

const C = (n, x, y, cls = "") => `<span class="callout ${cls}" style="left:${x}px;top:${y}px">${n}</span>`;
const K = (t) => `<span class="kbd">${t}</span>`;
const helper = (text, x, y, cls = "") => `<span class="helper ${cls}" style="left:${x}px;top:${y}px">${text}</span>`;

function topbar(sub = "文件夹", focus = false) {
  return `<div class="wf-top">
    <div class="wf-brand"><span class="wf-x">X</span><strong>X–MEDIA</strong><em>/</em><span class="sub">${sub}</span></div>
    <div class="wf-hist"><span>‹</span><span style="opacity:.35">›</span></div>
    <div class="wf-search ${focus ? "focus" : ""}">
      <span>⌕</span><span>${focus ? "IMG_48" : "搜索当前文件夹"}</span>${focus ? '<span class="cur" style="width:2px;height:16px;background:#1d2329"></span>' : ""}<span class="k">${K("Ctrl K")}</span>
    </div>
    <div class="wf-right">
      <span class="wf-chip"><i></i>极光玻璃</span>
      <span class="wf-icon">⌘</span><span class="wf-icon">⚙</span><span class="wf-avatar">R</span>
      <div class="wf-wins"><span>—</span><span>□</span><span>×</span></div>
    </div>
  </div>`;
}

function sidebar({ compact = false, empty = false } = {}) {
  if (compact) {
    return `<aside class="wf-side compact">
      <div class="wf-frow active" style="width:42px;padding:0;justify-content:center"><span class="ic"></span></div>
      <div class="wf-frow child" style="width:42px;padding:0;justify-content:center"><span class="ic"></span></div>
      <div class="wf-frow child" style="width:42px;padding:0;justify-content:center"><span class="ic"></span></div>
      <div class="wf-frow child" style="width:42px;padding:0;justify-content:center"><span class="ic"></span></div>
      <div class="wf-frow child" style="width:42px;padding:0;justify-content:center"><span class="ic"></span></div>
      <div style="margin-top:auto;display:flex;flex-direction:column;gap:8px">
        <span class="wf-icon" style="width:38px;height:38px">⌕</span>
        <span class="wf-icon" style="width:38px;height:38px">⚙</span>
      </div>
    </aside>`;
  }
  if (empty) {
    return `<aside class="wf-side">
      <div class="wf-slabel"><span>文件夹</span><i>FOLDERS</i></div>
      <div class="wf-frow child" style="padding-left:10px"><span class="ic"></span>尚未打开文件夹</div>
      <div class="wf-slabel mt"><span>快速开始</span><i>TIPS</i></div>
      <div class="wf-srow"><span class="dot"></span>拖入文件夹即可开始</div>
      <div class="wf-srow"><span class="dot"></span>Ctrl O 选择文件夹</div>
      <div class="wf-scard">
        <div class="row"><span>当前文件夹</span><span class="pill">未打开</span></div>
        <strong>0 <small>个项目</small></strong>
        <div class="bar"><i style="width:0"></i></div>
        <p>0 B / 等待选择文件夹</p>
      </div>
    </aside>`;
  }
  return `<aside class="wf-side">
    <div class="wf-slabel"><span>文件夹</span><i>FOLDERS</i></div>
    <div class="wf-frow active"><span class="ic"></span>旅行 / 2024 秋<span class="n">320</span></div>
    <div class="wf-frow child"><span class="ic"></span>相机导出</div>
    <div class="wf-frow child"><span class="ic"></span>实况</div>
    <div class="wf-frow child"><span class="ic"></span>音乐</div>
    <div class="wf-frow child"><span class="ic"></span>视频</div>
    <div class="wf-frow child"><span class="ic"></span>截图</div>
    <div class="wf-slabel mt"><span>最近打开</span><i>RECENT</i></div>
    <div class="wf-srow"><span class="dot"></span>2023 家庭旅行</div>
    <div class="wf-srow"><span class="dot"></span>毕业典礼</div>
    <div class="wf-scard">
      <div class="row"><span>当前文件夹</span><span class="pill">已读取</span></div>
      <strong>320 <small>个项目</small></strong>
      <div class="bar"><i></i></div>
      <p>84.6 GB / 5 个子文件夹</p>
    </div>
  </aside>`;
}

function dock() {
  const wave = [35, 55, 80, 45, 95, 60, 75, 40, 90, 55, 100, 70, 45, 85, 55, 30, 65, 40, 75, 50, 100, 68, 48, 82, 54, 34, 60, 43, 72, 48, 87, 52, 35, 63, 44, 76, 50, 30, 58, 42, 70, 46, 82, 52, 36, 62].map((h, i) => `<i class="${i < 17 ? "on" : ""}" style="--h:${h}%"></i>`).join("");
  return `<footer class="wf-dock">
    <div class="trk"><div class="cv"></div><div class="tt"><b>极光之后</b><span>LUNE · After the Aurora</span></div><span style="margin-left:auto;font:400 11px var(--mono)">⋯</span></div>
    <div class="cc">
      <div class="ctrl"><span>⇄</span><span>⏮</span><span class="play">⏸</span><span>⏭</span><span>↻</span></div>
      <div class="prog"><span>1:42</span><div class="wave">${wave}</div><span>4:08</span></div>
    </div>
    <div class="rw"><span>🔉</span><span class="vol"><i></i></span><span>≡</span><span>⤢</span></div>
  </footer>`;
}

function picTilesRow(height, items) {
  const tiles = items.map((it) => {
    const cls = it.hover ? " hover" : "";
    const phCls = it.cover ? "ph wf-cover" : "ph";
    let badge = it.badge ? `<span class="wf-badge ${it.live ? "live" : ""}"${it.badge.startsWith("♪") ? ' style="top:8px;left:8px;bottom:auto"' : ""}>${it.badge}</span>` : "";
    let tag = it.tag ? `<span class="wf-tag">${it.tag}</span>` : "";
    let label = it.label ? `<span class="name"><b>${it.label[0]}</b>${it.label[1] || ""}</span>` : "";
    return `<div class="wf-tile${cls}" style="flex:${it.flex} 1 0"><div class="${phCls}"></div>${label}${badge}${tag}</div>`;
  }).join("");
  return `<div class="wf-row" style="height:${height}px">${tiles}</div>`;
}

function boardShell({ id, no, title, en, html, legend }) {
  return `<section class="piece" id="${id}">
    <div class="piece-head">
      <div><span class="pno">${no}</span><h2>${title} <i>${en}</i></h2></div>
      <p>低保真线框 · 布局 / 组件 / 交互标注。数字标注对应画板底部图例。</p>
    </div>
    <div class="wf-board">
      <div class="screen">${html}</div>
      <div class="legend">${legend.map((t, i) => `<div><b>${i + 1}</b><span>${t}</span></div>`).join("")}</div>
    </div>
  </section>`;
}

/* ===================== 01 empty ===================== */
function boardEmpty() {
  const html = `
  ${topbar("文件夹")}
  ${sidebar({ empty: true })}
  <div class="wf-main">
    <div class="wf-panel" style="padding:0;position:relative;border-radius:18px">
      <span style="position:absolute;left:12px;top:12px;width:24px;height:24px;border-top:2px solid var(--ink);border-left:2px solid var(--ink);border-top-left-radius:6px"></span>
      <span style="position:absolute;right:12px;top:12px;width:24px;height:24px;border-top:2px solid var(--ink);border-right:2px solid var(--ink);border-top-right-radius:6px"></span>
      <span style="position:absolute;left:12px;bottom:12px;width:24px;height:24px;border-bottom:2px solid var(--ink);border-left:2px solid var(--ink);border-bottom-left-radius:6px"></span>
      <span style="position:absolute;right:12px;bottom:12px;width:24px;height:24px;border-bottom:2px solid var(--ink);border-right:2px solid var(--ink);border-bottom-right-radius:6px"></span>

      <div style="position:absolute;left:42px;top:42px;width:500px;display:flex;flex-direction:column;gap:14px">
        <span class="wf-chip" style="align-self:flex-start"><i></i>本地媒体浏览器 · 只读 · 零上传</span>
        <div style="font:700 36px/1.2 var(--sans);letter-spacing:-.045em">把文件夹拖到这里，<br><span style="text-decoration:underline;text-decoration-thickness:2px;text-underline-offset:5px">照片、视频、实况和音乐</span><br>一次看完。</div>
        <div class="note" style="max-width:420px;font-size:11.5px;line-height:1.75">文件只在本机读取，不会被移动或改动。实况自动配对，HEVC 自动生成兼容播放；不建库、不导入。</div>
        <div style="display:flex;gap:9px;margin-top:4px">
          <span style="height:40px;padding:0 17px;display:inline-flex;align-items:center;gap:7px;border:1.5px solid var(--ink);border-radius:999px;background:var(--ink);color:var(--screen);font:600 11px var(--sans)">▢ 选择文件夹</span>
          <span style="height:40px;padding:0 16px;display:inline-flex;align-items:center;gap:7px;border:1.5px solid var(--ink);border-radius:999px;background:var(--panel);font:500 10.5px var(--sans)">▣ 选择文件</span>
        </div>
        <div style="display:flex;gap:6px;flex-wrap:wrap;margin-top:2px">
          ${["HEIC", "4K HEVC", "◎ 实况自动配对", "♪ FLAC 24bit", "⊘ 零网络请求"].map((x) => `<span style="height:23px;padding:0 8px;display:inline-flex;align-items:center;border:1.25px solid var(--line-soft);border-radius:6px;background:var(--fill-2);font:400 8px/1 var(--mono);color:var(--ink-2)">${x}</span>`).join("")}
        </div>
        <div style="margin-top:14px">
          <div class="wf-label" style="margin-bottom:7px">最近打开</div>
          <div style="display:flex;flex-direction:column;gap:6px">
            <div style="height:38px;padding:0 11px;display:flex;align-items:center;gap:9px;border:1.5px solid var(--line-soft);border-radius:10px;background:var(--fill-2);font-size:10px"><span class="mono">▢</span><b>旅行 / 2024 秋</b><span class="mono muted" style="font-size:8px">D:\\Pictures\\旅行</span><span class="mono" style="margin-left:auto">↗</span></div>
            <div style="height:38px;padding:0 11px;display:flex;align-items:center;gap:9px;border:1.5px solid var(--line-soft);border-radius:10px;background:var(--fill-2);font-size:10px"><span class="mono">▢</span><b>相机导出</b><span class="mono muted" style="font-size:8px">D:\\Pictures\\相机导出</span><span class="mono" style="margin-left:auto">↗</span></div>
          </div>
        </div>
      </div>

      <div style="position:absolute;right:34px;top:44px;width:340px;height:400px">
        <div style="position:absolute;left:0;top:34px;width:180px;height:235px;border:2px solid var(--ink);border-radius:15px;background:var(--fill);transform:rotate(-6deg);box-shadow:6px 6px 0 rgba(29,35,41,.14)"><div class="ph" style="position:absolute;inset:0;border-radius:13px"></div><div style="position:absolute;left:10px;bottom:10px;font:600 9.5px var(--sans)">IMG_4821.HEIC</div></div>
        <div style="position:absolute;right:6px;top:0;width:128px;height:128px;border:2px solid var(--ink);border-radius:15px;background:repeating-linear-gradient(135deg,#d7d4ca 0 6px,#cfccc1 6px 12px);transform:rotate(8deg);box-shadow:6px 6px 0 rgba(29,35,41,.14)"><div style="position:absolute;left:8px;bottom:8px;font:600 8px var(--mono)">COVER</div></div>
        <div style="position:absolute;right:0;top:150px;width:225px;height:140px;border:2px solid var(--ink);border-radius:14px;background:var(--fill);transform:rotate(4deg);box-shadow:6px 6px 0 rgba(29,35,41,.14)"><div class="ph" style="position:absolute;inset:0;border-radius:12px"></div><span style="position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);width:38px;height:38px;display:grid;place-items:center;border:2px solid var(--ink);border-radius:50%;background:var(--panel);font-size:12px">▶</span><div style="position:absolute;left:10px;bottom:8px;font:600 9px var(--sans)">clip_0248.MOV <span class="mono muted" style="font-weight:400;font-size:7.5px">4K · 00:42</span></div></div>
        <span class="wf-badge live" style="left:170px;top:22px;bottom:auto">◎ 实况 · 3 秒</span>
        <span class="wf-badge" style="right:4px;top:300px;bottom:auto">✓ HEVC 代理已就绪</span>
        <span class="wf-badge" style="left:6px;top:330px;bottom:auto">♪ FLAC 24bit / 96kHz</span>
      </div>
    </div>
  </div>
  ${C(1, 242, 100)}${C(2, 362, 78)}${C(3, 640, 320)}${C(4, 300, 500)}${C(5, 990, 54)}${C(6, 760, 210)}`;
  return boardShell({
    id: "w01", no: "W01", title: "空状态（未打开文件夹）", en: "Empty / Onboarding", html,
    legend: [
      "侧栏只有文件夹树 + 最近打开；未打开时没有媒体分类，也没有最近文件夹。",
      "主区是取景框角标围成的拖放区：整窗可接收拖入文件夹 / 文件，松手即打开。",
      "主按钮「选择文件夹」走系统选择器；次按钮「选择文件」打开所在文件夹并定位文件（不自动进查看器）。",
      "最近打开最多 8 条，只显示名称 + 路径尾部，可一键重新打开；不显示媒体数量。",
      "右侧三张倾斜卡片预告照片 / 视频 / 专辑封面；格式能力只列 V1 支持范围（HEIC、4K HEVC、实况配对、FLAC、零网络）。",
      "V1 仅 Aurora Glass 单一主题；启动时恢复上次会话，若路径失效则回到此空状态并保留最近打开。",
    ],
  });
}

/* ===================== 02 folder browse ===================== */
function boardBrowse() {
  const row1 = picTilesRow(184, [
    { flex: 1.5 },
    { flex: 0.8, hover: true, label: ["IMG_4821.HEIC", "4032 × 3024 · 4.2 MB"] },
    { flex: 1.6, tag: "JPG" },
    { flex: 1.0 },
    { flex: 0.8, live: true, badge: "◎ 实况" },
  ]);
  const row2 = picTilesRow(172, [
    { flex: 1.78, badge: "▶ 00:42" },
    { flex: 0.8 },
    { flex: 0.75, tag: "HEIC" },
    { flex: 1.5 },
    { flex: 1.5 },
  ]);
  const row3 = picTilesRow(186, [
    { flex: 1.5 },
    { flex: 1.33 },
    { flex: 1.33 },
    { flex: 0.8 },
    { flex: 1.0, cover: true, badge: "♪ 音乐", label: ["极光之后", "LUNE"] },
  ]);
  const html = `
  ${topbar("2024 秋")}
  ${sidebar()}
  <div class="wf-main">
    <div class="wf-head">
      <div class="wf-title">
        <h1>旅行 / 2024 秋</h1>
        <p>Pictures / 旅行 / 2024 秋 / 320 个项目 / 84.6 GB / 只读</p>
      </div>
      <div class="wf-tools">
        <span class="wf-pill on">全部<i>320</i></span>
        <span class="wf-pill">照片<i>240</i></span>
        <span class="wf-pill">视频<i>36</i></span>
        <span class="wf-pill">实况<i>24</i></span>
        <span class="wf-pill">音乐<i>20</i></span>
        <span class="wf-tool">⇅ 名称 A–Z</span>
        <span class="wf-tool sq" title="沉浸浏览">⛶</span>
        <span class="wf-tool sq">⋯</span>
      </div>
    </div>
    <div class="wf-panel">
      <div class="wf-folder-row">
        ${["相机导出", "实况", "音乐", "视频", "截图"].map((n) => `<span class="wf-folder-chip"><span class="ic"></span>${n} ›</span>`).join("")}
        <span class="hint">5 个子文件夹</span>
      </div>
      ${row1}${row2}${row3}
    </div>
  </div>
  ${helper("悬停：蓝色虚线 = 薄荷描边 + 文件名/分辨率；无阴影、无位移", 455, 285, "b")}
  ${C(1, 214, 160)}${C(2, 252, 86)}${C(3, 800, 118)}${C(4, 258, 214)}${C(5, 430, 285, "o")}${C(6, 1195, 395)}${C(7, 1165, 640)}${C(8, 792, 22)}`;
  return boardShell({
    id: "w02", no: "W02", title: "文件夹浏览主界面", en: "Folder View", html,
    legend: [
      "左侧文件夹树：根 = 打开的文件夹；只有当前文件夹行显示媒体数量，子文件夹不显示数量（不预扫描子目录）。",
      "面包屑 / Alt←→↑：显示当前路径，前进后退与返回上级；进入子文件夹后根随之扩展。",
      "类型筛选胶囊：只过滤当前文件夹，计数仅当前文件夹；结果仍是同一 justified 网格，不切换为列表或按类型的专用页面（W07）；工具栏 ⛶ / F11 进入沉浸浏览（W12），窗口最大化由标题栏 □ / 双击完成。",
      "子文件夹卡片：只在「全部」筛选下显示，随网格滚动、不吸顶；单击进入，不显示内部数量。",
      "justified 网格：图片 / 视频 / 实况 / 音乐默认全部混排；等行高不等宽、保留原比例；固定目标行高约 150px，不提供密度档位与列表切换。",
      "徽标：视频显示时长、实况显示 ◎ 实况、音乐显示 ♪ 音乐；V1 无收藏心形。",
      "音乐卡片：与其他媒体同在一个混排网格，以 1:1 封面卡片呈现；单击 / Enter 进入 Now Playing 开始播放。浏览界面本身不做音乐播放，没有播放按钮，也没有底部 Dock。",
      "顶栏搜索：只过滤当前文件夹文件名（「全部」与「音乐」筛选下也匹配音频标签），即时过滤。",
    ],
  });
}

/* ===================== 03 browse states ===================== */
function boardBrowseStates() {
  const html = `
  <div class="mini" style="left:24px;top:22px;width:608px;height:358px">
    <div class="mini-head">A · 拖入文件 / 文件夹<span class="tag">整窗接收</span></div>
    <div class="mini-body">
      <div style="position:absolute;inset:12px;border:1.5px dashed var(--line);border-radius:12px;background:var(--fill-2)"></div>
      <div style="position:absolute;inset:12px;border:2px dashed var(--blue);border-radius:12px"></div>
      <div style="position:absolute;left:50%;top:44%;transform:translate(-50%,-50%);padding:12px 20px;border:1.5px solid var(--ink);border-radius:12px;background:var(--panel);text-align:center;font-weight:700;font-size:15px">松手即可打开<span style="display:block;margin-top:6px;font:400 9px var(--mono);color:var(--muted)">整窗 4 个角标向内收拢 + 中心提示</span></div>
      <div style="position:absolute;left:16px;bottom:14px;right:16px;display:flex;gap:8px;font-size:9px">
        <div class="wf-box" style="flex:1;padding:8px 10px"><b>文件夹</b><div class="muted" style="margin-top:3px">作为新根打开，恢复「全部」筛选</div></div>
        <div class="wf-box" style="flex:1;padding:8px 10px"><b>文件</b><div class="muted" style="margin-top:3px">打开所在文件夹并聚焦该文件，不自动进查看器</div></div>
      </div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:22px;width:608px;height:358px">
    <div class="mini-head">B · 搜索当前文件夹<span class="tag">即时过滤 · 不跨目录</span></div>
    <div class="mini-body">
      <div class="wf-search focus" style="width:100%;margin-bottom:9px"><span>⌕</span><span>IMG_48</span><span style="width:2px;height:16px;background:var(--ink)"></span><span class="k">Esc 清除</span></div>
      <div style="font:400 8.5px var(--mono);color:var(--muted);margin-bottom:7px">当前文件夹 · 3 个结果</div>
      <div style="display:flex;gap:7px;height:118px">
        ${[1, 2, 3].map((i) => `<div class="wf-tile" style="flex:1"><div class="ph"></div><span class="name"><b>IMG_48${i}${i === 1 ? "_HEIC" : ""}</b>${i === 2 ? "H.HEIC" : ""}</span></div>`).join("")}
      </div>
      <div style="margin-top:12px;display:grid;grid-template-columns:1fr 1fr;gap:8px">
        <div class="wf-box dash" style="padding:9px 10px;font-size:9px"><b>匹配规则</b><div class="muted" style="margin-top:3px">文件名子串（不区分大小写），匹配片段高亮；音乐 / 全部额外匹配标题、艺术家、专辑。</div></div>
        <div class="wf-box dash" style="padding:9px 10px;font-size:9px"><b>无结果</b><div class="muted" style="margin-top:3px">「没有找到“婚礼”相关内容」+ 「清除搜索」按钮；不递归子文件夹。</div></div>
      </div>
    </div>
  </div>

  <div class="mini" style="left:24px;top:398px;width:608px;height:378px">
    <div class="mini-head">C · 右键 / 更多菜单：只读操作<span class="tag">无删除 / 无收藏</span></div>
    <div class="mini-body">
      <div style="display:flex;gap:12px;height:100%">
        <div style="flex:1;display:flex;flex-direction:column;gap:7px">
          <div class="wf-tile" style="flex:1;min-height:150px"><div class="ph"></div><span class="name"><b>IMG_4821.HEIC</b>4032 × 3024</span><span class="wf-tag">右键</span></div>
          <div style="font:400 8.5px/1.5 var(--mono);color:var(--muted)">右键 tile / 查看器「⋯」/ 列表行<br>菜单内容完全一致；只读，不修改源文件。</div>
        </div>
        <div class="wf-box" style="flex:1;padding:6px;display:flex;flex-direction:column;gap:1px;font-size:10px">
          ${[["↗", "打开"], ["▷", "用系统默认应用打开"], ["▢", "在资源管理器中显示"], ["⧉", "复制文件路径"], ["ⓘ", "查看信息"]].map(([i, t]) => `<div style="height:31px;display:flex;align-items:center;gap:9px;padding:0 9px;border-radius:7px;${t === "打开" ? "background:var(--fill-2);font-weight:600" : ""}"><span class="mono" style="width:14px">${i}</span>${t}</div>`).join("")}
          <div class="hr"></div>
          <div style="height:30px;display:flex;align-items:center;gap:9px;padding:0 9px;color:var(--muted);font-size:9px"><span class="mono">✕</span>没有「移到回收站 / 重命名 / 收藏」</div>
        </div>
      </div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:398px;width:608px;height:378px">
    <div class="mini-head">D · 空文件夹 / 错误态<span class="tag">明确下一步</span></div>
    <div class="mini-body" style="display:grid;grid-template-columns:1fr 1fr;gap:9px">
      <div class="wf-box" style="padding:10px;display:flex;flex-direction:column;gap:8px">
        <div style="height:28px;display:flex;gap:5px"><span class="wf-folder-chip"><span class="ic"></span>相机导出 ›</span><span class="wf-folder-chip"><span class="ic"></span>音乐 ›</span></div>
        <div class="wf-box dash" style="flex:1;display:grid;place-items:center;text-align:center;font-size:9.5px;line-height:1.7;color:var(--muted)">这个文件夹里还没有媒体<br><span class="mono" style="font-size:8px">子文件夹卡片仍然显示 · Alt ↑ 返回上级</span></div>
      </div>
      <div style="display:flex;flex-direction:column;gap:8px">
        <div class="wf-box" style="padding:9px 10px;border-color:var(--red)"><b style="color:var(--red);font-size:9.5px">文件夹已不存在或无法访问</b><div class="muted" style="margin-top:4px;font-size:8.5px;line-height:1.5">显示原因 + 主按钮「重新选择文件夹」；不崩溃、保留最近打开。</div></div>
        <div class="wf-box" style="padding:9px 10px"><b style="font-size:9.5px">图片损坏 / 无法解码</b><div class="muted" style="margin-top:4px;font-size:8.5px;line-height:1.5">查看器内占位图 + 原因 + 「用系统默认应用打开」。</div></div>
        <div class="wf-box" style="padding:9px 10px"><b style="font-size:9.5px">视频无法播放</b><div class="muted" style="margin-top:4px;font-size:8.5px;line-height:1.5">原因摘要 + 「用系统播放器打开」「重试」。</div></div>
        <div class="wf-box dash" style="padding:9px 10px;font-size:8.5px;color:var(--muted)">读取中：只显示轻量进度与文件夹名，可取消；非媒体文件完全忽略。</div>
      </div>
    </div>
  </div>
  ${C(1, 600, 38)}${C(2, 1240, 150)}${C(3, 40, 420)}${C(4, 630, 410)}`;
  return boardShell({
    id: "w03", no: "W03", title: "浏览状态与交互覆盖", en: "Browse States", html,
    legend: [
      "拖入文件夹 → 作为新根打开；拖入文件 → 打开所在文件夹并高亮聚焦该文件（不自动打开查看器）；跨文件夹混拖以第一个文件为准 + Toast 提示其余未打开。",
      "搜索只作用于当前文件夹（文件名；音乐标签在「音乐」「全部」下也匹配）；匹配片段高亮；无结果给清除搜索动作。",
      "右键 / 更多菜单仅只读：打开、系统打开、资源管理器显示、复制路径、信息；无删除、重命名、收藏。",
      "空文件夹保留子文件夹卡片 + 空态说明；错误态（路径失效、图片损坏、视频错误）都给原因与可执行下一步。",
      "所有 Toast 位于底部居中，2.2 秒、同时最多 1 条；非媒体文件忽略且不出现在界面。",
    ],
  });
}

/* ===================== 04 photo viewer ===================== */
function boardPhoto() {
  const filmSizes = [58, 40, 44, 74, 42, 74, 60, 66, 44, 50, 62, 74];
  const film = filmSizes.map((w, i) => `<span class="fthumb ${i === 3 ? "cur" : ""}" style="width:${w}px"><span class="fb">${i === 6 ? "▶" : i === 7 ? "◎" : ""}</span></span>`).join("");
  const html = `
  <div class="wf-viewer">
    ${topbar("照片")}
    <div class="vbar">
      <div class="vb-l">
        <span class="round-btn">‹</span>
        <div><div style="font:700 13.5px var(--sans)">IMG_4821.HEIC</div><div class="mono muted" style="margin-top:4px;font-size:8px">4032 × 3024 / HEIC / 4.2 MB</div></div>
        <span class="wf-pill" style="margin-left:6px">12 / 1,284</span>
      </div>
      <div class="vb-r">
        <span class="wf-icon">ⓘ</span><span class="wf-icon">⟳</span><span class="wf-icon">▷</span><span class="wf-icon">⛶</span><span class="wf-icon">⋯</span>
      </div>
    </div>
    <div class="stage">
      <span class="nav-arrow" style="left:2px">‹</span>
      <div class="stage-box" style="width:620px;height:420px;border-radius:16px">
        <div class="ph"></div>
        <div style="position:absolute;left:12px;bottom:12px;z-index:3" class="wf-badge live">◎ 实况 · 点击 / Space 播放</div>
        <div class="stage-cap">图片完整显示（contain） · 四周留白 · 背景 = 当前图重度模糊 + 极光</div>
      </div>
      <span class="nav-arrow" style="right:2px">›</span>
      <div style="position:absolute;left:50%;bottom:50px;transform:translateX(-50%);" class="wf-badge">缩放 100% · 适应窗口</div>
    </div>
    <aside class="info-panel">
      <h3>信息 <span class="wf-pill" style="height:20px;padding:0 6px;font:400 7.5px var(--mono)">EXIF</span><span style="margin-left:auto" class="mono">×</span></h3>
      <div class="hero"><strong>iPhone 15 Pro</strong><span>主摄 · 26 mm 等效 · 4032 × 3024</span></div>
      <div class="stats"><div><span>快门</span><b>1/120 s</b></div><div><span>光圈</span><b>f/1.8</b></div><div><span>ISO</span><b>100</b></div></div>
      <div class="sec"><h4>拍摄</h4>
        <div class="kv"><span class="k">拍摄时间</span><span class="v">2024-10-03 17:42</span></div>
        <div class="kv"><span class="k">镜头</span><span class="v">24 mm · f/1.78 · 1/120 s</span></div>
        <div class="kv"><span class="k">位置</span><span class="v">30.2741° N, 120.1551° E ⧉</span></div>
      </div>
      <div class="sec"><h4>文件</h4>
        <div class="kv"><span class="k">大小</span><span class="v">4.2 MB</span></div>
        <div class="kv"><span class="k">位置</span><span class="v">D:\\Pictures\\旅行\\2024 秋</span></div>
      </div>
      <div class="foot"><span class="b">▢ 在资源管理器中显示</span><span class="b" style="flex:0 0 38px">⧉</span></div>
    </aside>
    <div class="film">${film}</div>
    <div class="progress-top" style="width:22%;background:var(--blue);opacity:.25"></div>
  </div>
  ${helper("幻灯片中：隐藏顶栏工具/胶片带，仅留顶部 2px 进度条；Space 暂停 · Esc 退出", 44, 660, "b")}
  ${C(1, 1248, 152)}${C(2, 46, 360)}${C(3, 400, 500)}${C(4, 920, 430)}${C(5, 326, 628)}${C(6, 1210, 330)}${C(7, 40, 690)}${C(8, 520, 704)}${C(9, 760, 86)}`;
  return boardShell({
    id: "w04", no: "W04", title: "照片查看器", en: "Photo Viewer", html,
    legend: [
      "查看器覆盖窗口内容区（保留顶栏）：返回 Esc、文件名/元数据、序号；右上按钮为 信息、旋转 R、幻灯片 S、最大化/全屏 F11（W13）、更多（只读），无收藏。",
      "左右箭头 / 点击画面边缘切换媒体；←/→ 上一个下一个、Home/End 首尾，预加载前后各 2 项。",
      "舞台：图片 contain 完整显示（最大高度受顶栏/胶片带约束）；背景 = 当前图模糊环境光 + 极光；无边框卡片感。",
      "缩放：Ctrl+滚轮以光标为中心、触控板捏合、+/-、0 适应、1 实际大小、双击切换；放大后拖拽平移。25%–800%。",
      "实况徽标：图片左下角胶囊；点击或 Space 带声音播放（W05）；无实况时隐藏。",
      "信息面板：I 键或 ⓘ 开关；300px 玻璃面板覆盖在右侧不改变图片尺寸；分组 文件/拍摄/图像/视频/实况；空组隐藏。",
      "胶片带：当前项蓝色描边并自动居中，点击跳转；窗口化只渲染附近条目；随当前筛选与排序。",
      "幻灯片：S 播放当前文件夹全部照片+实况（不受筛选影响，默认 5s，可选 3/5/8s）；无照片时 Toast「这个文件夹没有可放映的照片」。",
      "临时旋转：R / Shift+R 旋转 90° 仅影响视角、不写回；切换媒体或重开重置；信息面板显示实际方向。",
    ],
  });
}

/* ===================== 05 live photo states ===================== */
function boardLive() {
  const html = `
  <div class="mini" style="left:24px;top:22px;width:608px;height:352px">
    <div class="mini-head">A · 网格悬停 · 静音预览<span class="tag">悬停 0.4s</span></div>
    <div class="mini-body">
      <div style="display:flex;gap:8px;height:170px">
        <div class="wf-tile" style="flex:1"><div class="ph"></div><span class="wf-badge">▶ 00:42</span></div>
        <div class="wf-tile hover" style="flex:0.85"><div class="ph"></div><span class="wf-badge live">◎ 实况</span><span class="wf-tag">0:01 / 0:03 🔇</span></div>
        <div class="wf-tile" style="flex:1.1"><div class="ph"></div></div>
      </div>
      <div style="margin-top:12px;display:grid;grid-template-columns:1fr 1fr;gap:8px;font-size:9px">
        <div class="wf-box" style="padding:9px 10px"><b>交互</b><div class="muted" style="margin-top:4px;line-height:1.55">悬停约 400 ms 后开始静音循环；移开立即停止；只解码当前悬停项；不预加载整屏。</div></div>
        <div class="wf-box" style="padding:9px 10px"><b>开关</b><div class="muted" style="margin-top:4px;line-height:1.55">设置「悬停静音预览实况」可关闭；关闭后只显示 ◎ 实况 徽标。</div></div>
      </div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:22px;width:608px;height:352px">
    <div class="mini-head">B · 查看器 · 静止态<span class="tag">配对完成</span></div>
    <div class="mini-body">
      <div style="display:flex;gap:12px;height:100%">
        <div class="wf-tile" style="flex:0 0 210px;height:100%;border-radius:12px"><div class="ph"></div><span class="wf-badge live" style="left:10px;bottom:10px">◎ 实况</span></div>
        <div style="flex:1;display:flex;flex-direction:column;gap:8px;font-size:9.5px">
          <div style="font:700 13px var(--sans)">IMG_5032.HEIC</div>
          <div class="mono muted" style="font-size:8px">3024 × 4032 / HEIC / 3.8 MB / 信息面板显示配对片段</div>
          <div class="wf-box" style="padding:9px 10px"><b>配对片段</b><div class="muted" style="margin-top:4px;line-height:1.5">IMG_5032.MOV · 00:03 · 18.4 MB · HEVC<br>代理 6.2 MB · 已缓存</div></div>
          <div class="wf-box dash" style="padding:9px 10px;line-height:1.55;color:var(--muted)">静止态只显示主图；点击徽标或按 <span class="kbd">Space</span> 开始播放；<br>左下角胶囊始终可见，可重复回放。</div>
          <div style="margin-top:auto;display:flex;gap:7px"><span class="wf-tool">▢ 显示实况片段</span><span class="wf-tool sq">⧉</span></div>
        </div>
      </div>
    </div>
  </div>

  <div class="mini" style="left:24px;top:392px;width:608px;height:384px">
    <div class="mini-head">C · 播放中（带声音）<span class="tag">叠加主图 · 播完自动回主图</span></div>
    <div class="mini-body">
      <div class="wf-tile" style="height:190px;border-radius:12px">
        <div class="ph"></div>
        <span class="wf-badge live" style="top:10px;left:10px;bottom:auto">● LIVE 实况</span>
        <div style="position:absolute;left:10px;right:10px;bottom:10px;z-index:4;height:54px;display:flex;align-items:center;gap:10px;padding:0 12px;border:1.5px solid var(--ink);border-radius:14px;background:var(--panel)">
          <span style="width:30px;height:30px;border:3px solid var(--blue);border-right-color:var(--line-soft);border-radius:50%;display:grid;place-items:center;font-size:10px">▶</span>
          <div style="flex:1"><b style="font-size:10px">实况播放中</b><div class="mono muted" style="margin-top:3px;font-size:7.5px">0:02 / 0:03 · 有声音</div></div>
          <div style="display:flex;align-items:center;gap:2px;height:22px">${[8, 16, 22, 12, 20, 10, 18, 9, 15, 7].map((h) => `<i style="display:block;width:2.5px;height:${h}px;background:var(--ink-2)"></i>`).join("")}</div>
          <span class="kbd">Space 停止</span>
        </div>
      </div>
      <div style="margin-top:10px;display:flex;gap:8px;font-size:9px">
        <div class="wf-box" style="flex:1;padding:9px 10px"><b>播放状态</b><div class="muted" style="margin-top:3px;line-height:1.5">环形进度 + 声波；再次点击 / Space 停止；播完自动回到静止主图；可随时切换上一个 / 下一个。</div></div>
        <div class="wf-box" style="flex:1;padding:9px 10px"><b>声音</b><div class="muted" style="margin-top:3px;line-height:1.55">查看器内默认带声音；系统音量与静音键生效；网格悬停永远静音。</div></div>
      </div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:392px;width:608px;height:384px">
    <div class="mini-head">D · 配对规则与边界状态<span class="tag">同文件夹 · 同名</span></div>
    <div class="mini-body" style="display:flex;flex-direction:column;gap:8px;font-size:9px">
      <div class="wf-box" style="padding:9px 10px"><b>配对规则</b><div class="muted" style="margin-top:4px;line-height:1.6">同文件夹、主文件名相同（大小写不敏感）；图片 heic/heif/jpg/jpeg + 视频 mov/mp4。<br>唯一候选直接配对（无 24h 时间阈值）；多个候选才取 mtime 最近；HEIC 优先于 JPG。</div></div>
      <div style="display:flex;gap:8px">
        <div class="wf-box dash" style="flex:1;padding:9px 10px"><b style="color:var(--ink)">同名 HEIC + JPG + MOV</b><div class="muted" style="margin-top:4px;line-height:1.55">HEIC 与 MOV 配成实况；同名 JPG 保留为独立普通照片，不隐藏用户文件；信息面板列出。</div></div>
        <div class="wf-box dash" style="flex:1;padding:9px 10px"><b style="color:var(--ink)">未配对 MOV</b><div class="muted" style="margin-top:4px;line-height:1.55">显示为普通视频；不提示错误；跨文件夹不配对。</div></div>
      </div>
      <div class="wf-box" style="padding:9px 10px"><b>HEVC 代理准备中</b><div class="muted" style="margin-top:4px;line-height:1.55">胶囊变为「正在准备实况…」+ 不确定进度细线；完成后自动开始播放；失败退回主图并 Toast。</div></div>
      <div class="wf-box dash" style="padding:9px 10px;color:var(--muted);line-height:1.55">Android Motion Photo：V1 不识别（V1.1）；jpg 内嵌 MP4 在 V1 按普通照片显示。</div>
    </div>
  </div>
  ${C(1, 612, 50)}${C(2, 1248, 220)}${C(3, 16, 500)}${C(4, 640, 500)}`;
  return boardShell({
    id: "w05", no: "W05", title: "实况照片：状态与交互", en: "Live Photo States", html,
    legend: [
      "网格内悬停静音循环预览（约 0.4s 启动、移开即停，仅加载当前项）；可在设置关闭。",
      "查看器静止态：主图 + 左下角实况徽标；配对的 MOV 不单独占格子，信息面板可「显示实况片段」；最大化（W13）时保留播放并隐藏面板。",
      "查看器播放态：叠加在主图原位（带声音），环形进度 + 声波 + Space 停止；播完自动回主图。",
      "配对与边界：同文件夹同名唯一候选直接配对；多候选取 mtime 最近；HEIC 优先，同名 JPG 保留为独立照片；未配对 MOV 与 Motion Photo 的边界如上。",
    ],
  });
}

/* ===================== 06 video states ===================== */
function boardVideo() {
  const html = `
  <div class="mini" style="left:24px;top:22px;width:608px;height:366px">
    <div class="mini-head">A · 播放中 · 控件显示<span class="tag">鼠标移动 / 按键触发</span></div>
    <div class="mini-body">
      <div class="wf-tile" style="height:206px;border-radius:12px">
        <div class="ph"></div>
        <span class="wf-badge live" style="left:10px;top:10px;bottom:auto;background:var(--panel)">✓ HEVC 源 → 兼容播放</span>
        <span class="wf-badge" style="right:10px;left:auto;top:10px;bottom:auto">4K · 60 fps</span>
        <div style="position:absolute;left:10px;right:10px;bottom:10px;z-index:4;padding:8px 12px;border:1.5px solid var(--ink);border-radius:14px;background:var(--panel)">
          <div style="display:flex;align-items:center;gap:8px;font:400 7.5px var(--mono)">
            <span>01:12</span>
            <div style="flex:1;position:relative;height:14px;display:flex;align-items:center">
              <div style="height:4px;width:100%;border:1px solid var(--line-soft);border-radius:99px;background:var(--fill-2)"></div>
              <div style="position:absolute;left:0;top:5px;height:4px;width:46%;background:var(--ink);border-radius:99px"></div>
              <div style="position:absolute;left:46%;top:2px;width:10px;height:10px;border:1.5px solid var(--ink);border-radius:50%;background:var(--panel)"></div>
              <div style="position:absolute;left:42%;top:-20px;padding:2px 6px;border:1px solid var(--line);border-radius:4px;background:var(--panel);font-size:7px">01:24</div>
            </div>
            <span>03:45</span>
          </div>
          <div style="display:flex;align-items:center;gap:10px;margin-top:7px">
            <span style="width:34px;height:34px;display:grid;place-items:center;border:1.5px solid var(--ink);border-radius:50%;background:var(--ink);color:var(--screen);font-size:11px">⏸</span>
            <span class="kbd">J -5</span><span class="kbd">L +5</span>
            <span style="flex:1"></span>
            <span class="mono" style="font-size:9px">🔉 ━━━○━</span>
            <span class="kbd">1.0×</span><span class="kbd">PIP</span><span class="kbd">⛶</span>
          </div>
        </div>
      </div>
      <div class="wf-box dash" style="margin-top:8px;padding:8px 10px;font-size:9px;color:var(--muted);line-height:1.55">控制条：播放/暂停 · 时间 · 进度条（缓冲/已播/悬停时间气泡）· 总时长 · 音量 · 倍速 0.5–2× · 画中画 · 全屏。底部固定，不遮胶片带。</div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:22px;width:608px;height:366px">
    <div class="mini-head">B · 播放中 · 控件自动隐藏 / 暂停<span class="tag">静止 2.5s</span></div>
    <div class="mini-body">
      <div style="display:flex;gap:10px;height:100%">
        <div class="wf-tile" style="flex:1;height:100%"><div class="ph"></div><span class="wf-badge" style="left:10px;top:10px;bottom:auto">播放中 · 鼠标静止 2.5s</span><div style="position:absolute;right:10px;bottom:10px;font:400 8px var(--mono);color:var(--ink-2)">无控件 · 隐藏光标</div></div>
        <div class="wf-tile" style="flex:1;height:100%"><div class="ph"></div><span style="position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);width:44px;height:44px;display:grid;place-items:center;border:2px solid var(--ink);border-radius:50%;background:var(--panel);font-size:15px">▶</span><span class="wf-badge" style="left:10px;top:10px;bottom:auto">暂停 · 中央播放键</span><div style="position:absolute;left:10px;right:10px;bottom:10px;height:34px;border:1.5px solid var(--ink);border-radius:10px;background:var(--panel);display:flex;align-items:center;justify-content:center;font:400 8px var(--mono);color:var(--muted)">控制条常驻</div></div>
      </div>
      <div class="wf-box dash" style="margin-top:8px;padding:8px 10px;font-size:9px;color:var(--muted);line-height:1.55">单击画面播放/暂停；双击切换窗口全屏；暂停时控件与鼠标始终可见；移动鼠标或任意按键立即恢复控件。</div>
    </div>
  </div>

  <div class="mini" style="left:24px;top:406px;width:608px;height:370px">
    <div class="mini-head">C · 代理准备中 / 缓存命中<span class="tag">HEVC · 4K · 10-bit</span></div>
    <div class="mini-body" style="display:flex;flex-direction:column;gap:8px">
      <div class="wf-tile" style="flex:1">
        <div class="ph hatch"></div>
        <div style="position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);width:280px;padding:14px 16px;border:1.5px solid var(--ink);border-radius:12px;background:var(--panel);text-align:center">
          <div style="font-weight:700;font-size:11px">正在准备播放…</div>
          <div class="muted" style="margin-top:5px;font-size:8.5px;line-height:1.5">首次播放会生成兼容版本，之后将直接播放</div>
          <div style="height:5px;margin-top:9px;border:1px solid var(--ink);border-radius:99px;overflow:hidden"><div style="height:100%;width:38%;background:var(--ink)"></div></div>
          <div class="mono muted" style="margin-top:6px;font-size:7.5px">38% · 取消</div>
        </div>
      </div>
      <div style="display:flex;gap:8px;font-size:9px">
        <div class="wf-box" style="flex:1;padding:8px 10px"><b>触发规则（M0 标定）</b><div class="muted" style="margin-top:3px;line-height:1.5">重负载/不兼容格式生成 1080p 代理并缓存；路径+mtime+size 绑定失效；设置可关。</div></div>
        <div class="wf-box" style="flex:1;padding:8px 10px"><b>已就绪</b><div class="muted" style="margin-top:3px;line-height:1.5">顶栏显示「✓ 兼容代理已就绪」；再次打开直接播放，不再准备。</div></div>
      </div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:406px;width:608px;height:370px">
    <div class="mini-head">D · 播放结束 / 错误 / 快捷键<span class="tag">自动连播默认关</span></div>
    <div class="mini-body" style="display:grid;grid-template-columns:1fr 1fr;gap:8px;font-size:9px">
      <div class="wf-box" style="padding:9px 10px"><b>播放到结尾</b><div style="height:66px;margin-top:6px;border:1.25px solid var(--line);border-radius:8px;display:grid;place-items:center" class="ph"><span style="position:relative;z-index:2;width:34px;height:34px;display:grid;place-items:center;border:1.5px solid var(--ink);border-radius:50%;background:var(--panel)">↻</span></div><div class="muted" style="margin-top:5px;line-height:1.5">停在最后一帧 + 重播按钮；自动播放下一个视频默认关闭，设置可开。</div></div>
      <div class="wf-box" style="padding:9px 10px;border-color:var(--red)"><b style="color:var(--red)">无法播放这个视频</b><div class="muted" style="margin-top:5px;line-height:1.5">可能是文件损坏或编码不受支持。</div><div style="display:flex;gap:6px;margin-top:8px"><span class="wf-tool" style="height:26px;font-size:8px">用系统播放器打开</span><span class="wf-tool" style="height:26px;font-size:8px">重试</span></div></div>
      <div class="wf-box" style="grid-column:1/-1;padding:9px 10px">
        <b>快捷键</b>
        <div style="display:flex;flex-wrap:wrap;gap:5px;margin-top:6px">${[["Space", "播放/暂停"], ["J / L", "∓5 秒"], [", / .", "逐帧"], ["M", "静音"], ["P", "画中画"], ["[ / ]", "倍速"], ["← →", "上/下一个媒体"], ["F11", "最大化 / 还原"]].map(([k, d]) => `<span class="wf-folder-chip" style="height:24px"><span class="kbd" style="height:16px">${k}</span>${d}</span>`).join("")}</div>
      </div>
    </div>
  </div>
  ${C(1, 612, 50)}${C(2, 1240, 50)}${C(3, 16, 420)}${C(4, 640, 420)}`;
  return boardShell({
    id: "w06", no: "W06", title: "视频播放器：状态与交互", en: "Video States", html,
    legend: [
      "播放中控件：点击画面暂停；进度条可点击/拖动，悬停时间气泡；音量/倍速/画中画/全屏；顶栏显示 HEVC 代理状态。",
      "控件自动隐藏：播放中鼠标静止 2.5 秒隐藏控件与光标，移动或按键恢复；暂停时控件与中央播放键常驻；双击画面 / F11 / ⛶ 进入单文件最大化（W13），画面 contain 不裁切。",
      "代理准备：重负载格式首次播放显示进度与取消；完成后自动播放并缓存，再次打开直接播放；不修改源文件。",
      "结尾/错误/快捷键：停在最后一帧 + 重播；自动连播默认关；错误提供系统播放器与重试；视频快捷键与全局 ←/→ 不冲突。",
    ],
  });
}

/* ===================== 07 mixed grid & filters ===================== */
function boardMusic() {
  const miniHead = (t, tag) => `<div class="mini-head">${t}<span class="tag">${tag}</span></div>`;
  const coverTile = (title, sub, flex = 1, badge = "♪ 音乐") => `<div class="wf-tile" style="flex:${flex} 1 0"><div class="ph wf-cover"></div><span class="wf-badge" style="top:6px;left:6px;bottom:auto;height:18px;padding:0 5px;font-size:7px">${badge}</span><div style="position:absolute;left:8px;right:8px;bottom:6px;z-index:4;font:400 7.5px/1.3 var(--mono);color:var(--ink)"><b style="display:block;font:600 9px/1.25 var(--sans);white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${title}</b><span style="display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${sub}</span></div></div>`;
  const html = `
  <div class="mini" style="left:24px;top:22px;width:608px;height:360px">
    ${miniHead("A · 全部：图片 / 视频 / 实况 / 音乐混在同一个网格", "默认形态")}
    <div class="mini-body" style="display:flex;flex-direction:column;gap:8px">
      <div style="display:flex;align-items:center;gap:5px">
        <span class="wf-pill on" style="height:24px">全部<i>320</i></span>
        <span class="wf-pill" style="height:24px">照片<i>240</i></span>
        <span class="wf-pill" style="height:24px">视频<i>36</i></span>
        <span class="wf-pill" style="height:24px">实况<i>24</i></span>
        <span class="wf-pill" style="height:24px">音乐<i>20</i></span>
        <span class="wf-tool" style="height:24px;margin-left:auto">⇅ 名称 A–Z</span>
      </div>
      <div style="display:flex;align-items:center;gap:6px">
        <span class="wf-folder-chip" style="height:24px"><span class="ic"></span>相机导出 ›</span>
        <span class="wf-folder-chip" style="height:24px"><span class="ic"></span>实况 ›</span>
        <span class="wf-folder-chip" style="height:24px"><span class="ic"></span>音乐 ›</span>
      </div>
      <div style="display:flex;gap:7px;height:132px">
        <div class="wf-tile" style="flex:1.5"><div class="ph"></div></div>
        <div class="wf-tile" style="flex:0.85"><div class="ph"></div><span class="wf-badge">▶ 00:42</span></div>
        <div class="wf-tile" style="flex:0.72"><div class="ph"></div><span class="wf-badge live">◎ 实况</span></div>
        ${coverTile("极光之后", "LUNE", 0.8)}
        <div class="wf-tile" style="flex:1.1"><div class="ph"></div></div>
      </div>
      <div class="wf-box dash" style="padding:8px 10px;font-size:9px;line-height:1.55">音乐卡片与其他媒体共用同一 justified 行；点击音乐封面 → 进入 Now Playing 并开始播放。网格里没有播放按钮、没有底部 Dock。</div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:22px;width:608px;height:360px">
    ${miniHead("B · 音乐筛选：仍是同一个网格，不是曲目表", "同一 justified 布局")}
    <div class="mini-body" style="display:flex;flex-direction:column;gap:8px">
      <div style="display:flex;align-items:center;gap:5px">
        <span class="wf-pill" style="height:24px">全部<i>320</i></span>
        <span class="wf-pill" style="height:24px">照片<i>240</i></span>
        <span class="wf-pill" style="height:24px">视频<i>36</i></span>
        <span class="wf-pill" style="height:24px">实况<i>24</i></span>
        <span class="wf-pill on" style="height:24px">音乐<i>20</i></span>
        <span class="wf-tool" style="height:24px;margin-left:auto">⇅ 名称 A–Z</span>
      </div>
      <div style="display:flex;gap:7px;height:128px">
        ${coverTile("极光之后", "LUNE", 1)}
        ${coverTile("夜航西飞", "陈婧霏", 1)}
        ${coverTile("云与海", "周深", 1)}
        ${coverTile("潮湿的房间", "陈逾", 1)}
        ${coverTile("逆光", "孙燕姿", 1)}
      </div>
      <div style="display:flex;gap:7px;height:78px">
        ${coverTile("软轨道", "木星电台", 1.3)}
        ${coverTile("霓虹脉冲", "KIRA", 1)}
        ${coverTile("琥珀色午后", "Mira Vale", 0.9)}
        ${coverTile("Oblivion", "Zephyr", 1.1)}
      </div>
      <div class="wf-box dash" style="padding:8px 10px;font-size:9px;line-height:1.55">只隐藏其它类型，行高 / 间距 / 排序规则不变；没有曲目表头、没有艺术家或专辑列，也没有「播放全部」列表工具条。</div>
    </div>
  </div>

  <div class="mini" style="left:24px;top:398px;width:608px;height:378px">
    ${miniHead("C · 其它类型筛选与空结果：都沿用同一网格", "筛选只过滤，不换形态")}
    <div class="mini-body" style="display:flex;flex-direction:column;gap:9px">
      <div style="display:flex;gap:8px">
        ${[["照片", "240", "photo"], ["视频", "36", "video"], ["实况", "24", "live"]].map(([n, c]) => `<div class="wf-box" style="flex:1;padding:9px 10px"><b style="font-size:10px">${n}筛选 <span class="mono muted" style="font-weight:400;font-size:8px">${c}</span></b><div style="display:flex;gap:4px;margin-top:7px">${Array.from({ length: 3 }).map(() => `<span style="flex:1;height:44px;border:1.25px solid var(--line-soft);border-radius:6px;background:var(--fill)"></span>`).join("")}</div><div class="muted" style="margin-top:6px;font-size:8px;line-height:1.4">同一 justified 网格，仅缩范围</div></div>`).join("")}
      </div>
      <div class="wf-box" style="padding:10px 11px">
        <b style="font-size:10px">当前筛选 / 搜索无结果</b>
        <div class="muted" style="margin-top:5px;font-size:9px;line-height:1.5">显示空态说明：例如「音乐筛选下没有媒体」或「没有找到“婚礼”相关内容」，提供「查看全部 / 清除筛选」按钮；子文件夹卡片仍保留（仅全部筛选显示）。</div>
      </div>
      <div class="wf-box dash" style="padding:9px 11px;font-size:9px;line-height:1.55;color:var(--ink-2)">排序仍是文件名 / 修改时间（可切换升降序）；筛选胶囊计数只在当前文件夹内统计，不扫描子文件夹。</div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:398px;width:608px;height:378px">
    ${miniHead("D · 音乐播放入口：只在独立 Now Playing 中", "浏览界面不做播放")}
    <div class="mini-body" style="display:flex;flex-direction:column;gap:9px">
      <div style="display:flex;align-items:center;gap:8px;font-size:9px">
        <div class="wf-box" style="flex:1;padding:9px 8px;text-align:center;border:1.5px solid var(--blue)"><b>音乐卡片（混排网格）</b><div class="muted" style="margin-top:3px;font-size:8px">单击 / Enter</div></div>
        <span class="mono" style="font-size:13px">→</span>
        <div class="wf-box" style="flex:1.1;padding:9px 8px;text-align:center"><b>Now Playing</b><div class="muted" style="margin-top:3px;font-size:8px">开始播放 · 队列 = 当前文件夹音乐</div></div>
        <span class="mono" style="font-size:13px">→</span>
        <div class="wf-box" style="flex:0.9;padding:9px 8px;text-align:center"><b>Esc / 返回</b><div class="muted" style="margin-top:3px;font-size:8px">回网格并停止播放</div></div>
      </div>
      <div class="wf-box" style="padding:9px 11px;font-size:9px;line-height:1.65">
        <b>浏览界面边界</b><br>
        • 网格、查看器、搜索、命令面板里都没有播放进度条或播放按钮。<br>
        • 没有底部 Dock、没有跨文件夹续播；退出 Now Playing 后不保留后台播放。<br>
        • 重启后不恢复曲目与进度；音量 / 静音 / 播放模式作为设置保留。
      </div>
      <div class="wf-box dash" style="padding:9px 11px;font-size:9px;line-height:1.6">
        <b>Now Playing 内</b><br>
        上一首 / 下一首只在该队列内移动；播完按播放模式（顺序 / 列表循环 / 单曲 / 随机）继续；队列不保存为播放列表。
      </div>
    </div>
  </div>
  ${C(1, 492, 146)}${C(2, 1002, 82)}${C(3, 610, 438)}${C(4, 1030, 470)}`;
  return boardShell({
    id: "w07", no: "W07", title: "混排网格与筛选规则", en: "Mixed Grid & Filters", html,
    legend: [
      "默认混排：图片、视频、实况、音乐都在同一个 justified 网格里；音乐以 1:1 封面卡片出现，不被拆到单独区域。",
      "筛选胶囊只过滤当前文件夹的网格（不递归子文件夹），不切换成曲目表或任何按类型的专用列表页；计数仅当前文件夹。",
      "筛选 / 搜索无结果给空态与「查看全部 / 清除」动作；子文件夹卡片只在「全部」下显示。",
      "音乐卡片单击或 Enter 进入独立 Now Playing 并开始播放；队列 = 当前文件夹全部音乐（按当前排序）。",
      "浏览界面不做音乐播放：无播放按钮、无常驻 Dock、退出 Now Playing 即停止；重启不恢复曲目与进度。",
    ],
  });
}

/* ===================== 08 now playing ===================== */
function boardNow() {
  const bars = [30, 52, 78, 44, 92, 58, 72, 38, 88, 54, 96, 66, 42, 82, 52, 28, 62, 38, 70, 46, 96, 64, 44, 78, 50, 32, 56, 40, 68, 44, 82, 48, 34, 60, 42, 72, 46, 28, 54, 40, 66, 44, 78, 48, 34, 58];
  const wave = bars.map((h, i) => `<i style="flex:1;display:block;border-radius:2px;height:${h}%;background:${i < 17 ? "var(--ink)" : "var(--line-soft)"}"></i>`).join("");
  const q = [
    ["01", "极光之后", "LUNE", "4:08", "cur"],
    ["02", "夜航西飞", "陈婧霏", "3:42", ""],
    ["03", "云与海", "周深", "4:08", ""],
    ["04", "潮湿的房间", "陈逾", "4:21", ""],
    ["05", "逆光", "孙燕姿", "4:54", ""],
  ].map(([n, t, a, d, c]) => `<div style="height:36px;margin:2px 0;padding:0 12px;display:grid;grid-template-columns:30px 1.2fr 1fr 46px;align-items:center;gap:8px;border:1.5px solid ${c ? "var(--blue)" : "transparent"};border-radius:9px;background:${c ? "#e6ecfa" : "transparent"};font-size:10px"><span class="mono muted" style="font-size:8.5px">${n}</span><b style="font-weight:600">${t}</b><span class="muted">${a}</span><span class="mono muted" style="text-align:right;font-size:8.5px">${d}</span></div>`).join("");
  const html = `
  ${topbar("正在播放")}
  <div style="position:absolute;left:0;right:0;top:70px;bottom:20px;padding:22px 36px 0;display:flex;flex-direction:column">
    <div style="height:326px;display:grid;grid-template-columns:300px 1fr;gap:42px;align-items:center;padding:0 14px 0 22px">
      <div style="position:relative;width:280px;height:280px">
        <div style="position:absolute;inset:-16px;border-radius:50%;border:2px dashed var(--line-soft)"></div>
        <div style="position:absolute;inset:0;border:2px solid var(--ink);border-radius:20px;overflow:hidden;background:repeating-linear-gradient(135deg,#d7d4ca 0 7px,#cfccc1 7px 14px);display:grid;place-items:center">
          <div style="text-align:center"><div style="font:700 32px/1 var(--mono);letter-spacing:.12em">LUNE</div><div class="mono muted" style="margin-top:8px;font-size:8px;letter-spacing:.2em">POLARIS / 2026</div></div>
        </div>
        <span class="wf-badge" style="left:20px;bottom:-13px">NOW PLAYING <b class="mono">01 / 20</b></span>
      </div>
      <div>
        <div class="mono" style="font-size:9px;color:var(--muted)">正在播放 · 来自专辑《极光之后》 · 第 1 首，共 20 首</div>
        <div style="margin-top:10px;font:700 46px/1.02 var(--sans);letter-spacing:-.05em">极光之后</div>
        <div style="margin-top:10px;font-size:14px;font-weight:600">LUNE <span style="font:italic 19px 'Cormorant Garamond',serif;color:var(--ink-2)">After the Aurora</span></div>
        <div style="display:flex;gap:6px;margin-top:12px">${["氛围电子", "Dream Pop", "2026"].map((x) => `<span class="wf-pill">${x}</span>`).join("")}<span class="wf-pill mono">FLAC · 24bit / 96kHz</span></div>
        <div style="margin-top:16px;width:100%;max-width:520px">
          <div style="display:flex;align-items:center;gap:8px;font:400 8.5px var(--mono)">
            <span>1:42</span>
            <div style="flex:1;height:22px;display:flex;align-items:stretch;gap:2px">${wave}</div>
            <span>4:08</span>
          </div>
          <div class="note" style="margin-top:2px;font-size:8px">进度 / 波形：可点击拖动跳转 · 已播 41%</div>
        </div>
        <div style="display:flex;gap:10px;align-items:center;margin-top:14px">
          <span class="wf-icon" style="width:34px;height:34px;border-radius:50%">⇄</span>
          <span class="wf-icon" style="width:38px;height:38px;border-radius:50%">⏮</span>
          <span style="width:48px;height:48px;display:grid;place-items:center;border:2px solid var(--ink);border-radius:50%;background:var(--ink);color:var(--screen);font-size:16px">⏸</span>
          <span class="wf-icon" style="width:38px;height:38px;border-radius:50%">⏭</span>
          <span class="wf-icon" style="width:34px;height:34px;border-radius:50%">↻</span>
          <span class="mono muted" style="margin-left:8px;font-size:9px">🔉</span>
          <span style="width:76px;height:6px;border:1px solid var(--line);border-radius:99px;display:inline-flex;align-items:center"><i style="display:block;height:100%;width:60%;background:var(--ink-2);border-radius:99px"></i></span>
          <span class="wf-icon" style="width:34px;height:34px;border-radius:50%">≡</span>
          <span class="wf-icon" style="width:34px;height:34px;border-radius:50%">⛶</span>
        </div>
      </div>
    </div>
    <div class="wf-panel" style="margin-top:12px;border-radius:18px;padding:12px 18px;flex:1;min-height:0">
      <div style="display:flex;align-items:center;gap:6px;padding-bottom:8px;border-bottom:1px solid var(--line-soft)">
        <span class="wf-pill on" style="height:26px">播放队列 <i>20</i></span>
        <span class="wf-pill" style="height:26px">歌曲信息</span>
        <span class="mono muted" style="margin-left:auto;font-size:8.5px">F11 最大化 · <span class="kbd">Esc 关闭并停止</span></span>
      </div>
      <div class="mono" style="margin:8px 6px 4px;font-size:8.5px;color:var(--muted)">▢ 来自 旅行 / 2024 秋 · 20 首 · 按当前排序</div>
      <div>${q}</div>
    </div>
  </div>
  ${C(1, 30, 250)}${C(2, 850, 160)}${C(3, 900, 305)}${C(4, 780, 385)}${C(5, 36, 540)}${C(6, 1210, 114)}`;
  return boardShell({
    id: "w08", no: "W08", title: "正在播放（Now Playing）", en: "Now Playing", html,
    legend: [
      "沉浸视图覆盖内容区（保留顶栏）：模糊封面背景 + 极光；左侧大封面与 NOW PLAYING 序号；右侧大字号曲名、艺术家与标签。",
      "曲目信息来自本地标签；点击音乐卡片（或 Enter）进入时从该曲开始播放。",
      "进度 / 波形可点击拖动跳转，显示当前时间与总时长；播放控制全部内置于本视图（⛶ / F11 最大化隐藏标题栏，W13），不再依赖底部常驻 Dock。",
      "传输控制：播放模式（顺序 / 列表循环 / 单曲循环 / 随机）、上一首、播放 / 暂停、下一首、音量；只在 Now Playing 内生效。",
      "队列面板：V1 不做歌词，仅「播放队列 / 歌曲信息」两个标签；当前项高亮；队列来源 = 当前文件夹全部音乐（按当前排序）。",
      "Esc 先退出最大化回普通 Now Playing，再按关闭并停止；退出后焦点回到触发音乐卡片；浏览网格与其它查看器不显示播放状态；重启不恢复曲目与进度。",
    ],
  });
}

/* ===================== 09 command palette & shortcuts ===================== */
function boardOverlays() {
  const sc = [
    ["全局", [["Ctrl O", "打开文件夹"], ["Ctrl Shift O", "打开文件"], ["Ctrl K", "命令面板"], ["Ctrl F", "聚焦搜索"], ["F5", "重新读取"], ["Alt ← → ↑", "后退 / 前进 / 上级"], ["1–5", "当前文件夹筛选"], ["?", "快捷键面板"], ["Ctrl ,", "设置"]]],
    ["浏览", [["Tab / Shift Tab", "移动焦点"], ["Enter / Space", "打开聚焦项（进入查看器或 Now Playing）"], ["F11", "进入 / 退出沉浸浏览"], ["Esc", "退出沉浸浏览"]]],
    ["查看器", [["Esc", "关闭查看器"], ["← → / Home End", "上/下一个 · 首尾"], ["I", "信息面板"], ["S", "幻灯片"], ["F11", "最大化 / 还原"], ["R / Shift R", "旋转 90°"], ["0 / 1 / 双击", "适应 / 100% / 切换"]]],
    ["视频", [["Space", "播放/暂停"], ["J / L", "后退 / 前进 5s"], [", / .", "逐帧"], ["M / P", "静音 / 画中画"], ["[ / ]", "倍速 0.5–2×"]]],
    ["音乐 · Now Playing", [["Space", "播放 / 暂停"], ["Ctrl Shift ← →", "上一首 / 下一首"], ["Ctrl Shift M", "静音"], ["F11", "最大化 / 还原"], ["Esc", "退出最大化 / 关闭并停止"]]],
    ["幻灯片", [["Space", "暂停/继续"], ["← →", "手动切换"], ["Esc", "退出幻灯片"]]],
  ];
  const shortcutGroup = ([g, items]) => `<div style="margin-bottom:9px"><div class="wf-label" style="margin-bottom:4px">${g}</div>${items.map(([k, d]) => `<div style="height:22px;display:flex;align-items:center;justify-content:space-between;gap:8px;border-bottom:1px solid #edeae2;font-size:9px"><span style="color:var(--ink-2)">${d}</span><span class="kbd">${k}</span></div>`).join("")}</div>`;
  const shortcuts = `<div style="display:grid;grid-template-columns:1fr 1fr;gap:0 20px;align-items:start"><div>${sc.slice(0, 3).map(shortcutGroup).join("")}</div><div>${sc.slice(3).map(shortcutGroup).join("")}</div></div>`;
  const html = `
  <div class="dim"></div>
  <div style="position:absolute;inset:0;opacity:.35;filter:grayscale(1)">
    ${topbar("2024 秋")}${sidebar({ compact: false })}
  </div>
  <div class="overlay" style="left:24px;top:54px;width:608px;height:700px">
    <div class="input-row"><span class="mono">⌕</span><span class="cur"></span><span>输入操作或文件名…</span><span class="kbd" style="margin-left:auto">Ctrl K</span></div>
    <div style="padding:7px 0 4px">
      <div class="ov-group">操作</div>
      <div class="ov-item sel"><span class="mono">▢</span>打开文件夹…<span class="r kbd">Ctrl O</span></div>
      <div class="ov-item"><span class="mono">▣</span>打开文件…<span class="r kbd">Ctrl Shift O</span></div>
      <div class="ov-item"><span class="mono">↥</span>打开上级文件夹<span class="r kbd">Alt ↑</span></div>
      <div class="ov-item"><span class="mono">↻</span>重新读取当前文件夹<span class="r kbd">F5</span></div>
      <div class="ov-item"><span class="mono">▷</span>开始幻灯片<span class="r kbd">S</span></div>
      <div class="ov-group">筛选当前文件夹</div>
      <div class="ov-item"><span class="mono">▣</span>照片<span class="r">240</span></div>
      <div class="ov-item"><span class="mono">◎</span>实况<span class="r">24</span></div>
      <div class="ov-item"><span class="mono">♪</span>音乐<span class="r">20</span></div>
      <div class="ov-group">文件</div>
      <div class="ov-item"><span class="th ph"></span><span>IMG_4821.HEIC</span><span class="r">4032 × 3024 · 4.2 MB</span></div>
      <div class="ov-item"><span class="th ph"></span><span>clip_0248.MOV</span><span class="r">00:42 · 4K HEVC</span></div>
      <div class="ov-group">更多操作</div>
      <div class="ov-item"><span class="mono">⛶</span>沉浸浏览<span class="r kbd">F11</span></div>
      <div class="ov-item"><span class="mono">⚙</span>设置…<span class="r kbd">Ctrl ,</span></div>
      <div class="ov-item"><span class="mono">?</span>键盘快捷键<span class="r kbd">?</span></div>
      <div class="ov-item"><span class="mono">⌫</span>清理缓存…<span class="r">仅应用缓存</span></div>
      <div class="ov-item" style="opacity:.5"><span class="mono">♡</span>收藏 / 删除 / 重命名<span class="r">V1 不提供</span></div>
    </div>
    <div style="position:absolute;left:0;right:0;bottom:0;height:34px;padding:0 14px;display:flex;align-items:center;gap:12px;border-top:1.5px solid var(--line);font-size:8.5px;color:var(--muted)"><span class="kbd">↑ ↓</span>选择 <span class="kbd">Enter</span>打开 <span class="kbd">Esc</span>关闭<span class="mono" style="margin-left:auto;font-size:8px">X-MEDIA COMMAND PALETTE</span></div>
  </div>
  <div class="overlay" style="left:660px;top:54px;width:596px;height:690px;display:flex;flex-direction:column">
    <div style="height:46px;padding:0 16px;display:flex;align-items:center;border-bottom:1.5px solid var(--line);font:700 12px var(--sans)">键盘快捷键 <span class="mono muted" style="margin-left:auto;font-size:8px">? 打开 · Esc 关闭</span></div>
    <div style="flex:1;padding:10px 14px;overflow:hidden">${shortcuts}</div>
  </div>
  ${C(1, 8, 112)}${C(2, 640, 350)}${C(3, 1215, 480)}${C(4, 630, 730)}${C(5, 12, 730)}`;
  return boardShell({
    id: "w09", no: "W09", title: "命令面板与快捷键面板", en: "Command Palette & Shortcuts", html,
    legend: [
      "Ctrl K 打开命令面板：输入即时过滤；三组 = 操作 / 筛选当前文件夹 / 文件；↑↓ 选择、Enter 执行、Esc 关闭；背景压暗。",
      "操作项覆盖全部主流程：打开文件夹、打开文件、打开上级、重新读取、幻灯片、沉浸浏览、设置、快捷键、清理缓存；不含收藏/主题切换。",
      "筛选项只作用于当前文件夹；文件结果带缩略图、类型与大小；搜索范围仅当前文件夹。",
      "快捷键面板由 ? 或命令面板打开，分组：全局 / 浏览 / 查看器 / 视频 / 音乐（Now Playing）/ 幻灯片；无「收藏」快捷键，新增 Alt↑ 与数字 1–5 筛选。",
      "所有浮层为模态玻璃面板，焦点陷阱 + Esc 关闭后焦点归还原触发元素；键帽样式统一。",
    ],
  });
}

/* ===================== 10 settings & feedback ===================== */
function boardSettings() {
  const row = ([t, d, on, kind]) => `<div class="wf-row-item"><div class="t"><b>${t}</b><span>${d}</span></div>${kind === "toggle" ? `<span class="wf-toggle ${on ? "" : "off"}"></span>` : kind === "seg" ? `<span class="seg"><span class="on">3s</span><span>5s</span><span>8s</span></span>` : `<span class="wf-select">切换媒体 ▾</span>`}</div>`;
  const groupLabel = (t) => `<div class="wf-label" style="margin:10px 0 3px">${t}</div>`;
  const browse = [
    ["恢复上次会话", "启动时回到上次文件夹、筛选、排序、滚动位置", true, "toggle"],
    ["悬停静音预览实况", "网格悬停 0.4s 后静音循环预览", true, "toggle"],
  ];
  const playback = [
    ["滚轮行为", "查看器内滚轮切换媒体，Ctrl+滚轮缩放", false, "select"],
    ["自动播放下一个视频", "仅当前筛选视频内连播；默认关闭", false, "toggle"],
    ["幻灯片间隔", "3 / 5 / 8 秒", false, "seg"],
  ];
  const html = `
  <div class="dim"></div>
  <div style="position:absolute;inset:0;opacity:.35;filter:grayscale(1)">${topbar("文件夹")}${sidebar()}</div>
  <div class="overlay" style="left:24px;top:44px;width:704px;height:656px;display:flex;flex-direction:column">
    <div style="height:48px;padding:0 18px;display:flex;align-items:center;border-bottom:1.5px solid var(--line)"><b style="font-size:13px">设置</b><span class="mono" style="margin-left:auto">×</span></div>
    <div style="flex:1;display:flex;min-height:0">
      <div style="width:138px;padding:14px 10px;border-right:1.5px solid var(--line);display:flex;flex-direction:column;gap:3px;font-size:10px">
        ${["浏览", "播放", "语言", "缓存", "关于"].map((x, i) => `<div style="height:32px;padding:0 10px;display:flex;align-items:center;border:1.5px solid ${i === 0 ? "var(--ink)" : "transparent"};border-radius:8px;background:${i === 0 ? "var(--fill-2)" : "transparent"};font-weight:${i === 0 ? 700 : 400}">${x}</div>`).join("")}
      </div>
      <div style="flex:1;padding:10px 18px;overflow:hidden">
        ${groupLabel("浏览")}
        ${browse.map(row).join("")}
        ${groupLabel("播放")}
        ${playback.map(row).join("")}
        ${groupLabel("语言")}
        <div class="wf-row-item"><div class="t"><b>界面语言</b><span>跟随系统 / 简体中文 / English，切换即时生效</span></div><span class="seg"><span class="on">跟随系统</span><span>中文</span><span>EN</span></span></div>
        ${groupLabel("缓存")}
        <div class="wf-row-item"><div class="t"><b>缩略图 128 MB / 1 GB · 代理 640 MB / 2 GB</b><span>LRU 自动淘汰；仅应用数据目录，不影响源文件夹</span></div><span class="wf-tool" style="height:28px">清理缓存</span></div>
        ${groupLabel("关于")}
        <div class="wf-row-item"><div class="t"><b>X Media v0.1.0 · Aurora Glass</b><span>FFmpeg sidecar 许可与源码获取说明 · 零网络请求</span></div><span class="wf-tool" style="height:28px">许可</span></div>
      </div>
    </div>
    <div style="height:38px;padding:0 18px;display:flex;align-items:center;border-top:1.5px solid var(--line);font-size:9px;color:var(--muted)">所有更改即时保存到本机 · 无云同步 · 无网络请求<span class="mono" style="margin-left:auto;font-size:8px">X-MEDIA / SETTINGS</span></div>
  </div>
  <div style="position:absolute;left:750px;top:44px;width:506px;display:flex;flex-direction:column;gap:10px">
    <div>
      <div class="wf-label" style="margin-bottom:5px">反馈 · Toast</div>
      <div class="wf-box" style="height:38px;border-radius:999px;display:flex;align-items:center;justify-content:center;gap:8px;font-size:9.5px">✓ 已打开第一个文件所在的文件夹</div>
      <div class="wf-box" style="height:38px;margin-top:6px;border-radius:999px;display:flex;align-items:center;justify-content:center;font-size:9.5px">路径已复制</div>
      <div class="note" style="margin-top:5px">底部居中；2.2 秒；同时仅 1 条；不遮挡网格操作。</div>
    </div>
    <div>
      <div class="wf-label" style="margin-bottom:5px">空 / 错误态面板</div>
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
        <div class="wf-box dash" style="padding:10px;min-height:92px;text-align:center;display:flex;flex-direction:column;justify-content:center;gap:5px"><b style="font-size:10px">这个文件夹里还没有媒体</b><span class="muted" style="font-size:8.5px">保留子文件夹卡片 · Alt ↑ 返回上级</span></div>
        <div class="wf-box dash" style="padding:10px;min-height:92px;text-align:center;display:flex;flex-direction:column;justify-content:center;gap:5px"><b style="font-size:10px">没有找到“婚礼”相关内容</b><span class="wf-tool" style="height:24px;margin:0 auto;font-size:8px">清除搜索</span></div>
        <div class="wf-box" style="padding:10px;border-color:var(--red);min-height:86px"><b style="font-size:10px;color:var(--red)">文件夹已不存在或无法访问</b><div class="muted" style="margin-top:4px;font-size:8.5px">原因 + 「重新选择文件夹」</div></div>
        <div class="wf-box" style="padding:10px;min-height:86px"><b style="font-size:10px">无法播放这个视频</b><div class="muted" style="margin-top:4px;font-size:8.5px">原因 + 「用系统播放器打开」「重试」</div></div>
      </div>
    </div>
    <div>
      <div class="wf-label" style="margin-bottom:5px">布局规则（设置对话框）</div>
      <div class="wf-box dash" style="padding:10px 12px;font-size:9px;line-height:1.7;color:var(--ink-2)">720px 宽 / 最大 80vh / 圆角 20 · 左侧 160px 分组 · 行高 52px（左标签+说明，右控件）· 开关/分段/下拉/按钮 · Esc 与关闭按钮均可关闭，焦点归还触发按钮。</div>
    </div>
    <div>
      <div class="wf-label" style="margin-bottom:5px">可访问性与 V1 边界</div>
      <div class="wf-box" style="padding:10px 12px;font-size:9px;line-height:1.75;color:var(--ink-2)">• 全键盘可达，3px 蓝色焦点环；图片有替代文本，图标按钮有名称与 Tooltip。<br>• 尊重系统「减少动态效果」；正文对比度 ≥ 7:1，辅助文字 ≥ 4.5:1。<br>• V1 不做：歌词、收藏/播放列表、RAW / SVG / Android Motion Photo、字幕、多主题、托盘。</div>
    </div>
  </div>
  ${C(1, 12, 66)}${C(2, 738, 276)}${C(3, 738, 500)}${C(4, 736, 108)}`;
  return boardShell({
    id: "w10", no: "W10", title: "设置面板与反馈 / 异常态", en: "Settings & Feedback", html,
    legend: [
      "设置模态：左侧分组 浏览 / 播放 / 语言 / 缓存 / 关于；右侧行式控件；所有设置项即时保存并附一行说明；Esc 与关闭按钮均可退出。",
      "恢复上次会话只保存文件夹/筛选/排序/滚动，不保存播放曲目与进度；悬停预览实况开关仅影响网格。",
      "语言切换即时生效（简体中文 / English / 跟随系统）；缓存显示 FIFO/LRU 占用与清理按钮，仅清理应用缓存，不触碰源文件。",
      "Toast 规则与空/错误态：每类状态都给原因 + 下一步可执行动作；危险操作不存在（无删除/重命名/收藏）。",
    ],
  });
}

/* ===================== 11 responsive ===================== */
function boardResponsive() {
  const miniFrame = (label, w, h, side, cols, note) => {
    const tiles = [];
    for (let i = 0; i < cols * 2; i++) tiles.push(`<div class="wf-tile" style="height:${Math.round(h * 0.17)}px"><div class="ph"></div></div>`);
    return `<div style="display:flex;flex-direction:column;gap:7px">
      <div class="mini-head" style="border:1.5px solid var(--line);border-radius:10px;height:30px">${label}<span class="tag">${w}×${h}px</span></div>
      <div style="position:relative;width:${w}px;height:${h}px;border:1.5px solid var(--line);border-radius:12px;overflow:hidden;background:var(--screen)">
        <div style="position:absolute;left:0;right:0;top:0;height:34px;border-bottom:1.5px solid var(--line);background:var(--fill-2);display:flex;align-items:center;gap:8px;padding:0 10px;font:700 8px var(--mono)">X X–MEDIA <span class="muted" style="font-weight:400">/ folder</span><span style="margin-left:auto">⌕ ${w > 380 ? "搜索当前文件夹" : "搜索"}</span><span>— □ ×</span></div>
        <div style="position:absolute;left:0;top:34px;bottom:0;width:${side}px;border-right:${side > 50 ? "1.5px solid var(--line)" : "0"};background:${side > 50 ? "var(--fill-2)" : "transparent"};display:flex;flex-direction:column;align-items:${side > 50 ? "stretch" : "center"};gap:4px;padding:${side > 50 ? "8px" : "8px 4px"};font-size:8px">
          ${side > 50 ? `<div class="wf-frow active" style="height:24px;padding:0 6px;font-size:8px"><span class="ic" style="width:10px;height:10px"></span>2024 秋<span class="n">320</span></div><div class="wf-frow child" style="height:22px;padding-left:16px;font-size:7.5px"><span class="ic" style="width:9px;height:9px"></span>相机导出</div><div class="wf-frow child" style="height:22px;padding-left:16px;font-size:7.5px"><span class="ic" style="width:9px;height:9px"></span>实况</div><div class="wf-frow child" style="height:22px;padding-left:16px;font-size:7.5px"><span class="ic" style="width:9px;height:9px"></span>音乐</div>` : `${Array.from({ length: 5 }).map((_, i) => `<span class="wf-icon" style="width:24px;height:24px;font-size:8px">${i === 0 ? "▢" : "·"}</span>`).join("")}<span style="margin-top:auto;font-size:14px">⚙</span>`}
        </div>
        <div style="position:absolute;left:${side + 10}px;top:44px;right:10px;bottom:10px">
          <div style="height:20px;display:flex;align-items:flex-end;font:700 ${w > 380 ? 17 : 12}px var(--sans);letter-spacing:-.03em">旅行 / 2024 秋</div>
          <div style="display:flex;gap:4px;margin-top:8px">${["全部", "照片", "视频", "实况", "音乐"].map((x, i) => `<span class="wf-pill ${i === 0 ? "on" : ""}" style="height:18px;padding:0 5px;font-size:6.5px">${x}</span>`).join("")}</div>
          <div style="display:flex;gap:4px;margin-top:7px">${Array.from({ length: 5 }).map(() => `<span class="wf-folder-chip" style="height:16px;padding:0 4px;font-size:6.5px"><span class="ic" style="width:8px;height:8px"></span>文件夹 ›</span>`).join("")}</div>
          <div style="margin-top:7px;display:grid;grid-template-columns:repeat(${cols},1fr);gap:4px">${tiles.join("")}</div>
        </div>
      </div>
      <div class="note" style="font-size:8.5px">${note}</div>
    </div>`;
  };
  const html = `
  <div style="position:absolute;left:26px;top:26px;display:flex;gap:20px;align-items:flex-start">
    ${miniFrame("Compact · 960×620", 356, 200, 42, 3, "侧栏 64 图标轨（无文字、无计数）· 工具栏筛选可横向滚动")}
    ${miniFrame("Medium · 1280×800", 414, 234, 116, 4, "侧栏 236 · justified 4–5 列 / 行高约 150px")}
    ${miniFrame("Wide · 1600×900+", 306, 220, 90, 5, "侧栏 236 固定 · 更多列；行高目标不变")}
  </div>
  <div style="position:absolute;left:26px;right:26px;top:346px;display:flex;gap:16px;align-items:flex-start">
    <div style="width:430px">
      <div class="mini-head" style="border:1.5px solid var(--line);border-radius:10px;height:30px;padding:0 10px;font-size:8.5px">查看器 · ≥1024<span class="tag">侧栏隐藏 · 信息面板覆盖右侧</span></div>
      <div style="position:relative;height:166px;margin-top:6px;border:1.5px solid var(--line);border-radius:10px;overflow:hidden;background:var(--screen)">
        <div style="height:22px;border-bottom:1.5px solid var(--line);background:var(--fill-2);display:flex;align-items:center;padding:0 8px;font:700 7px var(--mono)">X X–MEDIA / 照片</div>
        <div style="height:20px;border-bottom:1.5px solid var(--line);display:flex;align-items:center;padding:0 8px;gap:6px;font:400 6.5px var(--mono);color:var(--muted)">‹ <span>IMG_4821.HEIC</span><span style="margin-left:auto">ⓘ ⟳ ▷ ⛶ ⋯</span></div>
        <div style="position:absolute;left:20px;right:142px;top:58px;height:70px;border:1.5px solid var(--line);border-radius:6px;background:var(--fill)"><div class="ph" style="position:absolute;inset:0;border-radius:5px"></div></div>
        <div style="position:absolute;right:0;top:42px;bottom:0;width:118px;border-left:1.5px solid var(--line);background:var(--fill-2);padding:8px;font-size:6.5px;color:var(--muted);line-height:1.6"><b style="color:var(--ink);font-size:7.5px">信息</b><br>拍摄<br>文件<br>位置<br><br>▢ 在资源管理器中显示</div>
        <div style="position:absolute;left:0;right:0;bottom:0;height:26px;border-top:1.5px solid var(--line);background:var(--fill-2);display:flex;align-items:center;gap:4px;padding:0 8px">${Array.from({ length: 10 }).map((_, i) => `<span style="width:${i === 3 ? 28 : 18}px;height:14px;border:1px solid ${i === 3 ? "var(--blue)" : "var(--line-soft)"};border-radius:3px;background:var(--fill)"></span>`).join("")}</div>
      </div>
      <div class="note" style="margin-top:5px;font-size:8px">工具条显示文件名 / 序号 / 操作；舞台 contain；信息面板覆盖不挤压图片。</div>
    </div>
    <div style="width:312px">
      <div class="mini-head" style="border:1.5px solid var(--line);border-radius:10px;height:30px;padding:0 10px;font-size:8.5px">查看器 · &lt;1024<span class="tag">面板铺满右侧</span></div>
      <div style="position:relative;height:166px;margin-top:6px;border:1.5px solid var(--line);border-radius:10px;overflow:hidden;background:var(--screen)">
        <div style="height:22px;border-bottom:1.5px solid var(--line);background:var(--fill-2);display:flex;align-items:center;padding:0 8px;font:700 7px var(--mono)">X X–MEDIA / 照片</div>
        <div style="height:20px;border-bottom:1.5px solid var(--line);display:flex;align-items:center;padding:0 8px;font:400 6.5px var(--mono);color:var(--muted)">‹ IMG_4821.HEIC <span style="margin-left:auto">ⓘ</span></div>
        <div style="position:absolute;left:18px;right:18px;top:58px;height:74px;border:1.5px solid var(--line);border-radius:6px;background:var(--fill)"><div class="ph" style="position:absolute;inset:0;border-radius:5px"></div></div>
        <div style="position:absolute;right:0;top:42px;bottom:0;width:150px;border-left:1.5px solid var(--ink);background:var(--fill-2);padding:8px;font-size:6.5px;color:var(--muted);line-height:1.6;box-shadow:-4px 0 0 rgba(29,35,41,.08)"><b style="color:var(--ink);font-size:7.5px">信息 · 覆盖层</b><br>占宽 150px / 约 48%<br>背景压暗 40%<br>Esc / I 关闭</div>
      </div>
      <div class="note" style="margin-top:5px;font-size:8px">保持胶片带可达；面板内滚动；按钮触达 ≥ 32px。</div>
    </div>
    <div style="width:330px">
      <div class="mini-head" style="border:1.5px solid var(--line);border-radius:10px;height:30px;padding:0 10px;font-size:8.5px">Now Playing · 紧凑<span class="tag">上下堆叠</span></div>
      <div style="position:relative;height:166px;margin-top:6px;border:1.5px solid var(--line);border-radius:10px;overflow:hidden;background:var(--screen)">
        <div style="height:22px;border-bottom:1.5px solid var(--line);background:var(--fill-2);display:flex;align-items:center;padding:0 8px;font:700 7px var(--mono)">X X–MEDIA / 正在播放</div>
        <div style="position:absolute;left:10px;top:30px;width:56px;height:56px;border:1.5px solid var(--ink);border-radius:8px;background:repeating-linear-gradient(135deg,#d7d4ca 0 5px,#cfccc1 5px 10px);display:grid;place-items:center;font:700 6.5px var(--mono)">LUNE</div>
        <div style="position:absolute;left:76px;top:32px;right:10px;font-size:6.5px;color:var(--muted);line-height:1.55"><b style="display:block;font-size:11px;color:var(--ink);margin-bottom:2px">极光之后</b>LUNE · After the Aurora<br><span style="display:inline-block;margin-top:3px;padding:1px 4px;border:1px solid var(--line-soft);border-radius:4px">FLAC 24bit</span></div>
        <div style="position:absolute;left:10px;right:10px;bottom:30px;height:40px;border:1.5px solid var(--line);border-radius:7px;padding:4px 6px;font-size:6px;color:var(--muted);line-height:1.65"><b style="color:var(--ink)">播放队列 · 来自 2024 秋</b><br>01 极光之后 / LUNE ··· 4:08</div>
        <div style="position:absolute;left:0;right:0;bottom:0;height:28px;border-top:1.5px solid var(--line);background:var(--fill-2);display:flex;align-items:center;gap:7px;padding:0 10px;font-size:7px"><span>▶</span><span style="flex:1;height:3px;background:var(--line-soft);border-radius:99px"><i style="display:block;width:42%;height:100%;background:var(--ink);border-radius:99px"></i></span><span>1:42 / 4:08</span><span>≡</span></div>
      </div>
      <div class="note" style="margin-top:5px;font-size:8px">封面缩小居中、标题换行、队列与播放控制上下排列；控制条仅存在于 Now Playing 内。</div>
    </div>
  </div>
  <div style="position:absolute;left:26px;right:26px;bottom:56px;display:grid;grid-template-columns:1.1fr 0.9fr;gap:12px">
    <div class="wf-box" style="padding:12px 14px;font-size:9.5px;line-height:1.7">
      <b>布局断点</b><br>
      • 最小窗口 960×620；默认 1440×900；记住窗口位置尺寸并夹取到可见区域。<br>
      • &lt; 1180px：侧栏折叠为 64px 图标轨（Tooltip 显示名称）；页面工具分隔间距收紧。<br>
      • 查看器始终覆盖内容区：顶栏 70 + 工具条 50 + 胶片带 76；信息面板 300px 覆盖右侧；&lt; 1024px 时面板铺满右侧。<br>
      • Now Playing 两栏（封面 292 + 信息）在紧凑窗口改为上下堆叠；播放控制全部位于 Now Playing 内，无底部常驻 Dock。<br>
      • 窗口最大化：铺满工作区并记住 bounds / maximized；F11 进入沉浸浏览（隐藏顶栏/侧栏，网格全窗口，W12）。
    </div>
    <div class="wf-box" style="padding:12px 14px;font-size:9.5px;line-height:1.7">
      <b>组件复用</b><br>
      • 顶栏 · 侧栏文件夹树 · 玻璃面板 · 筛选胶囊 · 排序胶囊 · justified 网格 · 文件夹卡片 · 徽标 · 查看器工具条 · 信息面板 · 胶片带 · Now Playing · 沉浸 HUD · 命令面板 · 快捷键面板 · 设置 · 菜单 · Toast。<br>
      • 全应用共用：字体层级、圆角、描边、焦点环、缩放 HUD、键帽、动效时长。
    </div>
  </div>
  ${C(1, 12, 180)}${C(2, 412, 180)}${C(3, 900, 180)}${C(4, 420, 440)}${C(5, 1040, 440)}`;
  return boardShell({
    id: "w11", no: "W11", title: "响应式与布局规则", en: "Responsive Rules", html,
    legend: [
      "Compact（&lt;1180 实际宽度）：侧栏 64px 图标轨，只保留图标与 Tooltip；标题栏文件夹名省略。",
      "Medium（1180–1439）：侧栏 236px 完整文件夹树；网格 4–5 列自适应。",
      "Wide（≥1440）：侧栏 236 固定；行高目标不变，自动增加列数；不出现整体缩放。",
      "查看器 / Now Playing 在紧凑窗口切换为上下堆叠与覆盖式信息面板；播放控制仅位于 Now Playing 内；最大化与沉浸浏览规则见 W12。",
      "所有界面共用一套组件与语义；字体、颜色、圆角、焦点环与键帽统一定义在设计令牌中。",
    ],
  });
}

/* ===================== 12 immersive browse ===================== */
function boardImmersiveWF() {
  const tile = (flex, opts = {}) => {
    const cls = opts.hover ? " hover" : "";
    const ph = opts.cover ? "ph wf-cover" : "ph";
    const b = opts.badge ? `<span class="wf-badge ${opts.live ? "live" : ""}"${opts.top ? ' style="top:6px;left:6px;bottom:auto"' : ""}>${opts.badge}</span>` : "";
    const label = opts.label ? `<span class="name"><b>${opts.label[0]}</b>${opts.label[1] || ""}</span>` : "";
    return `<div class="wf-tile${cls}" style="flex:${flex} 1 0"><div class="${ph}"></div>${label}${b}</div>`;
  };
  const row = (h, items) => `<div style="display:flex;gap:6px;height:${h}px">${items.join("")}</div>`;
  const html = `
  <div class="mini" style="left:24px;top:22px;width:752px;height:752px">
    <div class="mini-head">A · 沉浸浏览（文件夹网格）<span class="tag">全窗口 · 隐藏标题栏 / 侧栏</span></div>
    <div class="mini-body" style="display:flex;flex-direction:column;gap:6px">
      ${row(134, [
        tile(1.5), tile(0.8), tile(1.5), tile(0.9, { cover: true, badge: "♪ 音乐", top: true }), tile(0.8, { badge: "◎ 实况", live: true }), tile(1.5, { badge: "▶ 00:42" }),
      ])}
      ${row(126, [
        tile(0.8), tile(0.75), tile(1.5), tile(1.4), tile(0.85, { cover: true, badge: "♪ 音乐", top: true }), tile(1.3), tile(1.1),
      ])}
      ${row(132, [
        tile(1.3), tile(0.8, { hover: true, label: ["IMG_4821.HEIC", ""] }), tile(1.0), tile(0.9, { cover: true, badge: "♪ 音乐", top: true }), tile(1.3), tile(0.8), tile(1.4),
      ])}
      ${row(128, [
        tile(0.85, { cover: true, badge: "♪ 音乐", top: true }), tile(1.5), tile(1.4), tile(0.85, { cover: true, badge: "♪ 音乐", top: true }), tile(1.4), tile(0.85, { cover: true, badge: "♪ 音乐", top: true }), tile(0.8),
      ])}
      ${row(130, [
        tile(1.5), tile(0.85, { cover: true, badge: "♪ 音乐", top: true }), tile(1.4), tile(1.0), tile(0.85, { cover: true, badge: "♪ 音乐", top: true }), tile(0.8), tile(1.2),
      ])}

      <div style="position:absolute;left:18px;right:18px;top:18px;z-index:6;display:flex;align-items:center;justify-content:space-between;gap:6px">
        <span style="height:28px;padding:0 9px;display:inline-flex;align-items:center;gap:6px;border:1.5px solid var(--line);border-radius:8px;background:var(--panel);font-size:8.5px"><b>X</b> 旅行 / 2024 秋 <span class="muted mono" style="font-size:7.5px">320 项</span></span>
        <span style="display:flex;gap:3px;padding:3px;border:1.5px solid var(--line);border-radius:999px;background:var(--panel)">
          ${["全部", "照片", "视频", "实况", "音乐"].map((x, i) => `<span class="wf-pill ${i === 0 ? "on" : ""}" style="height:20px;padding:0 6px;font-size:7px">${x}</span>`).join("")}
        </span>
        <span style="height:28px;padding:0 9px;display:inline-flex;align-items:center;border:1.5px solid var(--line);border-radius:8px;background:var(--panel);font:400 7.5px var(--mono)">Esc / F11 退出</span>
      </div>
      <div style="position:absolute;left:50%;bottom:16px;transform:translateX(-50%);z-index:6;height:26px;padding:0 11px;display:inline-flex;align-items:center;border:1.5px solid var(--line);border-radius:999px;background:var(--panel);font:400 7.5px var(--mono);color:var(--muted);white-space:nowrap">移动鼠标显示工具栏 · 静止 2.5s 隐藏 HUD 与光标</div>
    </div>
  </div>

  <div style="position:absolute;left:800px;top:22px;right:24px;display:flex;flex-direction:column;gap:10px">
    <div class="wf-box" style="height:224px;padding:10px 12px">
      <b style="font-size:10px">B · 窗口模式与最大化</b>
      <div style="display:flex;gap:7px;margin-top:8px">
        <div style="flex:1;padding:6px;border:1.25px solid var(--line-soft);border-radius:8px;background:var(--fill-2)">
          <div class="mono" style="font-size:7px;color:var(--muted);margin-bottom:4px">普通窗口</div>
          <div style="position:relative;height:58px;border:1.5px solid var(--line);border-radius:5px;background:var(--panel)">
            <div style="height:9px;border-bottom:1.25px solid var(--line);background:var(--fill)"></div>
            <div style="position:absolute;left:4px;top:14px;bottom:4px;width:16px;border:1px solid var(--line-soft);border-radius:3px;background:var(--fill)"></div>
            <div style="position:absolute;left:25px;right:4px;top:14px;bottom:4px;border:1px solid var(--line-soft);border-radius:3px;background:repeating-linear-gradient(0deg,transparent 0 6px,var(--fill-2) 6px 11px)"></div>
          </div>
          <div style="margin-top:5px;font-size:7.5px;line-height:1.45;color:var(--muted)">可缩放 ≥ 960×620<br>1440×900 默认</div>
        </div>
        <div style="flex:1;padding:6px;border:1.25px solid var(--line-soft);border-radius:8px;background:var(--fill-2)">
          <div class="mono" style="font-size:7px;color:var(--muted);margin-bottom:4px">最大化</div>
          <div style="position:relative;height:58px;border:1.5px solid var(--ink);border-radius:5px;background:var(--panel)">
            <div style="height:9px;border-bottom:1.25px solid var(--line);background:var(--fill)"></div>
            <div style="position:absolute;left:4px;top:14px;bottom:11px;width:16px;border:1px solid var(--line-soft);border-radius:3px;background:var(--fill)"></div>
            <div style="position:absolute;left:25px;right:4px;top:14px;bottom:11px;border:1px solid var(--line-soft);border-radius:3px;background:repeating-linear-gradient(0deg,transparent 0 6px,var(--fill-2) 6px 11px)"></div>
            <div style="position:absolute;left:0;right:0;bottom:0;height:8px;border-top:1.25px solid var(--line);background:var(--fill)"></div>
          </div>
          <div style="margin-top:5px;font-size:7.5px;line-height:1.45;color:var(--muted)">标题栏 □ / 双击<br>保留任务栏</div>
        </div>
        <div style="flex:1;padding:6px;border:1.25px solid var(--blue);border-radius:8px;background:#eef2fc">
          <div class="mono" style="font-size:7px;color:var(--blue);margin-bottom:4px">全屏 · 沉浸</div>
          <div style="position:relative;height:58px;border:1.5px solid var(--ink);border-radius:5px;overflow:hidden;background:var(--fill)">
            <div style="position:absolute;inset:0;background:repeating-linear-gradient(90deg,transparent 0 13px,var(--panel) 13px 15px),repeating-linear-gradient(0deg,transparent 0 16px,var(--panel) 16px 18px)"></div>
            <div style="position:absolute;left:3px;right:3px;top:3px;height:7px;border:1px solid var(--ink);border-radius:3px;background:var(--panel)"></div>
          </div>
          <div style="margin-top:5px;font-size:7.5px;line-height:1.45;color:var(--ink-2)">隐藏标题栏 / 侧栏<br>Esc 退出</div>
        </div>
      </div>
      <div class="note" style="margin-top:7px;font-size:8.5px;line-height:1.55">标题栏右侧保留 最小化 / 最大化 / 关闭；会话记住窗口 bounds 与 maximized 标志，还原时回到最大化前的尺寸与位置。</div>
    </div>

    <div class="wf-box" style="height:232px;padding:10px 12px;font-size:9px;line-height:1.65">
      <b style="font-size:10px">C · 沉浸浏览规则</b>
      <div style="margin-top:5px">
        • 入口：页面工具栏 ⛶ / F11 / 命令面板「沉浸浏览」。进入后隐藏标题栏、侧栏、页面标题与子文件夹卡片。<br>
        • 混排网格铺满窗口（外边距 12–14px、间距 7–8px）；仍是 justified 布局，保留 hover 信息、徽标与键盘焦点。<br>
        • 鼠标 / 键盘静止 2.5 秒：HUD、底部提示与光标自动隐藏；移动或任意按键立即恢复；不重置筛选、排序与滚动位置。<br>
        • 点击媒体 → 查看器；点击音乐封面 → Now Playing（覆盖在沉浸网格之上）；布局与普通浏览共享同一套筛选、排序与搜索。
      </div>
    </div>

    <div class="wf-box" style="height:244px;padding:10px 12px;font-size:9px;line-height:1.6">
      <b style="font-size:10px">D · Esc 层级与入口</b>
      <div style="margin-top:7px;display:flex;flex-direction:column;gap:5px">
        <div style="display:flex;align-items:center;gap:6px"><span class="wf-folder-chip" style="height:23px;font-size:8px">命令面板 / 菜单 / 设置</span><span class="mono">—Esc→</span><span class="muted">关闭浮层</span></div>
        <div style="display:flex;align-items:center;gap:6px"><span class="wf-folder-chip" style="height:23px;font-size:8px">查看器 / Now Playing</span><span class="mono">—Esc→</span><span class="muted">回到沉浸网格（音乐停止）</span></div>
        <div style="display:flex;align-items:center;gap:6px"><span class="wf-folder-chip" style="height:23px;font-size:8px;border-color:var(--blue);color:var(--blue)">沉浸浏览</span><span class="mono">—Esc / F11→</span><span class="muted">退出到普通窗口</span></div>
        <div style="display:flex;align-items:center;gap:6px"><span class="wf-folder-chip" style="height:23px;font-size:8px">普通窗口</span><span class="mono">—□ / 双击→</span><span class="muted">最大化，保留标题栏</span></div>
      </div>
      <div class="note" style="margin-top:8px;font-size:8.5px;line-height:1.55">查看器 / Now Playing 内 F11 为单文件最大化（W13），不叠加第二层沉浸壳；退出沉浸后恢复进入前的窗口状态（最大化或普通）与滚动位置。</div>
    </div>
  </div>
  ${C(1, 610, 58)}${C(2, 752, 330)}${C(3, 330, 726)}${C(4, 1174, 50)}${C(5, 1174, 310)}${C(6, 1174, 560)}`;
  return boardShell({
    id: "w12", no: "W12", title: "窗口最大化与沉浸浏览", en: "Maximize & Immersive Browse", html,
    legend: [
      "沉浸布局：隐藏自绘标题栏、侧栏、页面标题与子文件夹卡片；图片 / 视频 / 实况 / 音乐混排网格铺满窗口，只留 12–14px 外边距。",
      "悬浮 HUD：左侧品牌 / 文件夹 / 项数，中间筛选胶囊，右侧退出提示；磨砂玻璃浮层叠在网格上，不占据布局高度。",
      "自动隐藏：鼠标与键盘静止 2.5 秒隐藏 HUD、底部提示与光标；移动或按键恢复，不改变筛选、排序与滚动位置。",
      "窗口最大化：标题栏 □ 或双击标题栏；铺满工作区并保留任务栏；记住 bounds 与 maximized，还原时回到最大化前尺寸与位置。",
      "沉浸入口：页面工具栏 ⛶、F11、命令面板「沉浸浏览」；查看器 / Now Playing 内 F11 为单文件最大化（W13），不叠加第二层沉浸壳。",
      "Esc 层级：浮层 → 查看器 / Now Playing → 沉浸浏览 → 普通窗口；退出 Now Playing 仍停止音乐；退出沉浸恢复进入前窗口状态。",
    ],
  });
}

/* ===================== 13 single-file maximize ===================== */
function boardSingleMax() {
  const html = `
  <div class="mini" style="left:24px;top:22px;width:608px;height:360px">
    <div class="mini-head">A · 照片 / 实况最大化<span class="tag">隐藏标题栏 / 信息面板 / 胶片带</span></div>
    <div class="mini-body">
      <div style="position:absolute;inset:10px;border:1.5px solid var(--line);border-radius:10px;overflow:hidden;background:var(--fill-2)">
        <div class="ph" style="position:absolute;inset:0;opacity:.55"></div>
        <div style="position:absolute;left:10px;right:10px;top:10px;z-index:4;display:flex;justify-content:space-between;gap:8px">
          <span class="wf-tool" style="height:24px;font-size:8px">IMG_4821.HEIC · 12 / 1,284</span>
          <span class="wf-tool" style="height:24px;font-size:8px">⛶ Esc 退出最大化</span>
        </div>
        <div style="position:absolute;left:14%;right:14%;top:23%;bottom:24%;border:2px solid var(--ink);border-radius:10px;background:var(--fill);z-index:2;overflow:hidden">
          <div class="ph" style="position:absolute;inset:0"></div>
          <span style="position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);z-index:3;padding:4px 9px;border:1.5px solid var(--line);border-radius:999px;background:var(--panel);font:400 8px var(--mono);white-space:nowrap">contain 铺满 · 不裁切</span>
        </div>
        <span class="wf-badge live" style="left:12px;bottom:42px;z-index:4">◎ 实况 · Space 播放</span>
        <span class="wf-badge" style="left:50%;transform:translateX(-50%);bottom:10px;z-index:4">Ctrl+滚轮缩放 · 双击 100% / 适应 · F11 还原</span>
      </div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:22px;width:608px;height:360px">
    <div class="mini-head">B · 视频最大化<span class="tag">画面 contain · 控件自动隐藏</span></div>
    <div class="mini-body">
      <div style="position:absolute;inset:10px;border:1.5px solid var(--line);border-radius:10px;overflow:hidden;background:var(--fill-2)">
        <div class="ph" style="position:absolute;inset:0;opacity:.35"></div>
        <div style="position:absolute;left:10px;right:10px;top:10px;z-index:4;display:flex;justify-content:space-between;gap:8px">
          <span class="wf-tool" style="height:24px;font-size:8px">clip_0248.MOV · 4K · 60 fps</span>
          <span class="wf-tool" style="height:24px;font-size:8px">⛶ Esc 退出最大化</span>
        </div>
        <div style="position:absolute;left:7%;right:7%;top:22%;height:45%;border:2px solid var(--ink);border-radius:8px;overflow:hidden;background:var(--fill)">
          <div class="ph" style="position:absolute;inset:0"></div>
          <span style="position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);z-index:2;padding:3px 8px;border:1.5px solid var(--line);border-radius:999px;background:var(--panel);font:400 8px var(--mono);white-space:nowrap">16:9 contain · 不拉伸</span>
        </div>
        <div style="position:absolute;left:14px;right:14px;bottom:10px;z-index:4;height:58px;padding:8px 10px;border:1.5px solid var(--line);border-radius:9px;background:var(--panel)">
          <div style="display:flex;align-items:center;gap:7px;font:400 7.5px var(--mono)">
            <span>01:12</span>
            <span style="flex:1;height:4px;border-radius:99px;background:var(--fill-2);border:1px solid var(--line-soft);position:relative"><i style="position:absolute;left:0;top:0;bottom:0;width:46%;background:var(--ink);border-radius:99px"></i><i style="position:absolute;left:46%;top:-4px;width:9px;height:9px;border:1.5px solid var(--ink);border-radius:50%;background:var(--panel)"></i></span>
            <span>03:45</span>
          </div>
          <div style="display:flex;align-items:center;gap:7px;margin-top:6px">
            <span style="width:22px;height:22px;display:grid;place-items:center;border:1.5px solid var(--ink);border-radius:50%;background:var(--ink);color:var(--screen);font-size:8px">⏸</span>
            <span class="kbd" style="height:18px">-5</span><span class="kbd" style="height:18px">+5</span>
            <span style="flex:1"></span>
            <span class="mono" style="font-size:8px">🔉 ━━○━</span>
            <span class="kbd" style="height:18px">1.0×</span><span class="kbd" style="height:18px">⛶</span>
          </div>
        </div>
        <span class="wf-badge" style="right:16px;top:42px;bottom:auto;z-index:4">静止 2.5s 控件与光标自动隐藏</span>
      </div>
    </div>
  </div>

  <div class="mini" style="left:24px;top:398px;width:608px;height:378px">
    <div class="mini-head">C · 音频 / Now Playing 最大化<span class="tag">隐藏标题栏 · 重新排布</span></div>
    <div class="mini-body">
      <div style="position:absolute;inset:10px;border:1.5px solid var(--line);border-radius:10px;overflow:hidden;background:var(--fill-2)">
        <div style="position:absolute;left:10px;right:10px;top:10px;z-index:4;display:flex;justify-content:space-between;gap:8px">
          <span class="wf-tool" style="height:24px;font-size:8px">正在播放 · Now Playing</span>
          <span class="wf-tool" style="height:24px;font-size:8px">⛶ Esc 退出最大化</span>
        </div>
        <div style="position:absolute;left:16px;top:48px;width:112px;height:112px;border:2px solid var(--ink);border-radius:10px;overflow:hidden;background:repeating-linear-gradient(135deg,#d7d4ca 0 6px,#cfccc1 6px 12px);display:grid;place-items:center"><b style="font:700 13px var(--mono)">LUNE</b></div>
        <div style="position:absolute;left:142px;top:48px;right:16px">
          <div class="mono" style="font-size:8px;color:var(--muted)">正在播放 · 来自专辑《极光之后》</div>
          <div style="margin-top:4px;font:700 22px/1.05 var(--sans);letter-spacing:-.04em">极光之后</div>
          <div style="margin-top:4px;font-size:10px;font-weight:600">LUNE <span style="font:italic 13px 'Cormorant Garamond',serif;color:var(--ink-2)">After the Aurora</span></div>
          <div style="display:flex;gap:4px;margin-top:7px"><span class="wf-pill" style="height:20px;font-size:7px">氛围电子</span><span class="wf-pill" style="height:20px;font-size:7px">2026</span><span class="wf-pill mono" style="height:20px;font-size:7px">FLAC · 24bit</span></div>
          <div style="display:flex;align-items:center;gap:6px;margin-top:9px;font:400 7.5px var(--mono)"><span>1:42</span><span style="flex:1;height:4px;border-radius:99px;background:var(--fill);position:relative"><i style="position:absolute;left:0;top:0;bottom:0;width:41%;background:var(--ink);border-radius:99px"></i></span><span>4:08</span></div>
          <div style="display:flex;align-items:center;gap:6px;margin-top:8px">
            <span class="wf-icon" style="width:22px;height:22px;border-radius:50%;font-size:8px">⇄</span>
            <span class="wf-icon" style="width:24px;height:24px;border-radius:50%;font-size:8px">⏮</span>
            <span style="width:28px;height:28px;display:grid;place-items:center;border:1.5px solid var(--ink);border-radius:50%;background:var(--ink);color:var(--screen);font-size:9px">⏸</span>
            <span class="wf-icon" style="width:24px;height:24px;border-radius:50%;font-size:8px">⏭</span>
            <span class="wf-icon" style="width:22px;height:22px;border-radius:50%;font-size:8px">↻</span>
            <span style="flex:1"></span>
            <span class="mono" style="font-size:8px">🔉 ━━○</span>
            <span class="wf-icon" style="width:22px;height:22px;border-radius:50%;font-size:8px">⛶</span>
          </div>
        </div>
        <div style="position:absolute;left:16px;right:16px;bottom:14px;height:98px;border:1.5px solid var(--line);border-radius:9px;background:var(--panel);padding:8px 10px">
          <div style="display:flex;align-items:center;gap:6px;padding-bottom:5px;border-bottom:1px solid var(--line-soft);font-size:8px"><span class="wf-pill on" style="height:20px;font-size:7px">播放队列 20</span><span class="wf-pill" style="height:20px;font-size:7px">歌曲信息</span><span class="mono muted" style="margin-left:auto;font-size:7.5px">Esc 退出最大化回到 Now Playing</span></div>
          <div class="mono muted" style="margin-top:5px;font-size:7.5px">▢ 来自 旅行 / 2024 秋 · 20 首</div>
          <div style="display:flex;align-items:center;gap:8px;margin-top:4px;padding:4px 6px;border:1.5px solid var(--blue);border-radius:6px;background:#e6ecfa;font-size:8.5px"><span class="mono" style="font-size:7.5px">03</span><b>极光之后</b><span class="muted">LUNE</span><span class="mono muted" style="margin-left:auto;font-size:7.5px">4:08</span></div>
        </div>
      </div>
    </div>
  </div>

  <div class="mini" style="left:648px;top:398px;width:608px;height:378px">
    <div class="mini-head">D · 通用规则与 Esc 层级<span class="tag">单文件 ≠ 文件夹沉浸</span></div>
    <div class="mini-body" style="display:flex;flex-direction:column;gap:8px">
      <div class="wf-box" style="padding:9px 11px;font-size:9px;line-height:1.6">
        <b>入口与退出</b><br>
        • 查看器 / 播放器工具条 ⛶、F11；视频画面双击；Now Playing 控制行 ⛶。<br>
        • Esc 先退出最大化回到普通查看器 / Now Playing；再按 Esc 才关闭查看器 / 返回网格（音乐停止）。退出还原进入前窗口状态。
      </div>
      <div class="wf-box" style="padding:9px 11px;font-size:9px;line-height:1.6">
        <b>画面与控件</b><br>
        • 图片 / 实况 / 视频一律 contain 不裁切；隐藏标题栏、侧栏、信息面板、胶片带与普通工具条。<br>
        • 只保留最小悬浮 HUD；静止 2.5 秒后 HUD、视频控制条与光标隐藏，移动 / 按键恢复，不重置缩放 / 播放。
      </div>
      <div class="wf-box dash" style="padding:9px 11px;font-size:9px;line-height:1.6">
        <b>范围</b><br>
        • 只加载当前单个文件；←/→ 切换上一个 / 下一个时保持最大化；首尾边界给提示。<br>
        • 与文件夹沉浸浏览（W12）互不替代：W12 是网格级，W13 是单文件查看器级。
      </div>
    </div>
  </div>
  ${C(1, 606, 52)}${C(2, 1230, 288)}${C(3, 606, 430)}${C(4, 1230, 430)}${C(5, 1230, 640)}`;
  return boardShell({
    id: "w13", no: "W13", title: "单文件最大化查看", en: "Maximize Single File", html,
    legend: [
      "照片 / 实况最大化：隐藏标题栏、信息面板与胶片带，图片 contain 完整铺满；保留缩放 / 平移与实况 Space 播放；退出先回普通查看器。",
      "视频最大化：画面 contain 不拉伸，只保留可自动隐藏的悬浮控制条；双击画面 / F11 / ⛶ 切换；Esc 先回普通视频查看器。",
      "音频 / Now Playing 最大化：隐藏标题栏，重新排布封面、信息、进度、传输控制与队列；退出最大化仍停留在 Now Playing，退出 Now Playing 才停止播放。",
      "通用：任意单文件视图均可 ⛶ / F11 最大化；静止 2.5 秒隐藏 HUD / 控制条与光标，移动或按键恢复；只加载当前文件，切换媒体保持最大化。",
      "Esc 层级：最大化查看 → Esc 回普通查看器 / Now Playing → Esc 回网格（音乐停止）；文件夹沉浸浏览（W12）是独立的网格级模式，互不替代。",
    ],
  });
}

/* ===================== page ===================== */
const boards = [boardEmpty(), boardBrowse(), boardBrowseStates(), boardPhoto(), boardLive(), boardVideo(), boardMusic(), boardNow(), boardOverlays(), boardSettings(), boardResponsive(), boardImmersiveWF(), boardSingleMax()];
const navIds = [
  ["w01", "W01 空状态"], ["w02", "W02 文件夹浏览"], ["w03", "W03 浏览状态"], ["w04", "W04 照片查看器"], ["w05", "W05 实况状态"], ["w06", "W06 视频状态"],
  ["w07", "W07 混排与筛选"], ["w08", "W08 Now Playing"], ["w09", "W09 命令 + 快捷键"], ["w10", "W10 设置 + 反馈"], ["w11", "W11 响应式"], ["w12", "W12 最大化 + 沉浸"], ["w13", "W13 单文件最大化"],
];
const html = `<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>X MEDIA · 低保真线框图（Lo-Fi Wireframes）</title>
<link rel="stylesheet" href="wireframes.css">
</head>
<body>
<header class="gbar">
  <div class="gbrand"><span class="gmark">X</span><div><strong>X–MEDIA · LO-FI WIREFRAMES</strong><span>Layouts · Components · Interactions · 1280×800</span></div></div>
  <nav class="gnav">${navIds.map(([id, l]) => `<a href="#${id}">${l}</a>`).join("")}</nav>
  <span class="gtip">数字 = 底部图例 · 蓝色 = 交互/组件</span>
</header>
<main class="gallery">
${boards.join("\n")}
</main>
</body>
</html>`;
fs.writeFileSync(path.join(__dirname, "index.html"), html);
console.log("built wireframes/index.html", html.length, "bytes");
