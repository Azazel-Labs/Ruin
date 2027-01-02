#!/usr/bin/env node
// Opens the exported playground in headless Chrome and fails when Ruin draws nothing there: a canvas left
// see-through, however well the frames behind it seem to go (the status line counts those), a page that never gets
// to its first frame, one that isn't drawn with WebGPU, one whose images don't load, a packed download (web-pack.mjs)
// that doesn't work, or an error. CI runs it on Linux with SwiftShader, and Pages opens one sample on the finished site. What's
// drawn being right is web-parity.mjs's to check, by hand.
//
//   node scripts/web-draws.mjs                         builds the site, then checks a few samples
//   node scripts/web-draws.mjs --site site hud.rs      checks a site already exported, on this sample
//
// It looks at a screenshot. Without a GPU Chrome shows no WebGPU canvas in one, so with --software it copies the
// frame's texture out in Ruin's worker instead. That says what Ruin drew, not that the browser shows it: a canvas
// whose GPU process ended shows nothing more, however well Ruin draws into it, so --crash also fails when the page
// still has the canvas it had. Run it on a machine with a GPU, without --software, after changing how Ruin restarts.
//
// Options: --site DIR, --webgl (checks what a browser without WebGPU gets: WebGL 2, from ruin_webgl.js),
// --software (WebGPU, or WebGL 2, on SwiftShader, for a machine with no GPU), --crash (then ends the
// browser's GPU process under the first sample, which must draw again by itself), --out target/web-draws (where the
// screenshots go), --secs 180 (how long a sample may take to draw: software compiles shaders slowly), --query hdr=screen
// (what the address asks of the playground: a float canvas, say, read as if clipped at white). Needs Chrome (CHROME names it, if
// it's not in the usual place), and to build, wasm-bindgen at the version pages.yml uses.
import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const option = (name, fallback) => {
  const i = args.indexOf(name);
  return i < 0 ? fallback : args.splice(i, 2)[1];
};
const query = option("--query", "");
const out = path.resolve(option("--out", path.join(root, "target", "web-draws")));
const secs = Number(option("--secs", "180"));
const exported = option("--site", null);
const site = path.resolve(exported ?? path.join(out, "site"));
const software = args.includes("--software");
const webgl = args.includes("--webgl");
const crash = args.includes("--crash");
const named = args.filter((a) => !a.startsWith("--"));
// An immediate-mode page, a page of markup, one with a canvas of the host's own, and one with an animation to fetch.
const samples = named.length ? named : ["im.rs", "dashboard.html", "hud.rs", "loader.html"];
// Behind the canvas while it's looked at, in place of the playground's checks: a color no sample has much of.
const BEHIND = [255, 0, 255];
// The most of the canvas that may show what's behind it: these samples cover it. And the fewest colors in it.
const MAX_BEHIND = 0.5;
const MIN_COLORS = 8;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const run = (command, list) => {
  const r = spawnSync(command, list, { cwd: root, stdio: "inherit" });
  if (r.status !== 0) throw new Error(`${command} ${list.join(" ")} failed`);
};
fs.mkdirSync(out, { recursive: true });
if (!exported) {
  run("cargo", ["build", "--release", "--locked", "-p", "ruin-web", "--target", "wasm32-unknown-unknown"]);
  run("cargo", ["run", "--locked", "-p", "ruin", "--features", "cli,inspector", "--", "playground", "--export", site]);
  const wrap = (name) => run("wasm-bindgen", ["--target", "web", "--no-typescript", "--out-name", name, "--out-dir", site,
    path.join(root, "target", "wasm32-unknown-unknown", "release", "ruin_web.wasm")]);
  wrap("ruin_web");
  if (webgl) {
    run("cargo", ["build", "--release", "--locked", "-p", "ruin-web", "--features", "webgl",
      "--target", "wasm32-unknown-unknown"]);
    wrap("ruin_webgl");
  }
  run(process.execPath, [path.join(root, "scripts", "web-pack.mjs"), site]);
}
// Whether the site has the WebAssembly packed, and what of it the browser asked for.
const packed = fs.existsSync(path.join(site, "ruin_web_bg.wasm.gz"));
const downloaded = new Set();

