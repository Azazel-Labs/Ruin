#!/usr/bin/env node
// Uses the exported site's VR page as people do, in a pretended Quest 3 in headless Chrome, and fails when pointing,
// pressing, dragging, the thumbstick, typing, touching with a fingertip or a look doesn't do what it should on the page.
// The headset is Meta's emulator, IWER, downloaded for it (MIT, checked against its hash).
//
//   node scripts/web-vr.mjs --site site       checks a site already exported (web-draws.mjs exports one)
//
// Options: --out target/web-vr (where screenshots go), --cpu (Ruin draws on the CPU), --layers (the panel is a WebXR
// layer, by a polyfill), --iwer FILE and --polyfill FILE (iwer.min.js and webxr-layers-polyfill.min.js, not downloaded),
// --secs 120 (how long a step may take).
// Needs Chrome (CHROME names it, if it's not in the usual place). It says nothing of a real headset's speed or sharpness.
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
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
const site = path.resolve(option("--site", "site"));
const out = path.resolve(option("--out", path.join(root, "target", "web-vr")));
const local = option("--iwer", null), localPolyfill = option("--polyfill", null);
const secs = Number(option("--secs", "120"));
const cpu = args.includes("--cpu"), layers = args.includes("--layers");
fs.mkdirSync(out, { recursive: true });

// The page's own emulator, so that the two never differ.
const [, url, hash] = fs.readFileSync(path.join(site, "vr.js"), "utf8").match(/\["(https:[^"]*iwer\.min\.js)", "sha384-([^"]*)"\]/);
const script = async (url, hash, local) => {
  const code = local ? fs.readFileSync(local) : Buffer.from(await (await fetch(url)).arrayBuffer());
  if (createHash("sha384").update(code).digest("base64") !== hash) throw new Error(`${local ?? url} isn't the one expected`);
  return code.toString("utf8");
};
const iwer = await script(url, hash, local);
// WebXR Layers for it (Apache 2.0), drawn into its one layer.
const polyfill = layers ? await script("https://cdn.jsdelivr.net/npm/webxr-layers-polyfill@1.1.0/build/webxr-layers-polyfill.min.js",
  "U9JAS54ZANwyAnB0X1x+vTCo8lI1Jwyj6pR9PvZ7fv8bTmpFevn5etreOSCEgqsp", localPolyfill) : "";

// Each thing at a place of its own on the 1024 by 640 panel.
const PAGE = `<style>
  body { margin: 0; height: 100vh; overflow: hidden; font-size: 24px; background: #fff }
  button, input, #list { position: absolute; box-sizing: border-box; margin: 0 }
  #go { left: 40px; top: 40px; width: 200px; height: 60px }
  #two { left: 300px; top: 40px; width: 200px; height: 60px }
  #name { left: 40px; top: 130px; width: 400px; height: 60px }
  #list { left: 600px; top: 40px; width: 380px; height: 260px; overflow-y: auto; background: #ddd }
  #list button { position: static; display: block; width: 100%; height: 80px }
</style>
<button id="go">Go</button><button id="two">Two</button><input id="name">
<div id="list">${Array.from({ length: 12 }, (_, i) => `<button id="row${i}">Row ${i}</button>`).join("")}</div>`;
const GO = [140, 70], TWO = [400, 70], NAME = [240, 160], ROW = [790, 80], EMPTY = [240, 450];
// On a letter of Ruin's keyboard, which opens under the field.
const KEY = [360, 300];

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css",
  ".json": "application/json", ".ttf": "font/ttf", ".png": "image/png", ".webp": "image/webp", ".woff2": "font/woff2" };
