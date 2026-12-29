#!/usr/bin/env node
// Works the app by its keys in headless Chrome, set up as Cloud Phone's guide says: its two smallest screens, its user
// agent, no touch. It fails when the browser's page isn't what the keys should have made of it, when text doesn't fit, or
// when anything moves with no key pressed.
//
//   node examples/cloud-phone/build.mjs && node examples/cloud-phone/check.mjs
//
// Options: --site DIR (out/site), --out DIR (out/shots, where the pictures go), --film (a picture after each key as
// well, in DIR/film, for the README's animation). Needs Chrome (CHROME names it, if it's not in the usual place).
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const option = (name, fallback) => path.resolve(args.includes(name) ? args[args.indexOf(name) + 1] : path.join(here, fallback));
const site = option("--site", "out/site");
const out = option("--out", "out/shots");
const film = args.includes("--film");
fs.mkdirSync(film ? path.join(out, "film") : out, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const KINDS = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };
const server = http.createServer((request, response) => {
  const name = path.basename(new URL(request.url, "http://here").pathname) || "index.html";
  const file = path.join(site, name);
  if (!fs.existsSync(file)) return response.writeHead(404).end();
  response.writeHead(200, { "Content-Type": KINDS[path.extname(file)] ?? "text/plain" }).end(fs.readFileSync(file));
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const url = `http://127.0.0.1:${server.address().port}/`;

const usual = {
  win32: ["C:/Program Files/Google/Chrome/Application/chrome.exe"],
  darwin: ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"],
  linux: ["/usr/bin/google-chrome", "/usr/bin/chromium", "/opt/pw-browsers/chromium"],
}[process.platform];
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "cloud-phone-"));
const browser = spawn(process.env.CHROME ?? usual.find((p) => fs.existsSync(p)), ["--headless=new", "--remote-debugging-port=0",
  `--user-data-dir=${profile}`, "--no-first-run", ...(process.platform === "linux" ? ["--no-sandbox"] : []), "about:blank"],
  { stdio: ["ignore", "ignore", "pipe"] });
