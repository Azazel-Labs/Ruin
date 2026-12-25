#!/usr/bin/env node
// Has headless Chrome draw every line of crates/ruin/fonts/axes/cases.txt, text in a test font with an @font-face
// rule's descriptors and a style, and writes what it measured after the line's `=>`: see the file's top.
//
//   node scripts/measure-fonts.mjs            measures every line
//   node scripts/measure-fonts.mjs --check    fails when Chrome draws one otherwise than what's written
//
// Needs Chrome (CHROME names it, if it's not in the usual place). Run it after adding a line.
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const check = process.argv.includes("--check");
const fonts = path.join(root, "crates", "ruin", "fonts", "axes");
const written = path.join(fonts, "cases.txt");
const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");

// In the page: the box of the text, and where the ink of a screenshot of it is.
const measure = async (png) => {
  const box = document.getElementById("t").getBoundingClientRect();
  const image = new Image();
  image.src = `data:image/png;base64,${png}`;
  await image.decode();
  const canvas = new OffscreenCanvas(image.width, image.height);
  const context = canvas.getContext("2d");
  context.drawImage(image, 0, 0);
  const { data } = context.getImageData(0, 0, canvas.width, canvas.height);
  let [left, top, right, bottom, ink] = [Infinity, Infinity, -Infinity, -Infinity, 0];
  for (let y = 0; y < canvas.height; y++) {
    for (let x = 0; x < canvas.width; x++) {
      const v = (255 - data[(y * canvas.width + x) * 4 + 1]) / 255;
      ink += v;
      if (v < 0.5) continue;
      [left, top] = [Math.min(left, x), Math.min(top, y)];
      [right, bottom] = [Math.max(right, x + 1), Math.max(bottom, y + 1)];
    }
  }
  const num = (v) => String(Math.round(v * 100) / 100);
  const edges = [left - box.x, top - box.y, right - box.x, bottom - box.y];
  return `${num(box.width)} ${num(box.height)} | ${edges.map(num).join(" ")} | ${Math.round(ink)}`;
};

const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-fonts-"));
const browser = spawn(chrome, ["--headless", "--no-sandbox", "--hide-scrollbars", "--force-device-scale-factor=1",
  "--window-size=1000,500", `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"],
  { stdio: "ignore" });
const port = path.join(profile, "DevToolsActivePort");
for (let i = 0; i < 100 && !fs.existsSync(port); i++) await new Promise((r) => setTimeout(r, 100));
const [number] = fs.readFileSync(port, "utf8").split("\n");
const page = (await (await fetch(`http://127.0.0.1:${number}/json`)).json()).find((t) => t.type === "page");
const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((resolve, reject) => ((socket.onopen = resolve), (socket.onerror = reject)));
const pending = new Map();
let next = 0;
socket.onmessage = (e) => {
  const m = JSON.parse(e.data);
  pending.get(m.id)?.(m);
};
const call = (method, params = {}) => new Promise((resolve, reject) => {
  const id = ++next;
  pending.set(id, (m) => (m.error ? reject(new Error(m.error.message)) : resolve(m.result)));
  socket.send(JSON.stringify({ id, method, params }));
});
const evaluate = async (expression) => {
  const r = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
  return r.result.value;
};

const font = fs.readFileSync(path.join(fonts, "Axes.ttf")).toString("base64");
const lines = fs.readFileSync(written, "utf8").split("\n");
const { frameTree } = await call("Page.getFrameTree");
let changed = 0;
for (const [i, line] of lines.entries()) {
  if (!line.includes("=>") || line.startsWith("#")) continue;
  const [asked] = line.split("=>");
  const [descriptors, style, text] = asked.replace(/^!/, "").split("|").map((s) => s.trim());
  const html = `<!doctype html><style>
    @font-face { font-family: F; src: url(data:font/ttf;base64,${font}); ${descriptors} }
    body { margin: 0; background: #fff }
    #t { position: absolute; left: 100px; top: 150px; font: 100px F; white-space: pre; ${style} }
    </style><div id=t>${text}</div>`;
  await call("Page.setDocumentContent", { frameId: frameTree.frame.id, html });
  await evaluate("document.fonts.ready.then(() => new Promise((r) => requestAnimationFrame(() => r())))");
  const { data } = await call("Page.captureScreenshot", { format: "png" });
  const now = `${asked.trimEnd()} => ${await evaluate(`(${measure})(${JSON.stringify(data)})`)}`.trimStart();
  if (now !== line.trimStart()) {
    changed++;
    if (check) console.log(`- ${line}\n+ ${now}`);
  }
  lines[i] = line.startsWith(" ") ? ` ${now}` : now;
}
browser.kill();
await new Promise((r) => browser.once("exit", r));
fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
if (check && changed) process.exit(1);
if (!check) fs.writeFileSync(written, lines.join("\n"));
console.log(`${changed} lines changed`);
