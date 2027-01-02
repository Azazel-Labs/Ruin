#!/usr/bin/env node
// Uses the exported playground as people do, in headless Chrome, and fails when a tap, a swipe, a click, the wheel or
// typing doesn't do what it should: once on a phone's screen with a finger, once more with Ruin in the page instead of
// a worker, and twice in a window with a mouse and a keyboard, the second time with nothing for screen readers. Then it puts the tab away, takes from Ruin what a phone's
// browser may take meanwhile (the GPU, the network, the frames, the worker), and brings it back. Ruin's own tests can't see what goes wrong between the
// browser's events and Ruin's: an iPhone's touches, numbered below zero, that never got through; a fling of a page at its
// end that ate the next tap; a text box focused too late for an iPhone to show its keyboard. CI runs it.
//
//   node scripts/web-input.mjs --site site       checks a site already exported (web-draws.mjs exports one)
//   node scripts/web-input.mjs --url https://azazel-labs.github.io/Ruin/playground/      checks a published one
//
// Ruin draws on the CPU here, as a runner has no GPU and input goes the same way whatever draws. --switch, on a machine
// with a GPU, checks instead that a press and typing carry on as the GPU takes over from the CPU, which draws until the
// browser has compiled Ruin's shaders, and that a tab put away comes back drawn on the GPU. Options: --secs 60 (how long the page may take to start). Needs Chrome (CHROME
// names it, if it's not in the usual place).
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";

const args = process.argv.slice(2);
const across = args.includes("--switch");
const option = (name, fallback) => {
  const i = args.indexOf(name);
  return i < 0 ? fallback : args.splice(i, 2)[1];
};
const site = path.resolve(option("--site", "site"));
const published = option("--url", null);
const secs = Number(option("--secs", "60"));

// Each thing at a place of its own, on a phone's screen and in a window alike: y is from the top of the page.
const PAGE = `<style>
  body { margin: 0; font-size: 16px }
  button, input, #list { position: absolute; left: 20px; width: 240px; box-sizing: border-box; margin: 0 }
  #go { top: 20px; height: 50px }
  #name { top: 90px; height: 40px }
  #mail { top: 150px; height: 40px }
  #list { top: 210px; height: 200px; overflow-y: auto; background: #ddd }
  #list button { position: static; display: block; width: 100%; height: 50px }
  #words { position: absolute; left: 20px; top: 430px; margin: 0; line-height: 30px }
  #end { position: absolute; top: 1600px; height: 10px; width: 10px }
  #pin { position: fixed; left: 270px; top: 5px; width: 60px; height: 30px }
</style>
<button id="go">Go</button><input id="name"><input id="mail" type="email">
<div id="list">${Array.from({ length: 12 }, (_, i) => `<button id="row${i}">Row ${i}</button>`).join("")}</div>
<p id="words">Marmalade</p><div id="end"></div><button id="pin">Pin</button>`;
const WORD = [50, 445];
const GO = [100, 45], NAME = [100, 110], MAIL = [100, 170], ROW = [100, 235], PIN = [300, 20];
// Beside everything, where a swipe or the wheel scrolls the page.
const BESIDE = 300;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css",
  ".json": "application/json", ".ttf": "font/ttf", ".png": "image/png" };
