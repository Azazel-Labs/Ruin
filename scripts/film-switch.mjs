#!/usr/bin/env node
// Opens the site's two pages of the film in headless Chrome and changes from one to the other, as scripts/film.py lets a
// visitor do: by the list in the site's menu, and by a right click. Fails when that opens the wrong page or another
// moment of the film, or when a page asks for a file that isn't there. Each film's own check.mjs has played it before this.
//
//   node scripts/film-switch.mjs site [--out DIR]
//
// --out keeps pictures. Needs Chrome (CHROME names it, if it's not in the usual place).
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";

const args = process.argv.slice(2), at = args.indexOf("--out");
const out = at < 0 ? null : path.resolve(args.splice(at, 2)[1]);
const site = path.resolve(args[0] ?? "site");
if (out) fs.mkdirSync(out, { recursive: true });
const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const wrong = [];
const expect = (ok, what) => {
  console.log(`${ok ? "ok" : "WRONG"}: ${what}`);
  if (!ok) wrong.push(what);
};
const server = http.createServer((request, response) => {
  const name = decodeURIComponent(new URL(request.url, "http://site").pathname).slice(1);
  const file = path.join(site, name.endsWith("/") ? `${name}index.html` : name);
  if (!file.startsWith(site + path.sep) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
    if (name !== "favicon.ico") wrong.push(`${name} isn't on the site`);
    return response.writeHead(404).end();
  }
  response.writeHead(200, { "Content-Type": file.endsWith(".html") ? "text/html; charset=utf-8" : "application/octet-stream", "Cache-Control": "no-store" });
  response.end(fs.readFileSync(file));
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const root = `http://127.0.0.1:${server.address().port}`;

const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-film-switch-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--mute-audio", `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"], { stdio: "ignore" });
try {
  const ports = path.join(profile, "DevToolsActivePort");
  for (let i = 0; !fs.existsSync(ports) || !fs.readFileSync(ports, "utf8").includes("\n"); i++) {
    if (i > 600) throw new Error("Chrome didn't start");
    await sleep(100);
  }
  const target = (await (await fetch(`http://127.0.0.1:${fs.readFileSync(ports, "utf8").split("\n")[0]}/json`)).json()).find((t) => t.type === "page");
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => ((socket.onopen = resolve), (socket.onerror = reject)));
  const pending = new Map();
  let next = 0;
  socket.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.id) pending.get(m.id)?.(m);
    else if (m.method === "Runtime.exceptionThrown") wrong.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
  };
  const call = (method, params = {}) => new Promise((resolve, reject) => {
    pending.set(++next, (m) => (m.error ? reject(new Error(`${method}: ${m.error.message}`)) : resolve(m.result)));
    socket.send(JSON.stringify({ id: next, method, params }));
  });
  const evaluate = async (expression) => (await call("Runtime.evaluate", { expression, returnByValue: true })).result.value;
  const mouse = async (x, y, button) => {
    for (const type of ["mousePressed", "mouseReleased"]) await call("Input.dispatchMouseEvent", { type, x, y, button, clickCount: 1 });
  };
  // Waits for the film to be there, at this page, and says at which second of it.
  const film = async (page) => {
    for (let i = 0; i < 900; i++) {
      if (await evaluate(`location.pathname === "/${page}" && !!globalThis.player?.time && !document.getElementById("loading")`)) return evaluate("player.time()");
      await sleep(100);
    }
    throw new Error(`the film at ${page} didn't start: the page is ${await evaluate("location.href")}`);
  };
  const picture = async (name) => out && fs.writeFileSync(path.join(out, `${name}.png`), Buffer.from((await call("Page.captureScreenshot", { format: "png" })).data, "base64"));
  const shown = () => evaluate('document.getElementById("film-version").selectedOptions[0].textContent');
  const open = () => evaluate('document.getElementById("film-versions").matches(":popover-open")');

  await call("Runtime.enable");
  await call("Page.enable");
  await call("Page.addScriptToEvaluateOnNewDocument", { source: 'Object.defineProperty(Navigator.prototype, "gpu", { get: () => undefined });' });
  await call("Emulation.setDeviceMetricsOverride", { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false });
  const version = fs.readFileSync(path.join(site, "film/version.txt"), "utf8").trim();

  await call("Page.navigate", { url: `${root}/film/#1:23` });
  expect(Math.abs((await film("film/")) - 83) < 0.1, "the film opens where its address says");
  expect((await shown()) === `Ruin ${version}`, `film/ says that Ruin ${version} plays it`);
  await picture("release");
  await evaluate('{ const list = document.getElementById("film-version"); list.value = "main/"; list.dispatchEvent(new Event("change")); }');
  expect(Math.abs((await film("film/main/")) - 83) < 0.1, "the list opens main's at the same moment");
  expect((await shown()) === "Ruin main", "film/main/ says that main plays it");

  await mouse(500, 300, "right");
  expect(await open(), "a right click on the film opens the two");
  await picture("right-click");
  await mouse(900, 500, "left");
  expect(!(await open()) && !(await evaluate("player.playing()")), "a press beside them closes them, and doesn't start the film");
  await mouse(500, 300, "right");
  const at = JSON.parse(await evaluate('JSON.stringify(document.querySelector("#film-versions button").getBoundingClientRect())'));
  await mouse(at.x + 40, at.y + at.height / 2, "left");
  expect(Math.abs((await film("film/")) - 83) < 0.1, "the first of them opens the release's, at the same moment");

  for (const [name, width, height] of [["phone", 390, 760], ["phone-sideways", 844, 390], ["narrow", 700, 700]]) {
    await call("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 2, mobile: name !== "narrow" });
    await sleep(500);
    const wide = await evaluate("document.documentElement.scrollWidth <= innerWidth && document.getElementById('film-version').getBoundingClientRect().right <= innerWidth");
    expect(wide, `on a screen ${width} wide the menu has room for the list`);
    await picture(name);
  }
} catch (e) {
  wrong.push(e.stack);
} finally {
  browser.kill();
  server.close();
}
if (wrong.length) {
  console.error(`changing between the films is broken:\n  ${wrong.join("\n  ")}`);
  process.exit(1);
}
process.exit(0);