const server = http.createServer((req, res) => {
  const name = decodeURIComponent(new URL(req.url, "http://x").pathname);
  const file = path.join(site, name === "/" ? "index.html" : name);
  if (!file.startsWith(site) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
    res.writeHead(404).end();
    return;
  }
  res.writeHead(200, { "content-type": types[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));

const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-web-vr-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--mute-audio", "--enable-unsafe-webgpu",
  "--enable-unsafe-swiftshader", "--window-size=1280,800", `--user-data-dir=${profile}`, "--remote-debugging-port=0",
  "about:blank"], { stdio: "ignore" });

async function devtools(address) {
  const socket = new WebSocket(address);
  await new Promise((resolve, reject) => ((socket.onopen = resolve), (socket.onerror = reject)));
  const pending = new Map(), errors = [];
  let next = 0;
  socket.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.id) {
      pending.get(m.id)?.(m);
      pending.delete(m.id);
    } else if (m.method === "Runtime.exceptionThrown") {
      errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    } else if (m.method === "Runtime.consoleAPICalled" && ["error", "warning"].includes(m.params.type)) {
      errors.push(m.params.args.map((a) => a.value ?? a.description).join(" "));
    } else if (m.method === "Log.entryAdded" && m.params.entry.level === "error") {
      errors.push(m.params.entry.text);
    }
  };
  const call = (method, params = {}) => new Promise((resolve, reject) => {
    const id = ++next;
    const timer = setTimeout(() => (pending.delete(id), reject(new Error(`no answer to ${method}`))), secs * 1000);
    pending.set(id, (m) => {
      clearTimeout(timer);
      if (m.error) reject(new Error(`${method}: ${m.error.message}`));
      else resolve(m.result);
    });
    socket.send(JSON.stringify({ id, method, params }));
  });
  const evaluate = async (expression) => {
    const r = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true, userGesture: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  return { call, evaluate, errors };
}

// In the page: a Quest 3, and what moves it.
const pretend = async (withLayers) => {
  const device = new IWER.XRDevice(IWER.metaQuest3);
  device.installRuntime({ forceInstall: true });
  if (withLayers) new WebXRLayersPolyfill();
  const { quaternion, unit, sub, cross } = await import("./vr_scene.js");
  const said = [];
  let ticked = 0;
  // Waits `n` frames, then for Ruin's answers to what they told it: they come before the second drawing's end from then.
  // The page's own frames are counted, as the polyfill calls back only who asked for one first.
  const frames = async (n) => {
    const until = async (done) => { while (!done()) await new Promise((r) => setTimeout(r, 4)); };
    const end = vr.frames + n;
    await until(() => vr.frames >= end);
    const last = ticked + 2;
    await until(() => ticked >= last);
  };
  const heard = vr.page.heard.bind(vr.page);
  vr.page.heard = (m) => {
    heard(m);
    if (m.type === "reply") said.push({ ...JSON.parse(m.json), at: performance.now() });
    if (m.type === "ticked") ticked++;
  };
  // The turn that points a thing at `from` to `to`.
  const facing = (from, to) => {
    const back = unit(sub(from, to)), right = unit(cross([0, 1, 0], back));
    return quaternion(right, cross(back, right), back);
  };
  const turn = (it, q) => it.quaternion.set(q.x, q.y, q.z, q.w);
  globalThis.test = {
    device, frames, said,
    // Points `it` from `from` to `x`, `y` on the panel, and gives its steadying time to get there.
    async aim(it, from, [x, y], wait = 45) {
      it.position.set(...from);
      turn(it, facing(from, vr.panel.at(x, y)));
      await frames(wait);
    },
    async trigger(controller, on) {
      controller.updateButtonValue("trigger", on ? 1 : 0);
      await frames(6);
    },
    // Moves a hand until its index fingertip is `z` meters in front of `x`, `y`.
    async finger(hand, [x, y], z) {
      turn(hand, facing([0.1, 1.2, 0], vr.panel.at(x, y)));
      for (let i = 0; i < 3; i++) {
        await frames(3);
        const mine = [...vr.hands.values()].find((h) => h.source?.handedness === hand.inputSource.handedness);
        const by = sub(vr.panel.at(x, y, z + mine.tip.radius), mine.tip.at);
        hand.position.set(hand.position.x + by[0], hand.position.y + by[1], hand.position.z + by[2]);
      }
      await frames(15);
    },
    // Whether something `what(reply)` is so of was said since the last time.
    took() {
      return said.splice(0);
    },
  };
};