const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css",
  ".json": "application/json", ".ttf": "font/ttf", ".png": "image/png", ".webp": "image/webp", ".woff2": "font/woff2" };
const server = http.createServer((req, res) => {
  const name = decodeURIComponent(new URL(req.url, "http://x").pathname);
  const file = path.join(site, name === "/" ? "index.html" : name);
  if (!file.startsWith(site) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
    res.writeHead(404).end();
    return;
  }
  if (name.includes(".wasm")) downloaded.add(name);
  res.writeHead(200, { "content-type": types[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const origin = `http://127.0.0.1:${server.address().port}`;

const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-web-draws-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--enable-unsafe-webgpu",
  // A GPU process that ended may be started again, and used, as often as it takes.
  "--disable-gpu-process-crash-limit", "--disable-domain-blocking-for-3d-apis",
  ...(software ? ["--use-webgpu-adapter=swiftshader", "--enable-features=Vulkan", "--use-vulkan=swiftshader",
    "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--disable-vulkan-surface"] : []),
  "--window-size=1280,800", `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"],
{ stdio: "ignore" });

// In a worker: notes the canvases it draws into with WebGPU, the page's first and then the inspector's, and again when
// Ruin starts afresh: the device each is configured for, and the texture taken for the frame being drawn. A frame
// waits until the GPU is done with the last, which software takes seconds over: Ruin's would queue up faster than
// they're drawn.
const noteCanvases = () => {
  self.drawnInto = [];
  // The page's canvas: the first configured for the newest device.
  let newest = null;
  self.pageCanvas = () => self.drawnInto.find((c) => newest && c.device === newest);
  const noted = new WeakSet();
  const getContext = OffscreenCanvas.prototype.getContext;
  OffscreenCanvas.prototype.getContext = function (kind, ...rest) {
    const context = getContext.call(this, kind, ...rest);
    if (kind !== "webgpu" || !context || noted.has(context)) return context;
    noted.add(context);
    const canvas = { device: null, texture: null };
    self.drawnInto.push(canvas);
    const configure = context.configure, getCurrentTexture = context.getCurrentTexture;
    context.configure = function (settings) {
      canvas.device = newest = settings.device;
      return configure.call(this, settings);
    };
    context.getCurrentTexture = function () {
      return (canvas.texture = getCurrentTexture.call(this));
    };
    return context;
  };
  self.afterFrame = null;
  const request = self.requestAnimationFrame.bind(self);
  self.requestAnimationFrame = (callback) => {
    const go = () => request((time) => {
      for (const canvas of self.drawnInto) canvas.texture = null;
      callback(time);
      self.afterFrame?.();
    });
    const device = self.pageCanvas()?.device;
    if (device) device.queue.onSubmittedWorkDone().then(go, go);
    else go();
    return 0;
  };
};

// In a worker: a PNG (base64) of its canvas over the color `behind`, copied out of the frame's texture once it's
// drawn, or null when no frame was.
const readCanvas = async (behind) => {
  // In the task that drew it: the texture can't be copied from later.
  const drawn = new Promise((resolve) => {
    self.afterFrame = () => {
      const { device, texture } = self.pageCanvas() ?? {};
      if (!texture) return;
      self.afterFrame = null;
      const { width, height, format } = texture;
      const pixel = format === "rgba16float" ? 8 : 4;
      const row = Math.ceil((width * pixel) / 256) * 256;
      const usage = GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ;
      const buffer = device.createBuffer({ size: row * height, usage });
      const encoder = device.createCommandEncoder();
      encoder.copyTextureToBuffer({ texture }, { buffer, bytesPerRow: row }, [width, height]);
      device.queue.submit([encoder.finish()]);
      // A device that's gone maps nothing.
      buffer.mapAsync(GPUMapMode.READ).then(
        () => resolve({ buffer, width, height, row, pixel, bgra: format.startsWith("bgra") }), () => resolve(null));
    };
  });
  const copy = await Promise.race([drawn, new Promise((r) => setTimeout(r, 30000))]);
  if (!copy) return null;
  const { buffer, width, height, row, pixel, bgra } = copy;
  let from = new Uint8Array(buffer.getMappedRange());
  if (pixel === 8) {
    // Half floats, as an 8-bit canvas would have them: clipped at white.
    const halves = new Uint16Array(from.buffer);
    from = new Uint8ClampedArray(halves.length);
    for (let i = 0; i < halves.length; i++) {
      const h = halves[i], e = (h >> 10) & 31, m = (h & 1023) / 1024;
      from[i] = (h >> 15 ? -255 : 255) * (e ? 2 ** (e - 15) * (1 + m) : 2 ** -14 * m);
    }
  }
  const image = new ImageData(width, height);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const i = (y * row) / (pixel / 4) + x * 4, o = (y * width + x) * 4;
      // Premultiplied, over the color.
      const through = (255 - from[i + 3]) / 255;
      for (let k = 0; k < 3; k++) image.data[o + k] = from[i + (bgra ? 2 - k : k)] + behind[k] * through;
      image.data[o + 3] = 255;
    }
  }
  buffer.destroy();
  const canvas = new OffscreenCanvas(width, height);
  canvas.getContext("2d").putImageData(image, 0, 0);
  const png = new Uint8Array(await (await canvas.convertToBlob({ type: "image/png" })).arrayBuffer());
  let text = "";
  for (const byte of png) text += String.fromCharCode(byte);
  return btoa(text);
};

// The browser's DevTools at `url`: `call` a method, `evaluate` in the page, and what it logged as errors.
async function devtools(url) {
  const socket = new WebSocket(url);
  await new Promise((resolve, reject) => ((socket.onopen = resolve), (socket.onerror = reject)));
  const pending = new Map(), errors = [], workers = [];
  let next = 0;
  socket.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.id) {
      pending.get(m.id)?.(m);
      pending.delete(m.id);
    } else if (m.method === "Runtime.exceptionThrown") {
      errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    } else if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error") {
      errors.push(m.params.args.map((a) => a.value ?? a.description).join(" "));
    } else if (m.method === "Target.attachedToTarget") {
      // A worker, held before its first line: the canvases it draws into with WebGPU are noted.
      const { sessionId, targetInfo } = m.params;
      if (targetInfo.type === "worker" && /ruin_host\.js$|^blob:/.test(targetInfo.url)) workers.push(sessionId);
      evaluate(`(${noteCanvases})()`, sessionId).catch(() => {});
      call("Runtime.enable", {}, sessionId).catch(() => {});
      call("Runtime.runIfWaitingForDebugger", {}, sessionId).catch(() => {});
    } else if (m.method === "Target.detachedFromTarget") {
      // The page replaced its worker, which answers nothing more.
      const { sessionId } = m.params;
      if (workers.includes(sessionId)) workers.splice(workers.indexOf(sessionId), 1);
      for (const answer of [...pending.values()]) if (answer.sessionId === sessionId) answer({ error: { message: "the worker ended" } });
    }
  };
  // A browser busy compiling shaders answers nothing for a while.
  const call = (method, params = {}, sessionId = undefined) => new Promise((resolve, reject) => {
    const id = ++next;
    const timer = setTimeout(() => (pending.delete(id), reject(new Error(`no answer to ${method}`))), secs * 1000);
    const answer = (m) => {
      clearTimeout(timer);
      if (m.error) reject(new Error(`${method}: ${m.error.message}`));
      else resolve(m.result);
    };
    answer.sessionId = sessionId;
    pending.set(id, answer);
    socket.send(JSON.stringify({ id, method, params, sessionId }));
  });
  const evaluate = async (expression, sessionId = undefined) => {
    const r = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, sessionId);
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  return { call, evaluate, errors, workers };
}

// In a page: how much of `png` (base64) is `behind`, and how many colors it has.
const measure = async (png, behind) => {
  const bytes = Uint8Array.from(atob(png), (c) => c.charCodeAt(0));
  const image = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
  const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
  context.drawImage(image, 0, 0);
  const { data } = context.getImageData(0, 0, image.width, image.height);
  const colors = new Set();
  let shown = 0;
  for (let i = 0; i < data.length; i += 4) {
    colors.add((data[i] << 16) | (data[i + 1] << 8) | data[i + 2]);
    if (behind.every((v, k) => Math.abs(data[i + k] - v) <= 2)) shown++;
  }
  return { behind: shown / (data.length / 4), colors: colors.size };
};

// In a page: what its status line says, and where its canvas is, once it has one, with `color` behind it. `old` when
// it's a canvas seen before the GPU process was ended, which `crashed` says it was.
const look = (color, crashed) => {
  const status = document.getElementById("status");
  // On a busy machine, the page may not be there yet.
  if (!status) return { status: "the page is loading", problems: [] };
  const now = { status: status.innerText.replace(/\s+/g, " "), failed: status.classList.contains("failed") };
  now.problems = [...document.querySelectorAll("#problems .error")].map((e) => e.innerText.replace(/\s+/g, " "));
  const canvas = [...document.querySelectorAll('canvas[aria-label="The page as Ruin draws it"]')]
    .find((c) => c.getClientRects().length);
  if (!canvas) return now;
  if (!crashed) canvas.seenBefore = true;
  now.old = crashed && !!canvas.seenBefore;
  // The canvas's own background is the playground's checks.
  canvas.style.setProperty("background", "none", "important");
  for (let e = canvas.parentElement; e; e = e.parentElement) e.style.setProperty("background", color, "important");
  const r = canvas.getBoundingClientRect();
  const x = Math.max(r.x, 0), y = Math.max(r.y, 0);
  const width = Math.min(r.right, innerWidth) - x, height = Math.min(r.bottom, innerHeight) - y;
  return { ...now, clip: width >= 1 && height >= 1 ? { x, y, width, height, scale: 1 } : null };
};

// Waits until `page` shows a drawing of the sample `name` by one of `renderers`, and says what's wrong if it doesn't
// in time. The last screenshot is kept, its name ending with `after`.
async function drawn(page, name, renderers, after = "") {
  const until = Date.now() + secs * 1000;
  let why = "it didn't start";
  while (Date.now() < until) {
    await sleep(500);
    const now = await page.evaluate(`(${look})("rgb(${BEHIND.join()})", ${after !== ""})`);
    if (now.failed) return `it failed: ${now.status}`;
    // A file the page names that the site doesn't have, say.
    if (now.problems.length) return `it has errors: ${now.problems.join("; ")}`;
    if (!now.clip) {
      why = `it has no canvas yet (${now.status})`;
      continue;
    }
    if (now.old) {
      why = `it still has the canvas from before the crash, which shows nothing more (${now.status})`;
      continue;
    }
    if (now.status.includes("Compiling shaders")) {
      why = `the CPU still draws it (${now.status})`;
      continue;
    }
    if (!renderers.some((r) => now.status.includes(r))) {
      why = `it isn't drawn with ${renderers.join(" or ")} (${now.status})`;
      continue;
    }
    if (/ loading \d+ file/.test(now.status)) {
      why = `it still waits for its files (${now.status})`;
      continue;
    }
    // Ruin draws only what changes: this frame is drawn once more, to be read.
    if (software && !webgl) setTimeout(() => page.evaluate(`ruin.send({ type: "redraw" }); void 0`).catch(() => {}), 200);
    const data = software && !webgl
      ? page.workers.length && await page.evaluate(`(${readCanvas})(${JSON.stringify(BEHIND)})`, page.workers.at(-1))
        .catch((e) => (e.message.includes("the worker ended") ? null : Promise.reject(e)))
      : (await page.call("Page.captureScreenshot", { format: "png", clip: now.clip })).data;
    if (!data) {
      why = `its worker draws no frames into a canvas (${now.status})`;
      continue;
    }
    fs.writeFileSync(path.join(out, `${name}${after}.png`), Buffer.from(data, "base64"));
    const m = await page.evaluate(`(${measure})(${JSON.stringify(data)}, ${JSON.stringify(BEHIND)})`);
    const seen = `${(m.behind * 100).toFixed(1)}% of the canvas is see-through, ${m.colors} colors (${now.status})`;
    if (m.behind <= MAX_BEHIND && m.colors >= MIN_COLORS) {
      console.log(`${name}${after} draws: ${seen}`);
      return null;
    }
    why = `it draws nothing: ${seen}`;
  }
  return why;
}

const failures = [];
let whole = null;
try {
  const portFile = path.join(profile, "DevToolsActivePort");
  for (let i = 0; !fs.existsSync(portFile) || !fs.readFileSync(portFile, "utf8").includes("\n"); i++) {
    if (i > 600) throw new Error("Chrome didn't start");
    await sleep(100);
  }
  const [port, browserPath] = fs.readFileSync(portFile, "utf8").trim().split("\n");
  whole = await devtools(`ws://127.0.0.1:${port}${browserPath}`);
  for (const [i, name] of samples.entries()) {
    // Each in a tab of its own, so one that fails says nothing of the rest.
    const { targetId } = await whole.call("Target.createTarget", { url: "about:blank" });
    const page = await devtools(`ws://127.0.0.1:${port}/devtools/page/${targetId}`);
    await page.call("Runtime.enable");
    await page.call("Page.enable");
    if (software && !webgl) {
      await page.call("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: true });
    }
    // Asked for, as a browser this new has WebGPU, and where it draws with WebGL in software Ruin's CPU would.
    const asks = [webgl && "renderer=webgl2", query].filter(Boolean).join("&");
    await page.call("Page.navigate", { url: `${origin}/${asks && "?" + asks}#${name}` });
    const wanted = webgl ? "WebGL 2" : "WebGPU";
    let why = await drawn(page, name, [wanted]).catch((e) => e.message);
    if (!why && page.errors.length) why = `it logged errors:\n    ${page.errors.join("\n    ")}`;
    if (why) failures.push(`${name}: ${why}`);
    if (!why && crash && i === 0) {
      await whole.call("Browser.crashGpuProcess").catch(() => {});
      await sleep(3000);
      // On a new device, or on the CPU where the browser gives no other.
      const lost = await drawn(page, name, [wanted, "WebAssembly"], "-after-a-crash").catch((e) => e.message);
      if (lost) failures.push(`${name}, once the browser's GPU process ended: ${lost}`);
    }
    await whole.call("Target.closeTarget", { targetId }).catch(() => {});
  }
} catch (e) {
  failures.push(e.message);
}
// The page draws all the same: where the packed file doesn't work it takes the plain one.
const plain = [...downloaded].filter((name) => name.endsWith(".wasm"));
if (packed && plain.length) failures.push(`it downloaded ${plain.join(" and ")}, though the site has it packed`);
// Asked to close first: the process started here may only have started the browser (Edge's does), and killing it would
// leave the browser running.
await Promise.race([whole?.call("Browser.close").catch(() => {}), sleep(5000)]);
browser.kill();
server.close();
// What a browser still writes while it ends says nothing of the drawing.
try {
  fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
} catch (e) {
  console.warn(`left behind: ${e.message}`);
}
console.log(failures.length
  ? `the web build doesn't draw:\n  ${failures.join("\n  ")}`
  : "the web build draws every sample checked");
process.exit(failures.length ? 1 : 0);
