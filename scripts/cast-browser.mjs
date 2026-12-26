#!/usr/bin/env node
// Opens a page that Ruin shows elsewhere (`ruin::cast::Host`) in headless Chrome, as OBS has it, and fails when the
// browser's player (crates/ruin/src/cast/player.js) doesn't show it: what's in the page and where, its changes as they
// come, what must not come, an animation in step for someone who comes late, a button used from the browser, and the page
// going away and coming back with the app.
//
//   node scripts/cast-browser.mjs            builds and runs the sample overlay (crates/ruin/examples/cast)
//
// Options: --out target/cast-browser (where the screenshots go), --program FILE (the sample, already built). Needs Chrome
// (CHROME names it, if it's not in the usual place).
import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const option = (name, fallback) => (args.includes(name) ? args[args.indexOf(name) + 1] : fallback);
const out = path.resolve(option("--out", path.join(root, "target", "cast-browser")));
fs.mkdirSync(out, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let program = option("--program", null);
if (!program) {
  const list = ["build", "-p", "ruin", "--example", "cast_overlay", "--features", "cast", "--message-format=json"];
  const built = spawnSync("cargo", list, { cwd: root, stdio: ["ignore", "pipe", "inherit"], maxBuffer: 1 << 28 });
  if (built.status !== 0) process.exit(1);
  const lines = built.stdout.toString().split("\n").filter((l) => l.startsWith("{")).map((l) => JSON.parse(l));
  program = lines.find((l) => l.target?.name === "cast_overlay" && l.executable).executable;
}

const children = [];
async function start(port) {
  const app = spawn(program, ["--port", port, "--asks"], { stdio: ["ignore", "pipe", "inherit"] });
  children.push(app);
  const line = await new Promise((r) => app.stdout.once("data", (d) => r(d.toString())));
  return { app, url: line.match(/http:\S+/)[0] };
}

const usual = {
  win32: ["C:/Program Files/Google/Chrome/Application/chrome.exe"],
  darwin: ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"],
  linux: ["/usr/bin/google-chrome", "/usr/bin/chromium", "/opt/pw-browsers/chromium"],
}[process.platform];
const chrome = process.env.CHROME ?? usual.find((p) => fs.existsSync(p));
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "cast-browser-"));
const flags = ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run",
  ...(process.platform === "linux" ? ["--no-sandbox"] : []), "about:blank"];
const browser = spawn(chrome, flags, { stdio: ["ignore", "ignore", "pipe"] });
children.push(browser);
const base = await new Promise((r) => {
  let said = "";
  browser.stderr.on("data", (d) => {
    said += d;
    const at = said.match(/ws:\/\/([^/]+)\//);
    if (at) r(`http://${at[1]}`);
  });
});

const problems = [];
async function open(url, width, height) {
  const tab = await fetch(`${base}/json/new?about:blank`, { method: "PUT" }).then((r) => r.json());
  const socket = new WebSocket(tab.webSocketDebuggerUrl);
  await new Promise((r) => (socket.onopen = r));
  const answers = new Map();
  let id = 0;
  const call = (method, params = {}) =>
    new Promise((r) => (answers.set(++id, r), socket.send(JSON.stringify({ id, method, params }))));
  socket.onmessage = (message) => {
    const m = JSON.parse(message.data);
    answers.get(m.id)?.(m.result ?? m.error);
    if (m.method === "Runtime.exceptionThrown") problems.push(m.params.exceptionDetails.exception?.description);
    // A page blocked by its own policy says so here.
    if (m.method === "Log.entryAdded" && m.params.entry.source === "security") problems.push(m.params.entry.text);
  };
  await call("Runtime.enable");
  await call("Log.enable");
  await call("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await call("Emulation.setDefaultBackgroundColorOverride", { color: { r: 0, g: 0, b: 0, a: 0 } });
  await call("Page.navigate", { url });
  // Runs in the page Ruin's player made, which is in a frame of the one OBS opens.
  const page = async (code) => {
    const expression = `(() => { const page = document.querySelector("iframe")?.contentDocument;
      if (!page) return null; const id = (i) => page.getElementById(i); return (${code}); })()`;
    const { result, exceptionDetails } = await call("Runtime.evaluate", { expression, returnByValue: true });
    if (exceptionDetails) return null;
    return result.value;
  };
  const shot = async (name) => {
    const { data } = await call("Page.captureScreenshot", { format: "png" });
    fs.writeFileSync(path.join(out, name), Buffer.from(data, "base64"));
  };
  return { call, page, shot };
}

const check = (what, fine, has) => {
  console.log(`${fine ? "ok  " : "FAIL"} ${what}${fine ? "" : `: ${JSON.stringify(has)}`}`);
  if (!fine) problems.push(what);
};
async function until(what, look, fine, secs = 20) {
  let has;
  for (let i = 0; i < secs * 10; i++) {
    has = await look();
    if (fine(has)) break;
    await sleep(100);
  }
  check(what, fine(has), has);
  return has;
}

try {
  const first = await start("0");
  // Half the size the page is laid out at: it's scaled to fit.
  const obs = await open(first.url, 960, 540);
  const count = () => obs.page(`Number.parseInt(id("count").textContent)`);
  await until("the page comes", count, (n) => n >= 0);
  await until("its changes come", count, (n) => n >= 6, 40);
  check("four alerts at most", (await obs.page(`id("alerts").children.length`)) === 4);
  const bar = await obs.page(`id("bar").getAttribute("style")`);
  check("an attribute follows", /^width: \d+%$/.test(bar), bar);
  const secret = await obs.page(`page.documentElement.innerHTML.includes("Only the streamer")`);
  check("what's private stays", secret === false, secret);
  const box = await obs.page(`(({ left, bottom, width }) => [left, bottom, width])(id("goal").getBoundingClientRect())`);
  check("the goal is where it is", JSON.stringify(box) === "[32,1048,466]", box);
  const scale = await obs.page(`page.defaultView.frameElement.getBoundingClientRect().width`);
  check("the page fits the source", scale === 960, scale);
  await obs.shot("overlay.png");

  const phone = await open(first.url, 480, 270);
  await until("another viewer comes late", () => phone.page(`id("alerts").children.length`), (n) => n === 4);
  const glow = `(() => { const { currentTime } = page.getAnimations().find((a) => a.animationName === "glow");
    return [currentTime, Date.now()]; })()`;
  const [[a, at], [b, bt]] = [await obs.page(glow), await phone.page(glow)];
  const apart = Math.abs(b - bt - (a - at));
  check("its animations are in step", apart < 250, apart);

  const before = await count();
  // A click where the button is, on the page that's scaled.
  const [x, y] = await obs.page(`(({ left, top }) => [(left + 20) / 2, (top + 10) / 2])(id("more").getBoundingClientRect())`);
  for (const type of ["mousePressed", "mouseReleased"]) {
    for (let i = 0; i < 1; i++) await obs.call("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
  }
  await until("the button works from there", count, (n) => n > before, 2);

  first.app.kill();
  await until("the page goes when the app does", () => obs.page(`page.body.children.length`), (n) => n === 0);
  await start(new URL(first.url).port);
  await until("and comes back with it", count, (n) => n >= 0, 40);
} finally {
  for (const child of children) child.kill();
}
if (problems.length > 0) {
  console.log(problems.join("\n"));
  process.exit(1);
}
process.exit(0);