const failures = [];
const check = (what, ok, seen) => {
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `: ${JSON.stringify(seen)}`}`);
  if (!ok) failures.push(what);
};
const clicked = (said, id) => said.some((r) => r.outcome === "activated" && r.target.endsWith(id));

let whole = null, page = null;
try {
  const portFile = path.join(profile, "DevToolsActivePort");
  for (let i = 0; !fs.existsSync(portFile) || !fs.readFileSync(portFile, "utf8").includes("\n"); i++) {
    if (i > 600) throw new Error("Chrome didn't start");
    await sleep(100);
  }
  const [port, browserPath] = fs.readFileSync(portFile, "utf8").trim().split("\n");
  whole = await devtools(`ws://127.0.0.1:${port}${browserPath}`);
  const { targetId } = await whole.call("Target.createTarget", { url: "about:blank" });
  page = await devtools(`ws://127.0.0.1:${port}/devtools/page/${targetId}`);
  await page.call("Runtime.enable");
  await page.call("Log.enable");
  await page.call("Page.enable");
  const shot = async (name) => {
    const { data } = await page.call("Page.captureScreenshot", { format: "png" });
    fs.writeFileSync(path.join(out, `${name}.png`), Buffer.from(data, "base64"));
  };
  const until = async (what, expression) => {
    const end = Date.now() + secs * 1000;
    while (!(await page.evaluate(expression).catch(() => false))) {
      if (Date.now() > end) {
        await shot("stuck");
        throw new Error(`${what} (${await page.evaluate("[document.getElementById('status').textContent, vr.page.renderer, vr.page.cpuReason, vr.page.drawn].join()")}) ${page.errors.join("\n")}`);
      }
      await sleep(200);
    }
  };
  const query = [cpu && "cpu", layers && "layers=1"].filter(Boolean).join("&");
  await page.call("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/vr.html?${query}` });
  await until("it draws nothing", "globalThis.vr?.page.drawn > 0");
  if (!cpu) await until("the GPU never took over", "vr.page.renderer === 'webgpu'");
  await sleep(500);
  await shot("window");

  await page.evaluate(iwer);
  await page.evaluate(polyfill);
  await page.evaluate(`(${pretend})(${layers})`);
  await page.evaluate("document.getElementById('vr').disabled = false, document.getElementById('vr').click()");
  await until("the headset didn't start", "!!vr.session && vr.hands.size === 2");
  await page.evaluate("test.frames(10)");
  check(layers ? "the panel is a layer" : "the room draws the panel", (await page.evaluate("vr.layers")) === layers, "not so");
  const run = (body) => page.evaluate(`(async () => {
    const { device, frames, aim, trigger, finger, took } = test;
    const right = device.controllers.right, left = device.controllers.left;
    const R = [0.2, 1.2, -0.2], L = [-0.2, 1.2, -0.2];
    ${body}
  })()`);
  // The other's laser rests off the panel: the first to be on it is the one that hovers.
  await run("await aim(left, L, [-900, 260], 1); await aim(right, R, [240, 260])");
  await shot("lounge");

  await page.evaluate(`vr.page.load("test.html", ${JSON.stringify(PAGE)})`);
  await run("await frames(30); took()");

  let r = await run(`await aim(right, R, ${JSON.stringify(GO)}); return { hit: vr.active?.hit, control: vr.page.control }`);
  check("a laser hovers a button", r.control?.endsWith("#go") && Math.hypot(r.hit.x - GO[0], r.hit.y - GO[1]) < 3, r);
  await shot("pointing");
  r = await run(`await aim(right, R, ${JSON.stringify(EMPTY)}); return vr.page.control`);
  check("and leaves it", r === null, r);
  r = await run(`await aim(right, R, ${JSON.stringify(GO)}); took(); await trigger(right, 1); await trigger(right, 0); await frames(10); return took()`);
  check("the trigger clicks it", clicked(r, "#go"), r);
  r = await run(`await trigger(right, 1); await aim(right, R, [${GO[0] + 7}, ${GO[1] + 4}], 20); await trigger(right, 0); await frames(10); return took()`);
  check("a shaking hand still clicks", clicked(r, "#go"), r);
  r = await run(`await aim(left, L, ${JSON.stringify(TWO)}); took(); await trigger(left, 1); await trigger(left, 0); await frames(10);
    return { said: took(), by: vr.active.source.handedness }`);
  check("the other hand takes over by pressing", clicked(r.said, "#two") && r.by === "left", r);

  // Dragged up 200 pixels, the list has a lower row under the laser than the first.
  r = await run(`await aim(left, L, ${JSON.stringify(EMPTY)}); await aim(right, R, [${ROW[0]}, 260]); await trigger(right, 1);
    for (let y = 250; y >= 60; y -= 10) await aim(right, R, [${ROW[0]}, y], 2);
    await frames(30); await trigger(right, 0); await frames(60); took();
    await aim(right, R, ${JSON.stringify(ROW)}); return vr.page.control`);
  check("a drag scrolls a list", /#row[1-9]/.test(r ?? ""), r);
  const before = Number(r?.match(/#row(\d+)/)?.[1]);
  r = await run(`right.updateAxes("thumbstick", 0, 1); await frames(20); right.updateAxes("thumbstick", 0, 0); await frames(20);
    await aim(right, R, [${ROW[0]}, ${ROW[1] + 1}]); return vr.page.control`);
  check("the thumbstick scrolls it farther", Number(r?.match(/#row(\d+)/)?.[1]) > before, { before, r });

  r = await run(`await aim(right, R, ${JSON.stringify(NAME)}); await trigger(right, 1); await trigger(right, 0); await frames(60); return took()`);
  await shot("keyboard");
  r = await run(`took(); await aim(right, R, ${JSON.stringify(KEY)}); return { control: vr.page.control, high: vr.page.high }`);
  check("a field opens Ruin's keyboard", r.control?.includes("ruin-key"), r);
  r = await run(`took(); await trigger(right, 1); await trigger(right, 0); await frames(10); return took()`);
  check("the laser types on it", r.some((x) => x.outcome === "edited" && x.value), r);

  // With a hand: the page close by, touched.
  await page.evaluate(`vr.page.load("test.html", ${JSON.stringify(PAGE)})`);
  r = await run(`await frames(30); vr.page.onactivated("button#closer"); await frames(90);
    return Math.hypot(vr.panel.center[0], vr.panel.center[1] - device.position.y, vr.panel.center[2] - device.position.z)`);
  check("the panel comes close", Math.abs(r - 0.45) < 0.02, r);
  // The other hand is out of the way: the fingertip nearest the panel is the one that hovers.
  r = await run(`device.primaryInputMode = "hand"; device.hands.left.position.set(-0.6, 0.9, 0.2); await frames(20); const hand = device.hands.right; took();
    await finger(hand, ${JSON.stringify(GO)}, 0.03); const over = vr.page.control, near = [...vr.hands.values()].filter((h) => h.near).map((h) => h.tipOn);
    return { over, near }`);
  check("a fingertip hovers before it touches", r.over?.endsWith("#go") && r.near.length > 0, r);
  await shot("touching");
  r = await run(`const hand = device.hands.right; await finger(hand, ${JSON.stringify(GO)}, -0.01); await finger(hand, ${JSON.stringify(GO)}, 0.03);
    await frames(10); return took()`);
  check("and clicks by touching", clicked(r, "#go"), r);
  r = await run(`const hand = device.hands.right; hand.position.set(0.3, 1.1, 0.1); vr.page.onactivated("button#farther"); await frames(120);
    await aim(hand, [0.2, 1.2, -0.2], ${JSON.stringify(TWO)}, 80); took();
    const it = vr.active; const seen = { kind: it?.kind, hit: it?.hit && [it.hit.x, it.hit.y], control: vr.page.control };
    hand.updatePinchValue(1); await frames(10); hand.updatePinchValue(0); await frames(20); return { ...seen, said: took() }`);
  check("a pinch clicks from afar", r.kind === "hand" && clicked(r.said, "#two"), r);
  await shot("hand");

  // Turning the head. A look is timed, not counted in frames, which a slow machine has few of.
  r = await run(`document.getElementById("look").checked = true; took(); const at = [device.position.x, device.position.y, device.position.z];
    await aim(device, at, ${JSON.stringify(GO)}, 1);
    for (const end = performance.now() + 20000; performance.now() < end && !test.said.some((r) => r.outcome === "activated");) await frames(5);
    return took()`);
  const looked = r.find((s) => s.control?.endsWith("#go"))?.at, pressed = r.find((s) => clicked([s], "#go"))?.at;
  check("a look presses after a moment", pressed - looked > 800, r);
  r = await run("for (const end = performance.now() + 2000; performance.now() < end;) await frames(5); return took()");
  check("and only once", !clicked(r, "#go"), r);
  await page.evaluate("document.getElementById('look').checked = false");

  await page.evaluate("vr.session.end()");
  await sleep(500);
  r = await page.evaluate("({ session: !!vr.session, drawn: vr.page.drawn })");
  check("leaving goes back to the window", !r.session, r);
  check("no errors", !page.errors.length, page.errors);
} catch (e) {
  failures.push(e.message);
  console.log(`FAIL ${[e.stack, ...(page?.errors ?? [])].join("\n")}`);
}
await Promise.race([whole?.call("Browser.close").catch(() => {}), sleep(5000)]);
browser.kill();
server.close();
try {
  fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
} catch {
  // Chrome still holds it: the system clears it away some day.
}
console.log(failures.length ? `${failures.length} didn't work in VR` : "the page works in VR");
process.exit(failures.length ? 1 : 0);
