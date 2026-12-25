#!/usr/bin/env node
// Draws every playground sample with the web build in headless Chrome, as the playground does (WebGPU where
// Chrome has it), and compares each with `ruin render --gpu` of the same page at the same size and time, by the
// GPU parity test's measure. A sample that differs by more than rounding on more than a few pixels fails: what
// it finds are bugs in how the web build sets Ruin up (a canvas that can't be copied, a font it doesn't have),
// which a native test can't see. A local check, not run on CI.
//
//   node scripts/web-parity.mjs                    every sample
//   node scripts/web-parity.mjs blend.html glass   only these (a name, or part of one)
//
// Options: --size 960x600, --scale 1, --time 2, --out target/web-parity, --no-build (use the last build).
// Needs Chrome (CHROME names it, if it's not in the usual place) and wasm-bindgen on the path, at the version
// pages.yml uses. It writes the web image and the difference of each sample that fails into the out folder.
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
const [width, height] = option("--size", "960x600").split("x").map(Number);
const scale = Number(option("--scale", "1"));
const time = Number(option("--time", "2"));
const out = path.resolve(root, option("--out", "target/web-parity"));
const build = !args.includes("--no-build");
const wanted = args.filter((a) => !a.startsWith("--"));
// The parity test's (`ruin::gpu` tests/common): how far a channel may be off, and the share of pixels that may be.
const ROUNDING = 3;
const MAX_OFF = 0.001;

const run = (command, list, options = {}) => {
  const r = spawnSync(command, list, { cwd: root, stdio: "inherit", ...options });
  if (r.status !== 0) throw new Error(`${command} ${list.join(" ")} failed`);
};
const exe = process.platform === "win32" ? ".exe" : "";
const ruin = path.join(root, "target", "release", "ruin" + exe);
const site = path.join(out, "site");
const native = path.join(out, "native");
fs.mkdirSync(native, { recursive: true });

if (build) {
  run("cargo", ["build", "--release", "-p", "ruin-web", "--target", "wasm32-unknown-unknown"]);
  run("cargo", ["build", "--release", "-p", "ruin", "--features", "cli,inspector"]);
  run(ruin, ["playground", "--export", site]);
  run("wasm-bindgen", ["--target", "web", "--no-typescript", "--out-dir", site,
    path.join(root, "target", "wasm32-unknown-unknown", "release", "ruin_web.wasm")]);
}
fs.copyFileSync(path.join(root, "scripts", "web-parity.html"), path.join(site, "parity.html"));

// The two folders, served.
const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".png": "image/png",
  ".css": "text/css", ".json": "application/json", ".ttf": "font/ttf", ".webp": "image/webp",
  ".woff2": "font/woff2" };
const server = http.createServer((req, res) => {
  const file = path.join(out, decodeURIComponent(new URL(req.url, "http://x").pathname));
  if (!file.startsWith(out) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
    res.writeHead(404).end();
    return;
  }
  res.writeHead(200, { "content-type": types[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const origin = `http://127.0.0.1:${server.address().port}`;

// Chrome, headless, with WebGPU, driven over the DevTools protocol.
const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-web-parity-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--enable-unsafe-webgpu", "--disable-gpu-sandbox",
  `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"], { stdio: "ignore" });
const portFile = path.join(profile, "DevToolsActivePort");
for (let i = 0; !fs.existsSync(portFile); i++) {
  if (i > 200) throw new Error("Chrome didn't start");
  await new Promise((r) => setTimeout(r, 50));
}
const port = fs.readFileSync(portFile, "utf8").split("\n")[0];
const target = await (await fetch(`http://127.0.0.1:${port}/json/new?${encodeURIComponent(origin + "/site/parity.html")}`,
  { method: "PUT" })).json();
const socket = new WebSocket(target.webSocketDebuggerUrl);
let next = 0;
const pending = new Map();
socket.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
  } else if (m.method === "Runtime.exceptionThrown") {
    console.error("page:", m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
  }
};
await new Promise((r) => (socket.onopen = r));
const call = (method, params = {}) => new Promise((resolve) => {
  pending.set(++next, resolve);
  socket.send(JSON.stringify({ id: next, method, params }));
});
const evaluate = async (expression) => {
  const m = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (m.result?.exceptionDetails) throw new Error(m.result.exceptionDetails.exception?.description);
  return m.result?.result?.value;
};
await call("Runtime.enable");
for (let i = 0; !(await evaluate("window.ready === true")); i++) {
  if (i > 600) throw new Error("the page didn't start Ruin");
  await new Promise((r) => setTimeout(r, 100));
}
const renderer = await evaluate("window.renderer");
console.log(`web build drawing with ${renderer === "webgpu" ? "WebGPU" : "the CPU (Chrome has no WebGPU here)"}`);

const samples = (await evaluate("window.samples"))
  .filter((name) => !wanted.length || wanted.some((w) => name.includes(w)))
  .filter((name) => fs.existsSync(path.join(root, "examples", name)));
const failed = [];
for (const name of samples) {
  const png = path.join(native, name.replace(/\.html$/, ".png"));
  run(ruin, ["render", path.join("examples", name), "-o", png, "--gpu", "--size", `${width}x${height}`,
    "--scale", String(scale), "--time", String(time)], { stdio: "ignore" });
  const r = await evaluate(`window.check(${JSON.stringify(name)}, ${width}, ${height}, ${scale}, ${time}, ` +
    `${JSON.stringify(`${origin}/native/${path.basename(png)}`)}, ${ROUNDING})`);
  const share = r.off / r.total;
  // The web canvas is as tall as the page, which the browser scrolls, where the native render is the pane: what
  // both drew is compared, and a width that differs fails.
  const ok = r.size[0] === r.nativeSize[0] && share <= MAX_OFF;
  console.log(`${ok ? "ok  " : "FAIL"} ${name}: ${(share * 100).toFixed(3)}% off by more than ${ROUNDING}, ` +
    `worst ${r.worst}${r.size[0] === r.nativeSize[0] ? "" : `, ${r.size[0]} wide on the web against ${r.nativeSize[0]}`}`);
  if (!ok) {
    failed.push(name);
    const stem = path.join(out, name.replace(/\.html$/, ""));
    fs.writeFileSync(stem + "-web.png", Buffer.from(r.web.split(",")[1], "base64"));
    fs.writeFileSync(stem + "-diff.png", Buffer.from(r.diff.split(",")[1], "base64"));
  }
}
socket.close();
browser.kill();
server.close();
console.log(failed.length
  ? `${failed.length} of ${samples.length} differ from the native render (images in ${out})`
  : `all ${samples.length} match the native render`);
process.exit(failed.length ? 1 : 0);