// Whether the site can't be reached, as from a phone that just woke.
let offline = false;
const server = http.createServer((req, res) => {
  if (offline) {
    req.socket.destroy();
    return;
  }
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
const origin = published ?? `http://127.0.0.1:${server.address().port}/`;

const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-web-input-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run",
  ...(across ? ["--enable-unsafe-webgpu"] : ["--disable-gpu", "--disable-features=WebGPU"]),
  "--window-size=1280,800", `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"],
{ stdio: "ignore" });

// The browser's DevTools at `url`: `call` a method, `evaluate` in the page, and what it logged as errors.
async function devtools(url) {
  const socket = new WebSocket(url);
  await new Promise((resolve, reject) => ((socket.onopen = resolve), (socket.onerror = reject)));
  const pending = new Map(), errors = [], workers = [];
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
    } else if (m.method === "Target.attachedToTarget" && /ruin_host\.js$|^blob:/.test(m.params.targetInfo.url)) {
      workers.push(m.params.sessionId);
    }
  };
  const call = (method, params = {}, sessionId = undefined) => new Promise((resolve, reject) => {
    const id = ++next;
    const timer = setTimeout(() => (pending.delete(id), reject(new Error(`no answer to ${method}`))), secs * 1000);
    pending.set(id, (m) => {
      clearTimeout(timer);
      if (m.error) reject(new Error(`${method}: ${m.error.message}`));
      else resolve(m.result);
    });
    socket.send(JSON.stringify({ id, method, params, sessionId }));
  });
  const evaluate = async (expression) => {
    const r = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  return { call, evaluate, errors, workers };
}

// In a page, before its scripts: numbers touches as an iPhone does, up from anywhere, here from far below zero, and
// has Safari's gesture events, which tell the playground it's on one.
const likeAnIPhone = () => {
  window.GestureEvent ??= class extends UIEvent {};
  const BY = 781901685;
  const id = Object.getOwnPropertyDescriptor(PointerEvent.prototype, "pointerId");
  Object.defineProperty(PointerEvent.prototype, "pointerId", { ...id, get() {
    return id.get.call(this) - (this.pointerType === "touch" ? BY : 0);
  } });
  for (const name of ["setPointerCapture", "releasePointerCapture", "hasPointerCapture"]) {
    const f = Element.prototype[name];
    Element.prototype[name] = function (n) { return f.call(this, n < 0 ? n + BY : n); };
  }
};

// In a page, before its scripts: the browser's shaders aren't compiled, as Ruin sees it, until `letCompile()`.
// `uncompiled` is how many it waits for, once it has asked for any.
const holdShaders = () => {
  if (!navigator.gpu) return;
  self.uncompiled = null;
  const held = new Promise((r) => (self.letCompile = () => { r(); }));
  const adapterOf = navigator.gpu.requestAdapter.bind(navigator.gpu);
  navigator.gpu.requestAdapter = async (...how) => {
    const adapter = await adapterOf(...how);
    const deviceOf = adapter?.requestDevice.bind(adapter);
    if (adapter) adapter.requestDevice = async (...how) => {
      const device = await deviceOf(...how);
      const compile = device.createRenderPipelineAsync.bind(device);
      device.createRenderPipelineAsync = async (pipeline) => {
        uncompiled++;
        const [compiled] = await Promise.all([compile(pipeline), held]);
        uncompiled--;
        return compiled;
      };
      return device;
    };
    return adapter;
  };
};

const failures = [];
// A tab with the page above in the playground, and what a person does there.
async function open(whole, port, name, { phone, query = "", firefox = false }) {
  const { targetId } = await whole.call("Target.createTarget", { url: "about:blank" });
  const page = await devtools(`ws://127.0.0.1:${port}/devtools/page/${targetId}`);
  const { call, evaluate, errors } = page;
  await call("Runtime.enable");
  await call("Page.enable");
  await call("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
  await call("Emulation.setFocusEmulationEnabled", { enabled: true });
  if (firefox) await call("Emulation.setUserAgentOverride", {
    userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:162.0) Gecko/20100101 Firefox/162.0",
  });
  if (phone) {
    await call("Emulation.setDeviceMetricsOverride", { width: 390, height: 700, deviceScaleFactor: 1, mobile: true });
    await call("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
    await call("Page.addScriptToEvaluateOnNewDocument", { source: `(${likeAnIPhone})()` });
  }
  if (across) await call("Page.addScriptToEvaluateOnNewDocument", { source: `(${holdShaders})()` });
  await call("Page.navigate", { url: `${origin}?hide-code${query}#input.html` });
  // `ruin`, `ready`, `view` and the rest are the playground's own.
  const until = async (what, ms, expression) => {
    for (const end = Date.now() + ms; ;) {
      const last = await evaluate(expression).catch((e) => e.message);
      if (last === true) return;
      if (Date.now() > end) throw new Error(`${what} (${JSON.stringify(await evaluate(STATE).catch(() => last))})`);
      await sleep(30);
    }
  };
  const STATE = `({ did: inputStatus, focus: document.activeElement.id || document.activeElement.tagName,
    scrolled: view.scrollTop, status: status.innerText })`;
  await until("the playground didn't start", secs * 1000, `typeof ready !== "undefined" && ready && !!drawn()`);
  await evaluate(`markup = ${JSON.stringify(PAGE)}; syncRuin();
    // Whether the text box was focused by the end of a finger's own event, which is all an iPhone's keyboard counts.
    window.inTime = false;
    addEventListener("pointerup", () => { inTime = document.activeElement === ime; });`);
  await until("the test's page didn't load", secs * 1000, `view.scrollHeight > 1500 && view.scrollHeight < 1700`);
  const at = async ([x, y]) => {
    const [left, top] = await evaluate(`(() => { const r = view.getBoundingClientRect(); return [r.x, r.y]; })()`);
    return { x: x + left, y: y + top };
  };
  const touch = (type, ...points) => call("Input.dispatchTouchEvent", { type, touchPoints: points });
  const touchAt = (timestamp, type, ...points) =>
    call("Input.dispatchTouchEvent", { type, touchPoints: points, timestamp });
  // A mouse's press has a pressure of a half. One with none is a screen reader's, to the page (ruin::AccessMirror).
  const mouse = (type, p, more = {}) =>
    call("Input.dispatchMouseEvent", { type, ...p, ...(type === "mousePressed" && { force: 0.5 }), ...more });
  return {
    ...page, until,
    // A tap (a click, with a mouse) at a place in the pane, doing `held` before it lets go. A finger's tap is 80 ms by
    // the events' own times and lifts without waiting for the page to have heard it come down: on a busy machine that
    // wait made it a finger held still, which does something else.
    async press(place, held = null) {
      const p = await at(place);
      await evaluate(`inputStatus = ""`);
      if (phone && !held) {
        const start = Date.now() / 1000;
        const down = touchAt(start, "touchStart", p);
        await sleep(80);
        await Promise.all([down, touchAt(start + 0.08, "touchEnd")]);
      } else if (phone) {
        await touch("touchStart", p);
        await held();
        await touch("touchEnd");
      } else {
        await mouse("mouseMoved", p);
        await mouse("mousePressed", p, { button: "left", clickCount: 1 });
        await held?.();
        await mouse("mouseReleased", p, { button: "left", clickCount: 1 });
      }
    },
    // A finger's swipe from `from` to `to`, let go while it moves: 16 ms from move to move, as the events' own times
    // have it. A busy machine may take longer to pass one on, and a finger that lay still that long flings nothing.
    async swipe(from, to) {
      const [a, b] = [await at(from), await at(to)];
      const start = Date.now() / 1000;
      await touchAt(start, "touchStart", a);
      for (let i = 1; i <= 8; i++) {
        await sleep(16);
        await touchAt(start + i * 0.016, "touchMove",
          { x: a.x + (b.x - a.x) * i / 8, y: a.y + (b.y - a.y) * i / 8 });
      }
      await touchAt(start + 9 * 0.016, "touchEnd");
    },
    async wheel(place, dy) {
      const p = await at(place);
      await mouse("mouseMoved", p);
      await mouse("mouseWheel", p, { deltaX: 0, deltaY: dy });
    },
    async key(key, code, vk, text, modifiers = 0) {
      const k = { key, code, windowsVirtualKeyCode: vk, modifiers };
      await call("Input.dispatchKeyEvent", { ...k, type: text ? "keyDown" : "rawKeyDown", text });
      await call("Input.dispatchKeyEvent", { ...k, type: "keyUp" });
    },
    did: (what, why) => until(`${why}: expected "${what}"`, 5000, `inputStatus === ${JSON.stringify(what)}`),
    // Runs one check, which says what's wrong by throwing.
    async check(what, f) {
      try {
        await f();
        console.log(`ok: ${name}: ${what}`);
      } catch (e) {
        failures.push(`${name}: ${what}: ${e.message}`);
      }
    },
    async close() {
      const logged = [...new Set(errors)];
      if (logged.length) {
        const more = logged.length > 5 ? `\n    and ${logged.length - 5} more` : "";
        failures.push(`${name}: it logged errors:\n    ${logged.slice(0, 5).join("\n    ")}${more}`);
      }
      await whole.call("Target.closeTarget", { targetId }).catch(() => {});
    },
  };
}

async function byFinger(p) {
  // What a finger on a field waits for before it lifts: Ruin's answer that it's on one, however slow the machine. The
  // text box can be focused in time only from then on.
  const told = () => p.until("Ruin never said that the finger is on a field", 5000, "!!tap");
  await p.check("a tap presses a button", async () => {
    await p.press(GO);
    await p.did("activated button#go", "the tap did something else");
  });
  await p.check("a tap on a field opens a phone's keyboard, and what it types goes in", async () => {
    await p.press(NAME, told);
    if (!await p.evaluate("inTime")) {
      throw new Error("the text box wasn't focused in the tap's own event, so an iPhone shows no keyboard");
    }
    await p.did("focused input#name", "the tap did something else");
    // The typing doesn't pause here before it should, whatever the machine does between two letters.
    await p.evaluate("window.pauses = pauseTyped; pauseTyped = () => {}; 0");
    await p.call("Input.insertText", { text: "Ada" });
    await p.did('edited input#name "Ada"', "the text went elsewhere");
    // An iPhone loses a letter whose key came before the text box was emptied.
    for (const c of "teh") {
      await p.call("Input.insertText", { text: c });
      if (!await p.evaluate(`ime.value.endsWith("${c}")`)) {
        throw new Error("the text box was emptied while typing, so an iPhone loses letters typed fast");
      }
    }
    await p.did('edited input#name "Adateh"', "letters were lost");
    // Its keyboard corrects a word by an edit of the text box, and deletes by one.
    const edit = (text) => p.evaluate(`(() => {
      ime.value = ${JSON.stringify(text)};
      ime.dispatchEvent(new InputEvent("input", { inputType: "insertReplacementText" }));
    })()`);
    await edit("Adathe ");
    await p.did('edited input#name "Adathe "', "a corrected word came out wrong");
    await p.key("Backspace", "Backspace", 8);
    await p.did('edited input#name "Adathe"', "Backspace after typing did something else");
    await p.evaluate("pauseTyped = pauses; pauseTyped()");
    await p.until("the text box kept its text after the typing paused", 5000, `ime.value === ""`);
    await p.key("Backspace", "Backspace", 8);
    await p.did('edited input#name "Adath"', "Backspace after a pause did something else");
    // From one field to another, and back to the page.
    await p.press(MAIL, told);
    if (!await p.evaluate("inTime")) throw new Error("the next field's text box wasn't focused in the tap's own event");
    await p.did("focused input#mail", "the tap did something else");
    await p.call("Input.insertText", { text: "ada@b" });
    await p.did('edited input#mail "ada@b"', "the text went elsewhere");
    await p.press(GO);
    await p.did("activated button#go", "the tap on a button while typing did something else");
    await p.until("the keyboard stayed up", 5000, "ime.hidden && document.activeElement !== ime");
  });
  // Ruin on the page's own thread has answered before the finger lifts.
  if (await p.evaluate(`ruin.mode === "worker"`)) await p.check("a tap quicker than Ruin's answer opens a phone's keyboard at its click", async () => {
    await p.evaluate(`{ const send = ruin.send, held = []; ruin.send = (m) => { held.push(m); };
      window.sendHeld = () => { ruin.send = send; for (const m of held) ruin.send(m); }; }`);
    await p.press(NAME);
    await p.evaluate("sendHeld()");
    await p.did("focused input#name", "the tap did something else");
    // Chrome's own click has come and gone. An iPhone's comes about now.
    const focused = await p.evaluate(`(() => { let n = 0; const count = () => n++;
      ime.addEventListener("focus", count); drawn().click(); ime.removeEventListener("focus", count); return n; })()`);
    if (focused !== 1) throw new Error("the text box wasn't focused in the click, so an iPhone shows no keyboard");
    await p.press(GO);
    await p.did("activated button#go", "the tap on a button while typing did something else");
  });
  await p.check("a swipe that starts on a field scrolls, with no keyboard", async () => {
    await p.press(GO);
    await p.did("activated button#go", "the tap did something else");
    await p.until("the keyboard stayed up", 5000, "document.activeElement !== ime");
    await p.swipe([100, 170], [104, 20]);
    if (await p.evaluate("inTime")) throw new Error("the text box was focused");
    await p.until("the page didn't scroll", 5000, "view.scrollTop > 100");
    await p.swipe([BESIDE, 100], [BESIDE + 4, 600]);
    await p.until("the page didn't scroll back", 5000, "view.scrollTop === 0");
  });
  await p.check("a swipe scrolls the page, and carries on after the finger lifts", async () => {
    await p.swipe([BESIDE, 500], [BESIDE + 4, 250]);
    await p.until("it stopped with the finger", 5000, "view.scrollTop > 320");
    await sleep(2500);
  });
  await p.check("a fixed button stays put as the page scrolls", async () => {
    await p.press(PIN);
    await p.did("activated button#pin", "the tap did something else");
  });
  await p.check("a tap soon after a swipe past the page's end is a tap", async () => {
    // The first may only get there.
    for (let i = 0; i < 3; i++) await p.swipe([BESIDE, 100], [BESIDE + 4, 600]);
    await p.until("the page didn't scroll back", 5000, "view.scrollTop === 0");
    await p.swipe([BESIDE, 200], [BESIDE + 4, 600]);
    await sleep(300);
    await p.press(GO);
    await p.did("activated button#go", "the tap did nothing");
  });
  await p.check("a long press selects a word, and its menu copies it and pastes it in a field", async () => {
    // A test's own clipboard, which only takes and gives in an event of the finger's, as an iPhone's does.
    await p.evaluate(`(() => {
      let held = "", during = false;
      addEventListener("pointerup", () => { during = true; setTimeout(() => (during = false)); }, true);
      const only = (f) => during ? Promise.resolve(f()) : Promise.reject(new Error("not in the tap's own event"));
      window.clipped = () => held;
      navigator.clipboard.writeText = (t) => only(() => { held = t; });
      navigator.clipboard.readText = () => only(() => held);
    })()`);
    const hold = () => sleep(900);
    await p.press(WORD, hold);
    await sleep(300);
    // The page's only word: the menu is Copy alone, over the middle of it.
    await p.press([58, 394]);
    await p.did("copied p#words", "the menu did something else");
    await p.until("the browser's clipboard has something else", 5000, `clipped() === "Marmalade"`);
    await p.press(NAME, hold);
    if (!await p.evaluate("inTime")) throw new Error("the text box wasn't focused as the finger lifted, so an iPhone shows no keyboard");
    await sleep(300);
    // After "Adath", typed in the check before, so the menu, Paste first, is at the page's edge.
    await p.press([38, 64]);
    await p.did('edited input#name "AdathMarmalade"', "the menu pasted something else");
    await p.press(GO);
    await p.did("activated button#go", "the tap on a button after that did something else");
    await p.until("the keyboard stayed up", 5000, "document.activeElement !== ime");
  });
  await p.check("a swipe scrolls a list", async () => {
    await p.press(ROW);
    await p.did("activated button#row0", "the tap did something else");
    await p.swipe([100, 390], [104, 230]);
    await sleep(2500);
    await p.press(ROW);
    await p.until("the list is where it was", 5000, "/^activated button#row[1-9]/.test(inputStatus)");
  });
}

// Chrome can check which canvas the playground gives Firefox, and what stays on it after the click.
// Only Firefox itself can reproduce the compositor flashing an old frame of a worker's canvas.
async function choices(p) {
  await p.check("the Firefox WebGPU path keeps the chosen size on screen between clicks", async () => {
    if (await p.evaluate('ruin.mode !== "main thread"')) throw new Error("WebGPU drew into a worker's canvas");
    if (across) {
      await p.evaluate("letCompile()");
      await p.until("the GPU didn't take over", secs * 1000, ON_GPU);
    }
    const html = `<style>body{margin:0;background:white}div{position:absolute;left:20px;top:80px;display:flex;gap:8px}
      select{height:22px;font-size:14px}</style>
      <div><select id="size"><option>Small</option><option>Medium</option><option selected>Large</option></select>
      <select multiple><option>Cheese</option><option>Basil</option></select></div>`;
    await p.evaluate(`markup = ${JSON.stringify(html)}; syncRuin(); void 0`);
    const box = 'accessLayer.querySelector("[role=combobox]")';
    await p.until("the size menu didn't load", 5000, `${box}?.textContent === "Large"`);
    // Look for the blue highlight under the control in the browser's picture. Copying a WebGPU canvas
    // after the frame was presented can give transparent pixels even when the menu is visible.
    const [x, top] = await p.evaluate("(() => { const r = view.getBoundingClientRect(); return [r.x, r.y]; })()");
    const clip = { x: x + 24, y: top + 110, width: 1, height: 44, scale: 1 };
    const strip = async () => (await p.call("Page.captureScreenshot", { clip })).data;
    const closed = await strip();
    for (const [size, y] of [["Small", 114], ["Medium", 132], ["Small", 114], ["Medium", 132]]) {
      await p.press([46, 90]);
      await p.until("the menu didn't open", 5000, `${box}.getAttribute("aria-expanded") === "true"`);
      if (await strip() === closed) throw new Error("the open menu isn't visible");
      await p.press([46, y]);
      await p.until("the choice didn't stick", 5000,
        `${box}.getAttribute("aria-expanded") === "false" && ${box}.textContent === "${size}"`);
      for (let i = 0; i < 6; i++) {
        if (await strip() !== closed) throw new Error(`the menu is visible after picking ${size}, sample ${i}`);
      }
    }
  });
}

async function byMouse(p) {
  await p.check("a click presses a button", async () => {
    await p.press(GO);
    await p.did("activated button#go", "the click did something else");
  });
  await p.check("a click on a field types into it, and Tab goes to the next", async () => {
    await p.press(NAME);
    await p.until("the field's text box isn't focused", 5000, "document.activeElement === ime");
    for (const c of "ada") await p.key(c, `Key${c.toUpperCase()}`, c.toUpperCase().charCodeAt(0), c);
    await p.did('edited input#name "ada"', "the keys went elsewhere");
    await p.key("Backspace", "Backspace", 8);
    await p.did('edited input#name "ad"', "Backspace did something else");
    await p.key("z", "KeyZ", 90, undefined, 2); // Ctrl
    await p.did('edited input#name "ada"', "Ctrl+Z didn't undo Backspace");
    await p.key("y", "KeyY", 89, undefined, 2);
    await p.did('edited input#name "ad"', "Ctrl+Y didn't redo Backspace");
    await p.key("Tab", "Tab", 9);
    await p.did("focused input#mail", "Tab did something else");
    await p.key("x", "KeyX", 88, "x");
    await p.did('edited input#mail "x"', "the key went elsewhere");
  });
  await p.check("the wheel scrolls the list under the pointer, then the page", async () => {
    await p.wheel(ROW, 100);
    await sleep(1000);
    await p.press(ROW);
    await p.until("the list is where it was", 5000, "/^activated button#row[1-9]/.test(inputStatus)");
    await p.wheel([BESIDE, 300], 120);
    await p.until("the page didn't scroll", 5000, "view.scrollTop > 100");
  });
  await p.check("a fixed button stays put as the page scrolls", async () => {
    await sleep(500);
    await p.press(PIN);
    await p.did("activated button#pin", "the click did something else");
  });
  await p.check("Record to fix records the clicks on the page, then stops with the inspector open", async () => {
    const says = (words, on) => p.until(`the button doesn't say "${words}"`, 5000,
      `$("record").textContent === "${words}" && $("record").getAttribute("aria-pressed") === "${on}"`);
    await p.evaluate(`$("record").click()`);
    await says("Stop recording", true);
    await p.press(PIN);
    await p.did("activated button#pin", "the click didn't reach the page while it was recorded");
    await p.evaluate(`$("record").click()`);
    await says("Record to fix", false);
    await p.until("the inspector isn't open", 5000, "inspectorOpen");
    await p.evaluate(`$("inspect").click()`);
    await p.until("the inspector didn't close", 5000, "!inspectorOpen");
  });
}

// A long page whose rows are 150px tall, and guessed to be 100px until they're near the view.
const LONG = `<style>
  body { margin: 0; font-size: 16px }
  section { content-visibility: auto; contain-intrinsic-size: 100px }
  button { display: block; box-sizing: border-box; width: 250px; height: 150px; margin: 0 }
</style>${Array.from({ length: 80 }, (_, i) => `<section><button id="far${i}">Row ${i}</button></section>`).join("")}`;

async function farDown(p) {
  await p.check("what's in view stays there as rows above it turn out taller than was guessed", async () => {
    await p.evaluate(`markup = ${JSON.stringify(LONG)}; syncRuin()`);
    await p.until("the long page didn't load", secs * 1000, "view.scrollHeight > 8000");
    // As by the scrollbar.
    await p.evaluate("view.scrollTop = 4000");
    await sleep(500);
    const middle = [100, 300];
    await p.press(middle);
    await p.until("no row is there", 5000, "/^activated button#far[0-9]+$/.test(inputStatus)");
    const row = Number(await p.evaluate("inputStatus.match(/[0-9]+$/)[0]"));
    for (let up = 1; up <= 8; up++) {
      await p.wheel(middle, -150);
      await sleep(400);
      await p.press(middle);
      await p.did(`activated button#far${row - up}`, `the page jumped, ${up} rows up from row ${row}`);
    }
  });
}

// A page that's taller for whoever wants less motion, or more contrast.
const SETTINGS = `<style>
  div { height: 2000px }
  @media (prefers-reduced-motion: reduce) { div { height: 3000px } }
  @media (prefers-contrast: more) { div { height: 4000px } }
</style><div></div>`;

async function userSettings(p) {
  await p.check("a page hears what the user set in their system, as it opens and after", async () => {
    const set = (name, value) => p.call("Emulation.setEmulatedMedia", { features: name ? [{ name, value }] : [] });
    const tall = (height, why) => p.until(why, 10000, `Math.abs(view.scrollHeight - ${height}) < 100`);
    await p.evaluate(`markup = ${JSON.stringify(SETTINGS)}; syncRuin()`);
    await tall(2000, "the page didn't load");
    await set("prefers-reduced-motion", "reduce");
    await tall(3000, "the page didn't hear of less motion");
    await p.evaluate(`markup = ${JSON.stringify(SETTINGS)} + "<p>"; syncRuin()`);
    await sleep(500);
    await tall(3000, "the next page didn't hear of less motion");
    await set("prefers-contrast", "more");
    await tall(4000, "the page didn't hear of more contrast");
    await set();
    await tall(2000, "the page didn't hear that it's as before");
  });
}

// Two words each of Thai, Lao and Khmer, written without a space: a line apiece where lines break between them.
const WORDS = `<style>p { width: 1px; margin: 0; line-height: 500px }</style><p>ภาษาไทย</p><p>ພາສາລາວ</p><p>សៀវភៅថ្មី</p>`;

async function wordsWithoutSpaces(p) {
  await p.check("lines of Thai, Lao and Khmer break between words", async () => {
    await p.evaluate(`markup = ${JSON.stringify(WORDS)}; syncRuin()`);
    await p.until("they don't", secs * 1000, "Math.abs(view.scrollHeight - 3000) < 100");
  });
}

// A phone's browser puts a tab away: it may take the GPU device, stop the frames, or end the worker, and the network may
// not be back when the tab is. Whatever it did, a page chosen after draws, and answers a tap.
async function putAway(p, onGpu = false) {
  const worker = await p.evaluate(`ruin.mode === "worker"`);
  const away = (hidden) => p.evaluate(`Object.defineProperty(document, "hidden", { configurable: true, value: ${hidden} });
    document.dispatchEvent(new Event("visibilitychange")); void 0`);
  // In the worker, without waiting for it to be done.
  const inWorker = (expression) => { p.call("Runtime.evaluate", { expression }, p.workers.at(-1)).catch(() => {}); };
  await p.evaluate(`window.framesDrawn = 0; { const before = drew; drew = (f) => { framesDrawn += f.length; before(f); }; } void 0`);
  let pages = 0;
  const works = async (ms) => {
    await p.evaluate(`framesDrawn = 0; markup = ${JSON.stringify(PAGE)} + "<!-- ${++pages} -->"; syncRuin(); void 0`);
    await p.until("a page chosen after isn't drawn", ms, "framesDrawn > 30 && !status.classList.contains('failed')");
    await p.press(GO);
    await p.did("activated button#go", "a tap after did nothing");
    if (onGpu) await p.until("the GPU doesn't draw after", secs * 1000, ON_GPU);
  };
  const checks = {
    "nothing": () => {},
    "the GPU device": () => p.evaluate(`ruin.send({ type: "lose-gpu" }); void 0`),
    ...(!published && { "the GPU device, and the network for a while": async () => {
      offline = true;
      await p.evaluate(`ruin.send({ type: "lose-gpu" }); void 0`);
      await sleep(4000);
      setTimeout(() => (offline = false), 1000);
    } }),
    ...(worker && onGpu && {
      // As Safari before a fix of November 2026: a worker whose GPU process ended gets no WebGPU again.
      "the GPU device for good": async () => {
        inWorker("navigator.gpu.requestAdapter = async () => null");
        await p.evaluate(`ruin.send({ type: "lose-gpu" }); void 0`);
      },
      "the GPU, unsaid": () => {
        inWorker("GPUBuffer.prototype.mapAsync = () => new Promise(() => {})");
        return () => p.until("nothing noticed", 30000, "gpuLosses === 1");
      },
    }),
    ...(worker && {
      "its frames": () => inWorker("requestAnimationFrame = () => 0"),
      "its worker": () => inWorker("for (;;);"),
    }),
  };
  for (const [lost, lose] of Object.entries(checks)) {
    await p.check(`a tab put away that lost ${lost} works again`, async () => {
      // Each on its own: the page gives up on a GPU lost again and again.
      await p.evaluate(`if (typeof gpuLosses !== "undefined") gpuLosses = 0`);
      await away(true);
      const noticed = await lose();
      await sleep(500);
      await away(false);
      if (noticed) {
        await works(30000);
        await noticed();
      }
      await works(30000);
    });
  }
}

const ON_CPU = "compiling && drawn() === cpuCanvas", ON_GPU = "!compiling && gpuShows && drawn() === gpuCanvas";

async function heldAcross(p) {
  await p.check("a press held as the shaders finish lands, and then the GPU draws", async () => {
    await p.until("the CPU doesn't draw while the shaders compile", 5000, ON_CPU);
    await p.press(GO, async () => {
      await p.evaluate("letCompile()");
      await p.until("the shaders never finished", secs * 1000, "uncompiled === 0");
      await sleep(500);
      if (!await p.evaluate(ON_CPU)) throw new Error("the canvas was swapped under the press");
    });
    await p.did("activated button#go", "the press did something else");
    await p.until("the GPU didn't take over", 10000, ON_GPU);
    await p.press(ROW);
    await p.did("activated button#row0", "a press on the GPU's canvas did something else");
  });
}

async function typedAcross(p) {
  await p.check("typing carries on in its field as the GPU takes over", async () => {
    await p.until("the CPU doesn't draw while the shaders compile", 5000, ON_CPU);
    await p.press(NAME);
    await p.until("the field's text box isn't focused", 5000, "document.activeElement === ime");
    await p.evaluate(`window.left = 0; ime.addEventListener("blur", () => { left++; }); 0`);
    await p.call("Input.insertText", { text: "Ad" });
    await p.evaluate("letCompile()");
    await p.until("the GPU didn't take over", secs * 1000, ON_GPU);
    await p.call("Input.insertText", { text: "a" });
    await p.did('edited input#name "Ada"', "the text went elsewhere");
    if (await p.evaluate("left > 0")) throw new Error("the text box lost the focus, which closes a phone's keyboard");
  });
}

async function putAwayOnGpu(p) {
  if (await p.evaluate(`ruin.mode !== "worker"`)) await p.evaluate("letCompile()");
  await p.until("the GPU didn't take over", secs * 1000, ON_GPU);
  await putAway(p, true);
}

let whole = null;
try {
  const portFile = path.join(profile, "DevToolsActivePort");
  for (let i = 0; !fs.existsSync(portFile) || !fs.readFileSync(portFile, "utf8").includes("\n"); i++) {
    if (i > 600) throw new Error("Chrome didn't start");
    await sleep(100);
  }
  const [port, browserPath] = fs.readFileSync(portFile, "utf8").trim().split("\n");
  whole = await devtools(`ws://127.0.0.1:${port}${browserPath}`);
  const menu = ["a window with Firefox's user agent", { phone: false, firefox: true, query: "&renderer=webgpu" }, choices];
  for (const [name, how, what] of across ? [
    menu,
    ["a phone", { phone: true, query: "&main-thread" }, heldAcross],
    ["a phone", { phone: true, query: "&main-thread" }, typedAcross],
    ["a window", { phone: false, query: "&main-thread" }, heldAcross],
    ["a window", { phone: false, query: "&main-thread" }, typedAcross],
    ["a phone, on the GPU", { phone: true }, putAwayOnGpu],
    ["a phone, on the GPU, with Ruin in the page", { phone: true, query: "&main-thread" }, putAwayOnGpu],
  ] : [
    menu,
    ["a phone", { phone: true }, byFinger],
    ["a phone, with Ruin in the page", { phone: true, query: "&main-thread" }, byFinger],
    ["a window", { phone: false }, byMouse],
    ["a window, without what screen readers read", { phone: false, query: "&no-access" }, byMouse],
    ["a window", { phone: false }, farDown],
    ["a window", { phone: false }, userSettings],
    ["a window", { phone: false }, wordsWithoutSpaces],
    ["a window, with Ruin in the page", { phone: false, query: "&main-thread" }, farDown],
    ["a phone", { phone: true }, putAway],
    ["a phone, with Ruin in the page", { phone: true, query: "&main-thread" }, putAway],
  ]) {
    const p = await open(whole, port, name, how);
    await what(p);
    await p.close();
  }
} catch (e) {
  failures.push(e.message);
}
// Asked to close first: the process started here may only have started the browser (Edge's does), and killing it would
// leave the browser running.
await Promise.race([whole?.call("Browser.close").catch(() => {}), sleep(5000)]);
browser.kill();
server.close();
// Windows may keep a file of it open a while: that says nothing of the input.
try {
  fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
} catch (e) {
  console.warn(`left behind: ${e.message}`);
}
console.log(failures.length ? `input is broken in the web build:\n  ${failures.join("\n  ")}` : "the web build takes input");
process.exit(failures.length ? 1 : 0);
