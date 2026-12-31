#!/usr/bin/env node
// Uses the guide in Chrome as Meta says to test an app for its glasses: 600 by 600 pixels, with arrow keys, Enter and Back,
// and the browser's own moving of the focus on. It goes through every constellation and its star, comparing each pixel that
// Chrome shows with the pictures `cargo test` drew, sees that nothing runs at rest, and opens it again with no network.
//
// First `cargo test` and `node build.mjs ray-ban`. CHROME names the browser, if it's not in the usual place. With `--film`
// it compares nothing, and saves what's shown, 10 times a second, in target/film-ray-ban, for scripts/webp-anim.py.
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { gzipSync } from "node:zlib";
import { becomes, film, ppm, save, screens, sleep, unpng } from "../check.mjs";
import { serve } from "../serve.mjs";

const SIZE = 600;
const dist = new URL("../dist/ray-ban/", import.meta.url);
// What Meta asks of an app's first load.
const files = readdirSync(dist);
const weight = files.reduce((n, f) => n + gzipSync(readFileSync(new URL(f, dist))).length, 0);
if (weight > 300 * 1024 || files.length >= 15) throw new Error(`${weight} bytes in ${files.length} files is too much`);

const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium",
].find(existsSync);
if (!chrome) throw new Error("no Chrome: set CHROME to it");
const profile = mkdtempSync(path.join(tmpdir(), "stargazer-"));
const site = await serve("ray-ban");
const program = spawn(chrome, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`,
  "--enable-spatial-navigation", "--force-color-profile=srgb", "--hide-scrollbars", "--no-first-run",
  ...(process.env.CI ? ["--no-sandbox"] : []), "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
const port = await new Promise((done, fail) => {
  let said = "";
  program.stderr.on("data", (d) => {
    const m = /ws:\/\/127\.0\.0\.1:(\d+)\//.exec((said += d));
    if (m) done(m[1]);
  });
  program.on("exit", () => fail(new Error(`Chrome ended: ${said}`)));
});
const page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page");
const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((done) => socket.addEventListener("open", done));
const waiting = new Map();
const errors = [];
let loaded = () => {};
/** The newest frame Chrome drew, while it's filmed. */
let cast;
socket.addEventListener("message", ({ data }) => {
  const m = JSON.parse(data);
  if (m.id) waiting.get(m.id)(m);
  else if (m.method === "Page.loadEventFired") loaded();
  else if (m.method === "Page.screencastFrame") {
    cast = m.params.data;
    send("Page.screencastFrameAck", { sessionId: m.params.sessionId });
  }
  else if (m.method === "Runtime.exceptionThrown") errors.push(m.params.exceptionDetails.exception?.description ?? "an error");
  else if (m.method === "Log.entryAdded" && m.params.entry.level === "error") errors.push(m.params.entry.text);
});
let id = 0;
async function send(method, params = {}) {
  const m = await new Promise((done) => {
    waiting.set(++id, done);
    socket.send(JSON.stringify({ id, method, params }));
  });
  if (m.error) throw new Error(`${method}: ${m.error.message}`);
  return m.result;
}
async function tell(expression) {
  const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
  return result.value;
}

/** What Chrome shows, not only what's in the canvas. */
const shown = async () => rgb((await send("Page.captureScreenshot", { format: "png" })).data);

function rgb(png) {
  const { width, height, pixels } = unpng(Buffer.from(png, "base64"));
  if (width !== SIZE || height !== SIZE) throw new Error(`${width} by ${height}`);
  const out = Buffer.alloc(SIZE * SIZE * 3);
  for (let i = 0; i < SIZE * SIZE; i++) pixels.copy(out, i * 3, i * 4, i * 4 + 3);
  return out;
}

const KEYS = { ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Enter: 13 };
async function hand(key) {
  // Back is the glasses' own, and does this.
  if (key === "Back") return void (await tell("history.back()"));
  const what = { key, code: key, windowsVirtualKeyCode: KEYS[key] };
  await send("Input.dispatchKeyEvent", { type: "keyDown", ...what, ...(key === "Enter" ? { text: "\r" } : {}) });
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...what });
}

async function check() {
  const all = screens("ray-ban");
  const see = async ({ name, file, light }) => {
    const want = ppm(light, SIZE, SIZE);
    const off = async () => {
      const now = await shown();
      let n = 0;
      // A sine differs in its last digit from one system to another, so a color may by one.
      for (let i = 0; i < want.length; i += 3) n += [0, 1, 2].some((c) => Math.abs(now[i + c] - want[i + c]) > 1);
      return n;
    };
    await becomes(file, off, async () => save("ray-ban", file, SIZE, SIZE, await shown()));
    const says = await tell("document.getElementById('says').textContent");
    if (!says.startsWith(`${name}. `)) throw new Error(`a screen reader is told "${says}" for ${name}`);
  };
  for (const [i, screen] of all.entries()) {
    if (i > 0) await hand(i % 2 ? "Enter" : i % 4 ? "ArrowRight" : "ArrowDown");
    await see(screen);
  }
  // Out of a star by a pinch, by Back, and by going on.
  await hand("Enter");
  await see(all[8]);
  await hand("Enter");
  await see(all[9]);
  await hand("Back");
  await see(all[8]);
  await hand("ArrowLeft");
  await see(all[6]);
  await hand("Enter");
  await see(all[7]);
  await hand("ArrowUp");
  await see(all[4]);
  // The glasses keep five steps of history at most, and each star took one and gave it back.
  const steps = await tell("history.length");
  if (steps > 3) throw new Error(`${steps} steps of history`);
  const frames = await tell(`new Promise((done) => {
    const real = requestAnimationFrame;
    let asked = 0;
    window.requestAnimationFrame = (f) => (asked++, real(f));
    setTimeout(() => (window.requestAnimationFrame = real, done(asked)), 1000);
  })`);
  if (frames) throw new Error(`it asked for ${frames} frames while nothing moved`);
  await tell("navigator.serviceWorker.ready.then(() => 0)");
  await site.close();
  const again = new Promise((done) => (loaded = done));
  await send("Page.reload");
  await again;
  await see(all[0]);
  console.log("it opens with no network");
  if (errors.length) throw new Error(errors.join("\n"));
}

let failed;
try {
  for (const domain of ["Page", "Runtime", "Log"]) await send(`${domain}.enable`);
  await send("Emulation.setDeviceMetricsOverride", { width: SIZE, height: SIZE, deviceScaleFactor: 1, mobile: false });
  const open = new Promise((done) => (loaded = done));
  await send("Page.navigate", { url: site.address });
  await open;
  if (process.argv.includes("--film")) {
    await send("Page.startScreencast", { format: "png", maxWidth: SIZE, maxHeight: SIZE });
    while (!cast || !rgb(cast).some((v) => v > 0)) await sleep(20);
    await film("film-ray-ban", SIZE, SIZE, () => cast, rgb, hand, [[null, 28], ["Enter", 32], ["ArrowRight", 30], ["ArrowRight", 30],
      ["Enter", 32], ["ArrowRight", 30], ["ArrowRight", 34], ["Enter", 32], ["ArrowRight", 4]]);
  } else await check();
} catch (e) {
  failed = e;
}
const ended = new Promise((done) => program.once("exit", done));
program.kill();
await ended;
site.close();
await sleep(200);
rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
if (failed) throw failed;
process.exit();
