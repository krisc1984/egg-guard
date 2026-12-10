// Egg Guard on its own page, as the Store opens it from a link: the case around
// the game, the keys from gizlet-input, saves in localStorage. Run after
// ./scripts/dev.sh web.
import { chromium } from "playwright";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";

// gizlet-input, which the page loads from /sdk/input/ on its own host: gizlet/device-input's
// web/src (./scripts/dev.sh test-web passes the copy Cargo.lock pins).
const sdk = process.env.GIZLET_INPUT_SDK;
if (!sdk) throw Error("Set GIZLET_INPUT_SDK to gizlet/device-input's web/src, or run ./scripts/dev.sh test-web");

const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".wasm": "application/wasm", ".data": "application/octet-stream" };
const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  const sdkFile = /^\/sdk\/input\/(?:\d+\.\d+\.\d+\/)?([\w.-]+\.js)$/.exec(path)?.[1];
  if (sdkFile) {
    try {
      const body = await readFile(join(sdk, sdkFile === "1.js" ? "index.js" : sdkFile));
      response.writeHead(200, { "Content-Type": "text/javascript", "Access-Control-Allow-Origin": "*" });
      return response.end(body);
    } catch {
      return response.writeHead(404).end();
    }
  }
  const name = path === "/egg-guard/" ? "index.html" : /^\/egg-guard\/([\w.-]+)$/.exec(path)?.[1];
  try {
    if (!name || !types[extname(name)]) throw Error();
    const bytes = await readFile(new URL(`../dist/web/${name}`, import.meta.url));
    response.writeHead(200, { "Content-Type": types[extname(name)], "Access-Control-Allow-Origin": "*" });
    response.end(bytes);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
try {
  const page = await browser.newPage({ viewport: { width: 560, height: 700 }, hasTouch: true, deviceScaleFactor: 2 });
  page.on("pageerror", error => { throw Error(error.message); });
  page.on("console", message => { if (message.type() === "error") console.error(message.text()); });
  await page.goto(`http://127.0.0.1:${server.address().port}/egg-guard/`);
  const screen = name => page.locator(`canvas[data-screen="${name}"]`).waitFor({ timeout: 60_000 });
  const press = async key => {
    await page.keyboard.down(key);
    await page.waitForTimeout(300);
    await page.keyboard.up(key);
    await page.waitForTimeout(300);
  };
  await screen("Title");
  await page.locator("canvas").click();
  // The case sizes itself to the window, and the canvas follows it.
  for (const [width, height] of [[560, 700], [1200, 450], [390, 720]]) {
    await page.setViewportSize({ width, height });
    await page.waitForFunction(() => {
      const canvas = document.querySelector("canvas");
      const rect = canvas.getBoundingClientRect();
      const display = document.querySelector(".screen").getBoundingClientRect();
      const viewport = window.gizletViewport;
      const near = (actual, expected) => Math.abs(actual - expected) < 1;
      return viewport && near(rect.width, display.width) && near(rect.height, display.height)
        && canvas.width === viewport.pixelWidth && canvas.height === viewport.pixelHeight;
    }, null, { timeout: 15_000 });
  }
  // A round: start, walk, pause, resume, back to the title.
  await press("Enter");
  await screen("Play");
  await page.keyboard.down("ArrowRight");
  await page.waitForTimeout(600);
  await press("Enter");
  await page.keyboard.up("ArrowRight");
  await press("KeyP");
  await screen("Paused");
  await press("KeyK");
  await screen("Play");
  await press("KeyP");
  await screen("Paused");
  await press("KeyJ");
  await screen("Title");
  // The key labels come from the mapping gizlet-input holds.
  await page.locator("#key-labels").click();
  await page.locator('[data-button="a"] kbd').waitFor({ state: "visible" });
  if (await page.locator("[data-button] kbd:visible").count() !== 7) throw Error("Expected seven labelled buttons");
  await page.locator("#key-labels").click();
  // Saves: the page's own storage is read back at the start.
  await page.evaluate(() => localStorage.setItem("io.gizlet.egg-guard.best.v1", "42\n"));
  await page.reload();
  await page.locator('canvas[data-screen="Title"]').waitFor({ timeout: 60_000 });
  await page.locator('canvas[data-best="42"]').waitFor({ timeout: 10_000 });
  console.log("Egg Guard ran on its own page: a round, the case resizing, and the saved best score");
} finally {
  await browser.close();
  server.close();
}
