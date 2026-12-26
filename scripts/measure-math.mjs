#!/usr/bin/env node
// Lays out the pages in conform/math in headless Chrome and writes where it put every box to
// conform/math/expected/math.txt, a line for each page as conform/taffy's are written:
//
//   <page>__border_box_ltr 0 <box>
//
// where a box is `x,y,w,h`, from the nearest positioned element it's in, followed by its children's in brackets.
//
//   node scripts/measure-math.mjs            measures every page
//   node scripts/measure-math.mjs --check    fails when Chrome lays one out otherwise than what's written
//
// Needs Chrome (CHROME names it, if it's not in the usual place). Run it after adding a page, then
// `cargo run -p ruin-conform --release -- --bless`.
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const check = process.argv.includes("--check");
const pages = path.join(root, "conform", "math", "test_fixtures", "math");
const written = path.join(root, "conform", "math", "expected", "math.txt");
const names = fs.readdirSync(pages).filter((n) => n.endsWith(".html")).map((n) => n.slice(0, -5)).sort();

// In the browser: every page in a frame of the size the suite lays out in, once its fonts are there.
const measureAll = async (names) => {
  const num = (v) => String(Math.round(v * 1000) / 1000 || 0);
  const measure = (view, e, parent) => {
    const r = e.getBoundingClientRect();
    const own = view.getComputedStyle(e).position === "static" ? parent : r;
    const kids = [...e.children].map((k) => measure(view, k, own));
    const box = [r.x - parent.x, r.y - parent.y, r.width, r.height].map(num).join();
    return box + (kids.length ? `[${kids.join(" ")}]` : "");
  };
  const lines = [];
  for (const name of names) {
    const frame = document.createElement("iframe");
    frame.style.cssText = "width:800px;height:600px;border:0";
    const loaded = new Promise((resolve) => (frame.onload = resolve));
    frame.src = `/conform/math/test_fixtures/math/${name}.html`;
    document.body.append(frame);
    await loaded;
    const page = frame.contentDocument;
    // Both fonts, whether or not the page has asked for them yet.
    await Promise.all(['32px "STIX Two Math"', "32px ahem"].map((f) => page.fonts.load(f)));
    await page.fonts.ready;
    const body = page.body.getBoundingClientRect();
    const boxes = measure(frame.contentWindow, page.getElementById("test-root"), body);
    lines.push(`${name}__border_box_ltr 0 ${boxes}`);
    frame.remove();
  }
  await fetch("/measured", { method: "POST", body: lines.join("\n") + "\n" });
};

const types = { ".html": "text/html", ".css": "text/css", ".ttf": "font/ttf", ".woff2": "font/woff2" };
let finish;
const measured = new Promise((resolve) => (finish = resolve));
const server = http.createServer((req, res) => {
  const name = decodeURIComponent(new URL(req.url, "http://x").pathname);
  if (name === "/measured" && req.method === "POST") {
    let body = "";
    req.on("data", (d) => (body += d));
    req.on("end", () => (res.end(), finish(body)));
    return;
  }
  if (name === "/") {
    res.writeHead(200, { "content-type": "text/html" });
    res.end(`<!DOCTYPE html><meta charset="utf-8"><body><script type="module">
      (${measureAll})(${JSON.stringify(names)}).catch((e) => fetch("/measured", { method: "POST", body: "! " + e }));
    </script>`);
    return;
  }
  const file = path.join(root, name);
  if (!file.startsWith(root + path.sep) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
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
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-measure-math-"));
// Chrome rounds glyphs' boxes out to whole pixels of the screen, so it's given a fine one, though not so fine that
// letters pass 256 pixels: those it measures at 64.
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--force-device-scale-factor=6", "--window-size=200,100",
  `--user-data-dir=${profile}`, `http://127.0.0.1:${server.address().port}/`], { stdio: "ignore" });
const late = new Promise((resolve) => setTimeout(resolve, 120_000, "! Chrome took longer than two minutes").unref());
const text = await Promise.race([measured, late]);
const ended = new Promise((resolve) => browser.once("exit", resolve));
browser.kill();
await ended;
server.close();
server.closeAllConnections();
fs.rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });

if (text.startsWith("!")) {
  console.error(text.slice(2));
  process.exitCode = 1;
} else if (check) {
  const [was, is] = [fs.readFileSync(written, "utf8"), text].map((t) => t.trim().split("\n"));
  const changed = is.filter((line) => !was.includes(line));
  for (const line of changed) console.error(`changed: ${line}`);
  if (changed.length || was.length !== is.length) process.exitCode = 1;
} else {
  fs.mkdirSync(path.dirname(written), { recursive: true });
  fs.writeFileSync(written, text);
  console.log(`${names.length} pages measured`);
}
