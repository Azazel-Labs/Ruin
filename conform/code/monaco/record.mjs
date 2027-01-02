#!/usr/bin/env node
// Presses random keys in Monaco, VS Code's editor, and writes down the text and the cursors after each: what
// `ruin::code::Editor`'s are compared with.
//
//   node conform/code/monaco/record.mjs <monaco-editor's package> <out.json> [--cases 400] [--steps 25] [--seed 1] [--what view]
//
// With `--what view` it scrolls and folds instead, and writes down what's on screen: see view.js.
//
// The package is the one on npm, unpacked. Needs Chrome (CHROME names it, if it's not in the usual place).
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const option = (name, fallback) => {
  const i = args.indexOf(name);
  return i < 0 ? fallback : args.splice(i, 2)[1];
};
const query = new URLSearchParams({ cases: option("--cases", "400"), steps: option("--steps", "25"), seed: option("--seed", "1"), what: option("--what", "keys") });
const secs = Number(option("--secs", "60"));
const [monaco, out] = args.map((a) => path.resolve(a));
if (!out) throw new Error("usage: record.mjs <monaco-editor's package> <out.json>");
const vs = path.join(monaco, "dev", "vs");

const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json" };
let done;
const recorded = new Promise((resolve) => (done = resolve));
const server = http.createServer((req, res) => {
  const name = decodeURIComponent(new URL(req.url, "http://x").pathname);
  if (req.method === "POST") {
    const parts = [];
    req.on("data", (d) => parts.push(d)).on("end", () => {
      res.end();
      done({ kind: name, text: Buffer.concat(parts).toString("utf8") });
    });
    return;
  }
  const [base, rest] = name.startsWith("/vs/") ? [vs, name.slice(4)] : [here, name === "/" ? "page.html" : name.slice(1)];
  const file = path.join(base, rest);
  if (!file.startsWith(base + path.sep) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": types[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));

const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-monaco-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--disable-gpu", `--user-data-dir=${profile}`,
  `http://127.0.0.1:${server.address().port}/?${query}`], { stdio: "ignore" });
const late = setTimeout(() => done({ kind: "/error", text: `nothing came in ${secs} seconds` }), secs * 1000);
const result = await recorded;
clearTimeout(late);
const closed = new Promise((r) => browser.on("exit", r));
browser.kill();
await Promise.race([closed, new Promise((r) => setTimeout(r, 3000))]);
server.close();
server.closeAllConnections();
try {
  fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
} catch {
  // Chrome may hold a file for a moment longer. It's in the system's temporary folder.
}
if (result.kind !== "/done") {
  console.error(result.text);
  process.exit(1);
}
fs.writeFileSync(out, result.text);
console.log(`${out}: ${(result.text.length / 1024).toFixed(0)} KB`);
