#!/usr/bin/env node
// Opens the playground in headless Chrome, goes through a sequence of samples as a person would, and counts the
// WebGPU textures and buffers the page made and hasn't destroyed after each one. A browser frees a texture or
// buffer that's only dropped when its garbage collector runs, which may be never while the page is busy, so
// what Ruin lets go of without destroying stays on the GPU. The playground draws in a worker: it's watched there. Back on the first sample, the page should hold what
// it held the first time; it fails when it holds more. A local check, not run on CI (`ruin::gpu`'s `released`
// test checks the same sequence natively).
//
//   node scripts/web-gpu-memory.mjs                                  the HUD, radar, map, molecule, then the HUD
//   node scripts/web-gpu-memory.mjs hud.rs molecule.html hud.rs      these, by the playground's names
//
// Options: --secs 6 (on each sample), --out target/web-parity, --no-build (use the last build, which
// web-parity.mjs makes too), --labels (list what's held by label after each sample). Needs Chrome (CHROME names it) and wasm-bindgen on the path.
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
const secs = Number(option("--secs", "6"));
const out = path.resolve(root, option("--out", "target/web-parity"));
const build = !args.includes("--no-build");
const labels = args.includes("--labels");
const named = args.filter((a) => !a.startsWith("--"));
const sequence = named.length ? named : ["hud.rs", "radar.html", "map.html", "molecule.html", "hud.rs"];
// What the last sample may hold past the first time it was shown: a staging buffer grown on the way.
const SLACK = 4 * 2 ** 20;

const run = (command, list) => {
  const r = spawnSync(command, list, { cwd: root, stdio: "inherit" });
  if (r.status !== 0) throw new Error(`${command} ${list.join(" ")} failed`);
};
const site = path.join(out, "site");
if (build) {
  const exe = process.platform === "win32" ? ".exe" : "";
  run("cargo", ["build", "--profile", "web", "-p", "ruin-web", "--target", "wasm32-unknown-unknown"]);
  run("cargo", ["build", "--release", "-p", "ruin", "--features", "cli,inspector"]);
  run(path.join(root, "target", "release", "ruin" + exe), ["playground", "--export", site]);
  run("wasm-bindgen", ["--target", "web", "--no-typescript", "--out-dir", site,
    path.join(root, "target", "wasm32-unknown-unknown", "web", "ruin_web.wasm")]);
}

const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css",
  ".json": "application/json", ".ttf": "font/ttf", ".png": "image/png" };
