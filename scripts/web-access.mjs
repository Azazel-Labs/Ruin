#!/usr/bin/env node
// Reads the exported playground as a screen reader's browser does, in headless Chrome, and fails when the page Ruin
// draws into the canvas isn't in Chrome's own accessibility tree: its roles, names, values, states and places; the focus
// as Tab moves it; what a reader's click, focus and steps do in Ruin; a field that's typed into; and a live region that
// changes where it is. Ruin's own tests can't see what Chrome makes of the elements it's given (ruin::AccessMirror).
// Whether a screen reader then says it well is for a person with one to hear.
//
//   node scripts/web-access.mjs --site site       checks a site already exported (web-draws.mjs exports one)
//
// Options: --secs 60 (how long the page may take to start). Needs Chrome (CHROME names it, if it's not in the usual
// place).
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";

const args = process.argv.slice(2);
const option = (name, fallback) => {
  const i = args.indexOf(name);
  return i < 0 ? fallback : args.splice(i, 2)[1];
};
const site = path.resolve(option("--site", "site"));
const secs = Number(option("--secs", "60"));

const PAGE = `<title>Player</title><style>
  body { margin: 0; font-size: 16px }
  h1, button, input, p, ul, #extra, #card { position: absolute; left: 20px; width: 240px; box-sizing: border-box; margin: 0 }
  #save { top: 60px; height: 40px }
  #name { top: 110px; height: 40px }
  #vol { top: 160px; height: 20px }
  #mute { top: 190px; width: 20px; height: 20px }
  #said { top: 220px }
  #tracks { top: 250px }
  #extra { top: 330px }
  #card { top: 380px; height: 60px; background: #ddd }
  #play { left: 80px; top: 390px; width: 120px; height: 40px }
  #runs { position: absolute; left: 20px; top: 460px }
  #far { top: 1500px }
</style>
<h1 id="title">Now <em>playing</em></h1>
<button id="save" aria-describedby="said">Save</button>
<input id="name" aria-label="List name" value="Ann" required>
<input id="vol" type="range" aria-label="Volume" min="0" max="10" value="4">
<input id="mute" type="checkbox" aria-label="Mute">
<p id="said" role="status">Idle</p>
<ul id="tracks" role="listbox" aria-label="Tracks" aria-owns="extra">
  <li role="option" aria-selected="true">One</li><li role="option">Two</li></ul>
<div id="extra" role="option">Three</div>
<div id="card" role="button" tabindex="0" aria-label="Open album"></div><button id="play">Play</button>
<table id="runs" aria-label="Runs"><tr><th>Ann</th><td>4</td></tr><tr><th>Bob</th><td>7</td></tr></table>
<div style="display: none">Never drawn</div>
<button id="far">Far down</button>`;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css",
  ".json": "application/json", ".ttf": "font/ttf", ".png": "image/png" };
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
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-web-access-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--disable-gpu", "--disable-features=WebGPU",
  "--window-size=1280,800", `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"],
{ stdio: "ignore" });

// The browser's DevTools at `url`: `call` a method, `evaluate` in the page, and what it logged as errors.
async function devtools(url) {
  const socket = new WebSocket(url);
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
    } else if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error") {
      errors.push(m.params.args.map((a) => a.value ?? a.description).join(" "));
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
    const r = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  return { call, evaluate, errors };
}

const failures = [];
async function check(name, query) {
  const { targetId } = await whole.call("Target.createTarget", { url: "about:blank" });
  const { call, evaluate, errors } = await devtools(`ws://127.0.0.1:${port}/devtools/page/${targetId}`);
  await call("Runtime.enable");
  await call("Page.enable");
  await call("Accessibility.enable");
  await call("Emulation.setFocusEmulationEnabled", { enabled: true });
  await call("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/?hide-code${query}#access.html` });
  const until = async (what, expression, ms = 5000) => {
    for (const end = Date.now() + ms; ;) {
      const last = await evaluate(expression).catch((e) => e.message);
      if (last === true) return;
      if (Date.now() > end) throw new Error(`${what} (${JSON.stringify(await evaluate(STATE).catch(() => last))})`);
      await sleep(30);
    }
  };
  const STATE = `({ did: inputStatus, focus: document.activeElement.outerHTML.slice(0, 300) })`;
  const did = (what) => until(`expected "${what}"`, `inputStatus === ${JSON.stringify(what)}`);
  // Chrome's tree below Ruin's page, a line for each node that says something: how deep, its role, its name, and its
  // value and states.
  const read = async () => {
    const { nodes } = await call("Accessibility.getFullAXTree");
    const by = new Map(nodes.map((n) => [n.nodeId, n]));
    const page = nodes.find((n) => n.role?.value === "document" && n.name?.value === "Player");
    if (!page) return [];
    const lines = [];
    const walk = (n, depth) => {
      let below = depth;
      if (!n.ignored && !["InlineTextBox", "generic"].includes(n.role.value)) {
        const says = (n.properties ?? []).filter((p) => !["focusable", "settable", "editable", "live", "atomic", "relevant",
          "busy", "multiline", "readonly", "hasPopup", "owns", "describedby"].includes(p.name)
          && p.value.value !== false && p.value.value !== "false" && p.value.value !== "")
          .map((p) => `${p.name}=${p.value.value}`);
        lines.push([".".repeat(depth) + n.role.value, JSON.stringify(n.name?.value ?? ""),
          ...(n.value ? [`value=${n.value.value}`] : []), ...(n.description?.value ? [`(${n.description.value})`] : []),
          ...says].join(" "));
        below++;
      }
      for (const c of n.childIds ?? []) if (by.has(c)) walk(by.get(c), below);
    };
    walk(page, 0);
    return lines;
  };
  const has = async (...lines) => {
    let tree;
    // The tree follows the page a frame or two behind.
    for (let i = 0; i < 40; i++) {
      tree = await read();
      if (lines.every((l) => tree.includes(l))) return;
      await sleep(50);
    }
    throw new Error(`Chrome's tree lacks ${lines.filter((l) => !tree.includes(l)).map((l) => `\`${l}\``).join(" and ")}:\n      ${tree.join("\n      ")}`);
  };
  // The mirror's element for an element of the page, by the name it has.
  const EL = (label) => `[...accessLayer.querySelectorAll("*")].find((e) =>
    (e.getAttribute("aria-label") ?? (e.childElementCount ? "" : e.textContent)) === ${JSON.stringify(label)})`;
  const step = async (what, f) => {
    try {
      await evaluate(`inputStatus = ""`);
      await f();
      console.log(`ok: ${name}: ${what}`);
    } catch (e) {
      failures.push(`${name}: ${what}: ${e.message}`);
    }
  };
  const key = async (key, code, vk, text) => {
    const k = { key, code, windowsVirtualKeyCode: vk };
    await call("Input.dispatchKeyEvent", { ...k, type: text ? "keyDown" : "rawKeyDown", text });
    await call("Input.dispatchKeyEvent", { ...k, type: "keyUp" });
  };
  await until("the playground didn't start", `typeof ready !== "undefined" && ready && !!drawn()`, secs * 1000);
  await evaluate(`markup = ${JSON.stringify(PAGE)}; syncRuin();`);

  await step("the page is in Chrome's accessibility tree", async () => {
    await until("the page's elements never came", `!!${EL("Open album")}`, secs * 1000);
    await has(
      'document "Player"',
      '.heading "Now playing" level=1',
      '.button "Save" (Idle)',
      '.textbox "List name" value=Ann required=true',
      '.slider "Volume" value=4 orientation=horizontal valuemin=0 valuemax=10',
      '.checkbox "Mute"',
      '.status ""',
      '..StaticText "Idle"',
      '.listbox "Tracks" orientation=vertical',
      '..option "One" selected=true',
      '..option "Three"',
      '.button "Open album"',
      '.table "Runs"',
      '..row ""',
      '...rowheader "Bob"',
      '...cell "7"',
      '.button "Far down"',
    );
    if ((await read()).some((l) => l.includes("Never"))) throw new Error("what isn't drawn is read");
    // Chrome's tree doesn't list a cell's place here, though readers get it.
    const at = await evaluate(`["aria-rowindex", "aria-colindex"].map((a) => ${EL("7")}.closest("[role=cell]").getAttribute(a)).join()`);
    if (at !== "2,2") throw new Error(`the last cell is at ${at}`);
  });
  await step("each is where Ruin draws it", async () => {
    const off = await evaluate(`(() => {
      const c = drawn().getBoundingClientRect(), out = [];
      for (const [name, x, y, w, h] of [["Save", 20, 60, 240, 40], ["Volume", 20, 160, 240, 20], ["Play", 80, 390, 120, 40],
        ["Far down", 20, 1500, 240, 0]]) {
        const r = ${EL("NAME").replace('"NAME"', "name")}.getBoundingClientRect();
        const has = [r.x - c.x, r.y - c.y, r.width, h && r.height];
        if ([x, y, w, h].some((v, i) => Math.abs(v - has[i]) > 0.6)) out.push(name + " at " + has);
      }
      const r = ${EL("Save")}.getBoundingClientRect();
      const under = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
      if (under !== ${EL("Save")}) out.push("a finger on Save finds " + under.outerHTML);
      return out;
    })()`);
    if (off.length) throw new Error(off.join("; "));
  });
  await step("Tab moves the browser's focus with Ruin's", async () => {
    await evaluate(`drawn().focus(); 0`);
    await key("Tab", "Tab", 9);
    await until("the focus isn't on Save", `document.activeElement === ${EL("Save")}`);
    await has('.button "Save" (Idle) focused=true');
    await key("Enter", "Enter", 13, "\r");
    await did("activated button#save");
  });
  await step("a field typed into is read by its name", async () => {
    await key("Tab", "Tab", 9);
    await until("the text box isn't focused", `document.activeElement === ime`);
    await has('.textbox "List name" (Ann) focused=true required=true');
    await call("Input.insertText", { text: "e" });
    await did('edited input#name "Anne"');
    // Its element has the value once the focus has gone on.
    await key("Tab", "Tab", 9);
    await until("the focus isn't on Volume", `document.activeElement === ${EL("Volume")}`);
    await has('.textbox "List name" value=Anne required=true',
      '.slider "Volume" value=4 focused=true orientation=horizontal valuemin=0 valuemax=10');
    await key("ArrowRight", "ArrowRight", 39);
    await has('.slider "Volume" value=5 focused=true orientation=horizontal valuemin=0 valuemax=10');
  });
  await step("a reader's click, focus and steps are Ruin's", async () => {
    // As browsers send them: a click with no press, and Chrome's, whose press has no pressure.
    const click = (label) => evaluate(`${EL(label)}.click()`);
    const pressed = (label) => evaluate(`(() => {
      const el = ${EL(label)}, r = el.getBoundingClientRect();
      const at = { bubbles: true, cancelable: true, composed: true, button: 0, detail: 0, pointerType: "mouse", pointerId: 1,
        isPrimary: true, clientX: r.x + r.width / 2, clientY: r.y + r.height / 2 };
      el.dispatchEvent(new PointerEvent("pointerdown", { ...at, buttons: 1 }));
      el.dispatchEvent(new MouseEvent("mousedown", { ...at, buttons: 1 }));
      el.dispatchEvent(new PointerEvent("pointerup", at));
      el.dispatchEvent(new MouseEvent("mouseup", at));
      el.dispatchEvent(new PointerEvent("click", { ...at, buttons: 1, detail: 1 }));
    })()`);
    await sleep(800); // Longer than a press's own click may take.
    await click("Mute");
    await has('.checkbox "Mute" checked=true');
    // Its middle is under another button.
    await pressed("Open album");
    await did("activated div#card");
    await pressed("Play");
    await did("activated button#play");
    await evaluate(`${EL("Save")}.focus()`);
    await did("focused button#save");
    await evaluate(`${EL("Volume")}.dispatchEvent(
      new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true, cancelable: true }))`);
    await has('.slider "Volume" value=6 orientation=horizontal valuemin=0 valuemax=10');
    await click("List name");
    await until("the text box isn't focused", `document.activeElement === ime`);
    await did("focused input#name");
  });
  await step("a press by hand is Ruin's once", async () => {
    const { x, y } = await evaluate(`(() => { const r = ${EL("Mute")}.getBoundingClientRect();
      return { x: r.x + 10, y: r.y + 10 }; })()`);
    for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) {
      await call("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", clickCount: 1 });
    }
    await has('.checkbox "Mute" focused=true');
  });
  await step("a live region changes where it is", async () => {
    // What a browser announces: the same text node, with other text.
    await evaluate(`window.told = [];
      window.region = accessLayer.querySelector("[role=status]");
      window.words = region.firstElementChild?.firstChild ?? region.firstChild;
      new MutationObserver((all) => told.push(...all.map((m) => m.type + ":" + m.target.data)))
        .observe(region, { subtree: true, childList: true, characterData: true });
      if (region.getAttribute("aria-live") !== "polite" || region.getAttribute("aria-atomic") !== "true") {
        throw new Error(region.outerHTML);
      }
      editTell("text", "#said", "Saved")`);
    await until("the region didn't change in place", `told.join() === "characterData:Saved" && words.isConnected`);
    await has('..StaticText "Saved"');
  });
  await step("another page takes this one's place", async () => {
    await evaluate(`markup = "<title>Player</title><p>Another</p>"; syncRuin();`);
    await until("the page before is still there", `accessLayer.textContent.trim() === "Another"`);
    await has('.paragraph ""', '..StaticText "Another"');
  });
  const logged = [...new Set(errors)];
  if (logged.length) failures.push(`${name}: it logged errors:\n    ${logged.slice(0, 5).join("\n    ")}`);
  await whole.call("Target.closeTarget", { targetId }).catch(() => {});
}

let whole = null, port = 0;
try {
  const portFile = path.join(profile, "DevToolsActivePort");
  for (let i = 0; !fs.existsSync(portFile) || !fs.readFileSync(portFile, "utf8").includes("\n"); i++) {
    if (i > 600) throw new Error("Chrome didn't start");
    await sleep(100);
  }
  let browserPath;
  [port, browserPath] = fs.readFileSync(portFile, "utf8").trim().split("\n");
  whole = await devtools(`ws://127.0.0.1:${port}${browserPath}`);
  await check("in a worker", "");
  await check("in the page", "&main-thread");
} catch (e) {
  failures.push(e.message);
}
// Asked to close first: the process started here may only have started the browser (Edge's does).
await Promise.race([whole?.call("Browser.close").catch(() => {}), sleep(5000)]);
browser.kill();
server.close();
try {
  fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
} catch (e) {
  console.warn(`left behind: ${e.message}`);
}
console.log(failures.length ? `screen readers can't read the web build:\n  ${failures.join("\n  ")}` : "screen readers can read the web build");
process.exit(failures.length ? 1 : 0);
