import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createRequire } from "node:module";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const designDir = path.resolve(__dirname, "..");
const previewDir = path.join(designDir, "previews");
const require = createRequire(import.meta.url);
const playwrightPath = process.env.PLAYWRIGHT_PATH || "E:/software/nodejs/cache/_npx/9833c18b2d85bc59/node_modules/playwright";
const { chromium } = require(playwrightPath);

const boards = [
  ["b-library", "01-library.png"],
  ["b-photo", "02-photo-viewer.png"],
  ["b-live", "03-live-photo.png"],
  ["b-video", "04-video-viewer.png"],
  ["b-music", "05-music-grid.png"],
  ["b-now", "06-now-playing.png"],
  ["b-empty", "07-empty-state.png"],
  ["b-cmd", "08-command-palette.png"],
  ["b-immersive", "09-immersive-browse.png"],
  ["b-max", "10-single-file-max.png"],
];

fs.mkdirSync(previewDir, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", headless: true });
const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, deviceScaleFactor: 1.5 });
const page = await context.newPage();
const errors = [];
page.on("console", (m) => { if (m.type() === "error") errors.push(m.text()); });
page.on("pageerror", (e) => errors.push(e.message));

await page.goto(pathToFileURL(path.join(designDir, "index.html")).href, { waitUntil: "load" });
await page.evaluate(async () => {
  await document.fonts.ready;
  await Promise.all([...document.images].map((img) => img.complete ? Promise.resolve() : new Promise((r) => { img.onload = r; img.onerror = r; })));
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
});
await page.addStyleTag({ content: "body.exporting{background:#061015!important;min-width:1280px} body.exporting .gallery-bar{display:none!important} body.exporting .gallery{padding:0!important;width:1280px!important} body.exporting .piece{margin:0!important;overflow:visible!important} body.exporting .piece-head{display:none!important} body.exporting .board{box-shadow:none!important;border-radius:0!important}" });
await page.evaluate(() => document.body.classList.add("exporting"));
for (const [id, file] of boards) {
  await page.evaluate((boardId) => {
    document.querySelectorAll(".piece").forEach((p) => {
      p.style.display = p.querySelector(`#${boardId}`) ? "block" : "none";
    });
  }, id);
  await page.waitForTimeout(120);
  await page.locator(`#${id}`).screenshot({ path: path.join(previewDir, file) });
  console.log("shot", file);
}
if (errors.length) console.log("console errors:", errors.slice(0, 10));
await browser.close();