const server = http.createServer((req, res) => {
  const file = path.join(site, decodeURIComponent(new URL(req.url, "http://x").pathname));
  if (!file.startsWith(site) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
    res.writeHead(404).end();
    return;
  }
  res.writeHead(200, { "content-type": types[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const origin = `http://127.0.0.1:${server.address().port}`;

const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-web-gpu-memory-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--enable-unsafe-webgpu", "--disable-gpu-sandbox",
  "--window-size=1280,800", `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"],
{ stdio: "ignore" });
const portFile = path.join(profile, "DevToolsActivePort");
for (let i = 0; !fs.existsSync(portFile); i++) {
  if (i > 200) throw new Error("Chrome didn't start");
  await new Promise((r) => setTimeout(r, 50));
}
await new Promise((r) => setTimeout(r, 100));
const port = fs.readFileSync(portFile, "utf8").split("\n")[0];
const target = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" })).json();
const socket = new WebSocket(target.webSocketDebuggerUrl);
let next = 0;
const pending = new Map();
const workers = [];
let onWorker = () => {};
socket.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.method === "Target.attachedToTarget") {
    onWorker(m.params);
  } else if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
  } else if (m.method === "Runtime.exceptionThrown") {
    console.error("page:", m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
  }
};
await new Promise((r) => (socket.onopen = r));
const call = (method, params = {}, sessionId = undefined) => new Promise((resolve) => {
  pending.set(++next, resolve);
  socket.send(JSON.stringify({ id: next, method, params, sessionId }));
});
const evaluate = async (expression, sessionId = undefined) => {
  const m = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, sessionId);
  if (m.result?.exceptionDetails) throw new Error(m.result.exceptionDetails.exception?.description);
  return m.result?.result?.value;
};

// In the worker, before it runs: every texture and buffer made is counted until it's destroyed.
const track = () => {
  const texel = (f) => (f.startsWith("r8") ? 1 : f.startsWith("rg8") || f.startsWith("r16") ? 2
    : f.startsWith("rgba16") || f.startsWith("rg32") ? 8 : f.startsWith("rgba32") ? 16 : 4);
  const live = new Map();
  self.gpuHeld = () => {
    let bytes = 0;
    const labels = {};
    for (const b of live.values()) {
      bytes += b.bytes;
      labels[b.label] = (labels[b.label] ?? 0) + b.bytes;
    }
    return { count: live.size, bytes, labels };
  };
  // A worker's WebGPU classes appear only once it asks for an adapter, so the device's are reached through it.
  const patched = new Set();
  const wrap = (proto, name, after) => {
    const original = proto[name];
    proto[name] = function (...args) {
      return after(original.apply(this, args), args[0]);
    };
  };
  const counted = (size) => (it, desc) => {
    live.set(it, { bytes: size(desc), label: desc.label ?? "" });
    const proto = Object.getPrototypeOf(it);
    if (!patched.has(proto)) {
      patched.add(proto);
      const destroy = proto.destroy;
      proto.destroy = function () {
        live.delete(this);
        return destroy.call(this);
      };
    }
    return it;
  };
  const device = (d) => {
    const proto = Object.getPrototypeOf(d);
    if (!patched.has(proto)) {
      patched.add(proto);
      wrap(proto, "createBuffer", counted((desc) => desc.size));
      wrap(proto, "createTexture", counted(textureBytes));
    }
    return d;
  };
  wrap(Object.getPrototypeOf(navigator.gpu), "requestAdapter", async (adapter) => {
    const a = await adapter;
    if (a && !patched.has(Object.getPrototypeOf(a))) {
      patched.add(Object.getPrototypeOf(a));
      wrap(Object.getPrototypeOf(a), "requestDevice", async (d) => device(await d));
    }
    return a;
  });
  function textureBytes(d) {
    const s = Array.isArray(d.size) ? d.size : [d.size.width, d.size.height ?? 1, d.size.depthOrArrayLayers ?? 1];
    let bytes = 0;
    for (let level = 0; level < (d.mipLevelCount ?? 1); level++) {
      bytes += Math.max(1, s[0] >> level) * Math.max(1, (s[1] ?? 1) >> level) * (s[2] ?? 1) * texel(d.format);
    }
    return bytes * (d.sampleCount ?? 1);
  }
};
// Each worker the page starts waits until it's watched.
onWorker = async ({ sessionId, targetInfo }) => {
  if (targetInfo.type === "worker" && /ruin_host\.js$|^blob:/.test(targetInfo.url)) {
    await evaluate(`(${track})()`, sessionId).catch((e) => console.error("worker:", e.message));
    workers.push(sessionId);
  }
  call("Runtime.runIfWaitingForDebugger", {}, sessionId);
};
await call("Runtime.enable");
await call("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: true });
await call("Page.navigate", { url: `${origin}/index.html#${sequence[0]}` });
const gpuHeld = async () => {
  const all = { count: 0, bytes: 0, labels: {} };
  for (const w of workers) {
    const h = await evaluate("self.gpuHeld()", w).catch(() => undefined);
    if (h) (all.count += h.count), (all.bytes += h.bytes), (all.labels = { ...all.labels, ...h.labels });
  }
  return all;
};
for (let i = 0; !((await gpuHeld()).count > 0); i++) {
  if (i > 300) throw new Error("the playground made no GPU textures or buffers: does Chrome have WebGPU here?");
  await new Promise((r) => setTimeout(r, 100));
}

const mib = (b) => `${(b / 2 ** 20).toFixed(1)} MiB`;
const held = [];
for (const [i, name] of sequence.entries()) {
  if (i > 0) await evaluate(`location.hash = ${JSON.stringify(name)}`);
  // Then until what it holds stops changing for three seconds: the first page is still loading its fonts and
  // images when it starts drawing, and an atlas is made when something first needs it.
  await new Promise((r) => setTimeout(r, secs * 1000));
  let h = await gpuHeld();
  for (let same = 0, waited = 0; same < 3 && waited < 30; waited++) {
    await new Promise((r) => setTimeout(r, 1000));
    const now = await gpuHeld();
    same = now.bytes === h.bytes ? same + 1 : 0;
    h = now;
  }
  held.push({ name, ...h });
  console.log(`${name.padEnd(18)} ${String(h.count).padStart(5)} textures and buffers, ${mib(h.bytes)}`);
  // With --labels, what holds it, by each texture's or buffer's label.
  if (labels) {
    for (const [label, bytes] of Object.entries(h.labels).sort((a, b) => b[1] - a[1])) {
      console.log(`    ${mib(bytes).padStart(10)}  ${label || "(no label)"}`);
    }
  }
}
socket.close();
browser.kill();
server.close();

const first = new Map();
const grew = [];
for (const h of held) {
  const before = first.get(h.name);
  if (!before) first.set(h.name, h);
  else if (h.bytes > before.bytes + SLACK) grew.push(`${h.name}: ${mib(h.bytes)}, against ${mib(before.bytes)} the first time`);
}
console.log(grew.length
  ? `a sample holds more GPU memory when shown again:\n  ${grew.join("\n  ")}`
  : "every sample shown again holds what it held the first time");
process.exit(grew.length ? 1 : 0);
