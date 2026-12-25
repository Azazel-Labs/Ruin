#!/usr/bin/env node
// Has headless Chrome draw every line of the lists of cases in crates/ruin/fonts/axes, palettes and emoji,
// text in a test font with a page's rules and a style, and writes what it measured after the line's `=>`: see their tops.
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
const fonts = path.join(root, "crates", "ruin", "fonts");
const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");

// In the page: a screenshot of it, `png`, as pixels, and the text's box.
const pixels = async (png) => {
  const box = document.getElementById("t").getBoundingClientRect();
  const image = new Image();
  image.src = `data:image/png;base64,${png}`;
  await image.decode();
  const canvas = new OffscreenCanvas(image.width, image.height);
  const context = canvas.getContext("2d");
  context.drawImage(image, 0, 0);
  const { width, height, data } = context.getImageData(0, 0, canvas.width, canvas.height);
  return { box, width, height, data };
};

// The box of the text, and where its ink is.
const ink = ({ box, width, height, data }) => {
  let [left, top, right, bottom, sum] = [Infinity, Infinity, -Infinity, -Infinity, 0];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const v = (255 - data[(y * width + x) * 4 + 1]) / 255;
      sum += v;
      if (v < 0.5) continue;
      [left, top] = [Math.min(left, x), Math.min(top, y)];
      [right, bottom] = [Math.max(right, x + 1), Math.max(bottom, y + 1)];
    }
  }
  const num = (v) => String(Math.round(v * 100) / 100);
  const edges = [left - box.x, top - box.y, right - box.x, bottom - box.y];
  return `${num(box.width)} ${num(box.height)} | ${edges.map(num).join(" ")} | ${Math.round(sum)}`;
};

// The colors in the middle of the box's left half and of its right half.
const halves = ({ box, width, data }) => [0.25, 0.75].map((x) => {
  const at = (Math.round(box.y + box.height / 2) * width + Math.round(box.x + box.width * x)) * 4;
  return `#${[...data.slice(at, at + 3)].map((v) => v.toString(16).padStart(2, "0")).join("")}`;
}).join(" ");

// The color most of what's drawn is in, by its red, green and blue's first digits: `none` for nothing.
const color = ({ width, height, data }) => {
  const counts = new Map();
  for (let i = 0; i < width * height * 4; i += 4) {
    const name = `#${[...data.slice(i, i + 3)].map((v) => (v >> 4).toString(16)).join("")}`;
    counts.set(name, (counts.get(name) ?? 0) + 1);
  }
  counts.delete("#fff");
  return [...counts].sort((a, b) => b[1] - a[1])[0]?.[0] ?? "none";
};

const url = (font) => `url(data:font/ttf;base64,${fs.readFileSync(path.join(fonts, font)).toString("base64")})`;

const withRules = (size) => (src, [rules, style]) => `<!doctype html><style>
  @font-face { font-family: F; src: ${src} }
  ${rules.replaceAll("url(f.ttf)", src)}
  body { margin: 0; background: #fff }
  #t { position: absolute; left: 100px; top: 150px; font: ${size}px F; ${style} }
  </style><div id=t>a</div>`;

const suites = [
  {
    cases: "axes/cases.txt",
    font: "axes/Axes.ttf",
    page: (src, [descriptors, style, text]) => `<!doctype html><style>
      @font-face { font-family: F; src: ${src}; ${descriptors.replace("url(inter.ttf)", url("InterVariable.ttf"))} }
      @font-face { font-family: G; src: ${url("emoji/Plain.ttf")} }
      @font-face { font-family: H; src: ${src} }
      @font-face { font-family: I; src: ${/family:(F,)?I/.test(style) ? url("InterVariable.ttf") : "local(none)"} }
      body { margin: 0; background: #fff }
      #t { position: absolute; left: 100px; top: 150px; font: 100px F; white-space: pre; ${style} }
      </style><div id=t>${text}</div>`,
    read: ink,
  },
  { cases: "axes/alternates.txt", font: "axes/Axes.ttf", page: withRules(100), read: ink },
  { cases: "axes/matching.txt", font: "axes/Axes.ttf", page: withRules(100), read: ink },
  { cases: "palettes/cases.txt", font: "palettes/Palettes.ttf", page: withRules(40), read: halves },
  {
    cases: "emoji/cases.txt",
    font: "emoji/Emoji.ttf",
    page: (src, [style, text]) => `<!doctype html><style>
      @font-face { font-family: E; src: ${src} }
      @font-face { font-family: P; src: ${url("emoji/Plain.ttf")} }
      body { margin: 0; background: #fff }
      #t { position: absolute; left: 100px; top: 150px; font: 100px E, P; color: #f0f; ${style} }
      </style><div id=t>${text}</div>`,
    read: color,
  },
];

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

const { frameTree } = await call("Page.getFrameTree");
let changed = 0;
for (const { cases, font, page, read } of suites) {
  const file = path.join(fonts, cases);
  const src = url(font);
  const lines = fs.readFileSync(file, "utf8").split("\n");
  for (const [i, line] of lines.entries()) {
    if (!line.includes("=>") || line.startsWith("#")) continue;
    const [asked] = line.split("=>");
    const html = page(src, asked.replace(/^!/, "").split("|").map((s) => s.trim()));
    await call("Page.setDocumentContent", { frameId: frameTree.frame.id, html });
    await evaluate("document.fonts.ready.then(() => new Promise((r) => requestAnimationFrame(() => r())))");
    const { data } = await call("Page.captureScreenshot", { format: "png" });
    const got = await evaluate(`(${pixels})(${JSON.stringify(data)}).then(${read})`);
    const now = `${asked.trimEnd()} => ${got}`;
    if (now === line) continue;
    changed++;
    if (check) console.log(`- ${line}\n+ ${now}`);
    lines[i] = now;
  }
  if (!check) fs.writeFileSync(file, lines.join("\n"));
}
browser.kill();
await new Promise((r) => browser.once("exit", r));
fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
if (check && changed) process.exit(1);
console.log(`${changed} lines changed`);
