import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createRequire } from "node:module";
const __dirname = path.dirname(fileURLToPath(import.meta.url));
const dir = path.resolve(__dirname, "..");
const previewDir = path.join(dir, "previews");
const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "E:/software/nodejs/cache/_npx/9833c18b2d85bc59/node_modules/playwright");
const boards = [
  ["w01", "w01-empty.png"], ["w02", "w02-folder-browse.png"], ["w03", "w03-browse-states.png"],
  ["w04", "w04-photo-viewer.png"], ["w05", "w05-live-states.png"], ["w06", "w06-video-states.png"],
  ["w07", "w07-mixed-filters.png"], ["w08", "w08-now-playing.png"], ["w09", "w09-overlays.png"],
  ["w10", "w10-settings-feedback.png"], ["w11", "w11-responsive.png"],
  ["w12", "w12-immersive-browse.png"],
  ["w13", "w13-single-file-max.png"],
];
fs.mkdirSync(previewDir, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", headless: true });
const page = await browser.newPage({ viewport: { width: 1440, height: 1000 }, deviceScaleFactor: 1.5 });
const errors = [];
page.on("console", (m) => { if (m.type() === "error") errors.push(m.text()); });
page.on("pageerror", (e) => errors.push(e.message));
await page.goto(pathToFileURL(path.join(dir, "index.html")).href, { waitUntil: "load" });
await page.evaluate(async () => { await document.fonts.ready; await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))); });
await page.addStyleTag({ content: "body.exporting{background:#f1efe8!important;min-width:1280px} body.exporting .gbar{display:none!important} body.exporting .gallery{padding:0!important;width:1280px!important} body.exporting .piece{margin:0!important;overflow:visible!important} body.exporting .piece-head{display:none!important} body.exporting .wf-board{border-radius:0!important;box-shadow:none!important}" });
await page.evaluate(() => document.body.classList.add("exporting"));
for (const [id, file] of boards) {
  await page.evaluate((bid) => { document.querySelectorAll(".piece").forEach((p) => { p.style.display = p.id === bid ? "block" : "none"; }); }, id);
  await page.waitForTimeout(80);
  await page.locator(`#${id} .wf-board`).screenshot({ path: path.join(previewDir, file) });
  console.log("shot", file);
}
if (errors.length) console.log("errors", errors.slice(0, 5));
await browser.close();