const base = await new Promise((r) => {
  let said = "";
  browser.stderr.on("data", (d) => {
    said += d;
    const at = said.match(/ws:\/\/([^/]+)\//);
    if (at) r(`http://${at[1]}`);
  });
});

const problems = [];
const check = (what, fine, has) => {
  console.log(`${fine ? "ok  " : "FAIL"} ${what}${fine ? "" : `: ${JSON.stringify(has)}`}`);
  if (!fine) problems.push(what);
};

// What the guide's table of keys has for each.
const CODES = { Enter: 13, Escape: 27, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, "*": 106, "#": 51 };
const AGENT = "Mozilla/5.0 (Cloud Phone 3.1; Generic; SIMULATOR) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.7339.128 Mobile Safari/537.36 Puffin/140.3.11.101876FP";

async function open(width, height) {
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
  };
  await call("Runtime.enable");
  await call("Emulation.setUserAgentOverride", { userAgent: AGENT });
  await call("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: true });
  await call("Page.navigate", { url });
  const page = async (code) => {
    const { result, exceptionDetails } = await call("Runtime.evaluate", { expression: code, returnByValue: true });
    return exceptionDetails ? null : result.value;
  };
  const text = (what) => page(`document.getElementById("${what}")?.textContent`);
  let frame = 0;
  const shot = async (name) => {
    const { data } = await call("Page.captureScreenshot", { format: "png" });
    fs.writeFileSync(path.join(out, name), Buffer.from(data, "base64"));
  };
  const press = async (keys) => {
    for (const key of keys.split(" ")) {
      const code = { key, windowsVirtualKeyCode: CODES[key] ?? key.charCodeAt(0) };
      // As a real keyboard's: a key that isn't prevented does what the browser does with it.
      await call("Input.dispatchKeyEvent", { type: "keyDown", ...code, ...(key === "Enter" ? { text: "\r" } : {}) });
      await call("Input.dispatchKeyEvent", { type: "keyUp", ...code });
      if (film) await shot(`film/${width}-${String(frame++).padStart(3, "0")}.png`);
    }
  };
  for (let i = 0; i < 200 && (await text("said")) !== "Tomatoes"; i++) await sleep(100);
  return { page, text, press, shot };
}

// Text that's cut off, or that's outside the screen or the box it's in. What a screen doesn't show has no size.
const CUT = `[...document.querySelectorAll("#said, #total, .good span, .good em, .keys span, .line span, .line em, .line b, #today, .sum *")]
  .filter((e) => e.offsetWidth > 0)
  .filter((e) => {
    const [a, b] = [e.getBoundingClientRect(), e.parentElement.getBoundingClientRect()];
    return e.scrollWidth > e.clientWidth + 1 && e.clientWidth > 0 || a.left < b.left - 0.5 || a.right > b.right + 0.5
      || a.right > innerWidth || a.bottom > innerHeight;
  }).map((e) => e.id || e.className + " " + e.textContent)`;

try {
  for (const [width, height] of [[240, 320], [128, 160]]) {
    console.log(`${width} by ${height}`);
    const { page, text, press, shot } = await open(width, height);
    const size = `${width}`;
    const fits = async (screen) => {
      await shot(`${size}-${screen}.png`);
      const cut = await page(CUT);
      check(`${screen}: all of its text fits`, cut?.length === 0, cut);
      const whole = await page("[document.documentElement.scrollWidth, document.documentElement.scrollHeight]");
      check(`${screen}: it's no larger than the screen`, `${whole}` === `${[width, height]}`, whole);
    };
    check("the page comes", (await text("said")) === "Tomatoes", await text("said"));
    check("what has the focus has it here", (await page("document.activeElement.id")) === "good-1");
    await press("ArrowRight ArrowDown");
    check("arrows move it", (await page(`document.activeElement.id`)) === "good-5", await page("document.activeElement.id"));
    const lit = await page(`getComputedStyle(document.activeElement).backgroundColor`);
    check("and it shows", lit === "rgb(255, 246, 230)", lit);
    await press("Enter Enter");
    check("Enter adds one, once", (await text("total")) === "16", await text("total"));
    const badge = await page(`(({ offsetWidth, textContent }) => [offsetWidth > 0, textContent])(document.querySelector("#good-5 em"))`);
    check("and says how many there are", `${badge}` === "true,2", badge);
    await press("3 3 6 6 6 1 7 2 9");
    check("so do the numbers", (await text("total")) === "446", await text("total"));
    await fits("shop");
    await press("#");
    await fits("bill");
    const lines = await page(`document.getElementById("lines").children.length`);
    check("the bill has its lines", lines === 7, lines);
    await press("ArrowDown ArrowDown *");
    check("one of them goes down", (await text("line-3")) === "Mango1 × 3030", await text("line-3"));
    await press("ArrowDown ArrowDown ArrowDown ArrowDown");
    const seen = await page(`(({ top, bottom }, list) => [top >= list.top - 1, bottom <= list.bottom + 1])(
      document.activeElement.getBoundingClientRect(), document.getElementById("lines").getBoundingClientRect())`);
    check("the last line scrolls into view", `${seen}` === "true,true", seen);
    await press("0 5 0 0");
    await fits("pay");
    check("the change is right", (await text("change")) === "84", await text("change"));
    // The phone's own Back key, which is an event of Cloud Phone's.
    const back = `window.dispatchEvent(new Event("back", { cancelable: true }))`;
    check("Back is taken here", (await page(back)) === false);
    check("and leaves the app from the shop", (await page(back)) === true);
    await press("0 5 0 0 Enter");
    check("it's sold", (await text("said")) === "Sold for 416", await text("said"));
    check("and the next one starts from nothing", (await text("total")) === "0", await text("total"));
    await page(`window.moved = 0; new MutationObserver((all) => (window.moved += all.length))
      .observe(document, { subtree: true, childList: true, characterData: true, attributes: true })`);
    await sleep(1000);
    const still = await page("[window.moved, document.getAnimations().length]");
    check("with no key pressed, nothing changes", `${still}` === "0,0", still);
    await press("4");
    const changed = await page("window.moved");
    check("a key changes a few things alone", changed > 0 && changed <= 12, changed);
  }
} finally {
  const gone = new Promise((r) => browser.once("exit", r));
  browser.kill();
  await gone;
  server.close();
  fs.rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
}
if (problems.length > 0) {
  console.log(problems.join("\n"));
  process.exit(1);
}
process.exit(0);
