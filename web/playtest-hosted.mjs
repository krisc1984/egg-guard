// Egg Guard as the gizlet.io player runs it: the page in a frame sandboxed
// without allow-same-origin, on another origin than the host page, which reads
// the keys through gizlet-input and keeps the game's saves. Run after
// ./scripts/dev.sh web.
import { chromium } from "playwright";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";

const sdk = process.env.GIZLET_INPUT_SDK;
if (!sdk) throw Error("Set GIZLET_INPUT_SDK to gizlet/device-input's web/src, or run ./scripts/dev.sh test-web");

const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".wasm": "application/wasm", ".data": "application/octet-stream" };
const HOST = `<!doctype html><meta charset="utf-8"><title>player</title>
<style>html,body{margin:0;height:100%;background:#000}iframe{width:100%;height:100%;border:0;display:block}</style>
<script type="importmap">{ "imports": { "gizlet-input": "/sdk/input/1.js" } }</script>
<iframe id="game" sandbox="allow-scripts" tabindex="-1"></iframe>
<script type="module">
  import { connectFrame } from "gizlet-input";
  const iframe = document.getElementById("game");
  // The player keeps the saves: here, in memory, seeded with a best score.
  window.saved = { "io.gizlet.egg-guard.best.v1": "77\\n" };
  window.host = connectFrame(iframe, { storage: { load: () => window.saved, save: (k, v) => { if (v === null) delete window.saved[k]; else window.saved[k] = v; } } });
  iframe.src = new URL("/egg-guard/", location.href.replace("127.0.0.1", "localhost")).href;
</script>`;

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
  if (path === "/host.html") {
    response.writeHead(200, { "Content-Type": "text/html" });
    return response.end(HOST);
  }
  const name = path === "/egg-guard/" ? "index.html" : /^\/egg-guard\/([\w.-]+)$/.exec(path)?.[1];
  try {
    if (!name || !types[extname(name)]) throw Error();
    let bytes = await readFile(new URL(`../dist/web/${name}`, import.meta.url));
    // As a web package has it, whatever the build was for: gizlet-input from /sdk/ on the same host.
    if (name === "index.html") bytes = Buffer.from(bytes.toString().replace(/"gizlet-input": "[^"]*"/, '"gizlet-input": "/sdk/input/1.js"'));
    // As gizlet.io serves them under /play/... (gizlet/gizlet src/play.ts): a sandbox CSP allowing this host.
    const headers = { "Content-Type": types[extname(name)], "Access-Control-Allow-Origin": "*" };
    const self = `http://${request.headers.host}`;
    if (name.endsWith(".html")) headers["Content-Security-Policy"] = `sandbox allow-scripts allow-pointer-lock; default-src ${self} data: blob:; script-src ${self} blob: 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'; style-src ${self} 'unsafe-inline'; base-uri 'none'; form-action 'none'`;
    response.writeHead(200, headers);
    response.end(bytes);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
try {
  const page = await browser.newPage({ viewport: { width: 1024, height: 576 } });
  const errors = [];
  page.on("pageerror", error => { errors.push(error.message); console.error("frame error:", error.message); });
  page.on("console", message => { if (message.type() === "error") console.error("console:", message.text()); });
  await page.goto(`http://127.0.0.1:${server.address().port}/host.html`);
  const game = page.frameLocator("#game");
  const screen = name => game.locator(`canvas[data-screen="${name}"]`).waitFor({ timeout: 90_000 });
  const press = async key => {
    await page.keyboard.down(key);
    await page.waitForTimeout(300);
    await page.keyboard.up(key);
    await page.waitForTimeout(300);
  };
  try {
    await screen("Title");
  } catch (error) {
    // What the frame holds tells the story when the game never starts.
    const body = await game.locator("body").innerHTML().catch(() => "(no body)");
    const status = await game.locator("#status").textContent().catch(() => "(no status)");
    console.error("frame body:", body.slice(0, 600));
    console.error("frame status:", status);
    throw error;
  }
  // The host page keeps the focus; the frame only gets the state.
  await page.evaluate(() => { document.activeElement?.blur(); window.focus(); });
  if (await game.locator("html.hosted").count() !== 1) throw Error("The page did not see the player");
  if (await game.locator(".grip").first().isVisible()) throw Error("The case's buttons show inside the player");
  // The best score comes from the player's saves, not from a storage of its own.
  await game.locator('canvas[data-best="77"]').waitFor({ timeout: 10_000 });
  // The player's own on-screen buttons press Gizlet buttons.
  await page.evaluate(() => window.host.press("touch", "a"));
  await page.waitForTimeout(200);
  await page.evaluate(() => window.host.release("touch"));
  await screen("Play");
  await page.waitForTimeout(1200);
  // B is the way out of a pause, not out of a round: pause first.
  await press("KeyP");
  await screen("Paused");
  await press("KeyJ");
  await screen("Title");
  // Escape and Tab belong to the browser: they do not act as B.
  await page.evaluate(() => window.host.press("touch", "a"));
  await page.waitForTimeout(200);
  await page.evaluate(() => window.host.release("touch"));
  await screen("Play");
  await press("Escape");
  await press("Tab");
  await page.waitForTimeout(500);
  // The round may pause when the page leaves the front, but Escape and Tab must not act as B.
  if (await game.locator('canvas[data-screen="Title"]').count() === 1) throw Error("Escape or Tab acted as B");
  if (await game.locator('canvas[data-screen="Over"]').count() === 1) throw Error("Escape or Tab acted in the game");
  if (errors.length) throw Error(`Page errors: ${errors.join("; ")}`);
  console.log("Egg Guard ran inside the sandboxed player frame: the player's saves, its buttons, and the keys");
} finally {
  await browser.close();
  server.close();
}
