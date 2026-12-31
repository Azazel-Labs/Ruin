#!/usr/bin/env node
// Opens the packed film in headless Chrome, straight from disk or, where it has files beside it, from a server here, and uses it: starts it with a click, pauses it, drags
// along the bar, and looks at every scene. Fails on an error, a scene that shows nothing, sound that isn't running, or
// a request for any other file, and watches the bar it has while it arrives. Pages runs it before it publishes the film.
//
//   node examples/film/player/check.mjs film.html [--phone|--tall] [--cpu] [--gpu] [--out DIR]
//
// --phone uses a phone's screen, held sideways, and touch, and --tall the same phone held upright. --cpu hides WebGPU,
// where the browser has it, and --gpu fails where it hasn't. --out keeps a picture of each scene. Needs Chrome (CHROME names it, if it's not in the usual place).
import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { pathToFileURL } from "node:url";

const args = process.argv.slice(2);
const at = args.indexOf("--out");
const out = at < 0 ? null : path.resolve(args.splice(at, 2)[1]);
const tall = args.includes("--tall"), phone = tall || args.includes("--phone");
const file = path.resolve(args.find((a) => !a.startsWith("--")) ?? "film.html");
const [width, height, density] = tall ? [390, 760, 3] : phone ? [844, 390, 3] : [1280, 720, 1];
// A place on the film, over the bar and the panel.
const onFilm = tall ? height / 5 : height / 3;
if (out) fs.mkdirSync(out, { recursive: true });

const chrome = process.env.CHROME ?? [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium",
].find((p) => fs.existsSync(p));
if (!chrome) throw new Error("no Chrome found: set CHROME to its path");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "ruin-film-"));
const browser = spawn(chrome, ["--headless=new", "--no-first-run", "--mute-audio", `--user-data-dir=${profile}`,
  "--remote-debugging-port=0", "about:blank"], { stdio: "ignore" });

const wrong = [];
const expect = (ok, what) => {
  console.log(`${ok ? "ok" : "WRONG"}: ${what}`);
  if (!ok) wrong.push(what);
};
// The page and what's beside it, as a website has them. `half` answers for the film itself, `holds` says which files wait
// until it's gone, and `fails` which break off.
const folder = path.dirname(file), streamed = !fs.readFileSync(file, "utf8").includes("const film_file = null;");
const server = { url: "", half: null, holds: null, fails: null };
const site = http.createServer(async (request, response) => {
  const name = decodeURIComponent(request.url.slice(1)), film = streamed ? /^files\/film-/.test(name) : name === "";
  const from = name === "" ? file : path.join(folder, name);
  if (name !== "" && !/^files\/[\w.-]+$/.test(name) || !fs.existsSync(from)) return response.writeHead(404).end();
  while (server.holds?.(name)) await sleep(20);
  if (server.fails?.(name)) return response.destroy();
  const bytes = fs.readFileSync(from);
  response.writeHead(200, { "Content-Type": name === "" ? "text/html; charset=utf-8" : "application/octet-stream", ...(server.half ? {} : { "Content-Length": bytes.length }), "Cache-Control": "no-store" });
  if (film && server.half) return server.half(response, bytes, streamed ? 0 : bytes.indexOf("film_parts.here();"));
  response.end(bytes);
});
await new Promise((r) => site.listen(0, "127.0.0.1", r));
server.url = `http://127.0.0.1:${site.address().port}/`;
// The film as one file is opened straight from disk.
const address = streamed ? server.url : pathToFileURL(file).href;

let socket;
try {
  const portFile = path.join(profile, "DevToolsActivePort");
  for (let i = 0; !fs.existsSync(portFile) || !fs.readFileSync(portFile, "utf8").includes("\n"); i++) {
    if (i > 600) throw new Error("Chrome didn't start");
    await sleep(100);
  }
  const port = fs.readFileSync(portFile, "utf8").split("\n")[0].trim();
  const target = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page");
  socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => ((socket.onopen = resolve), (socket.onerror = reject)));
  const pending = new Map(), asked = [];
  let next = 0;
  socket.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.id) pending.get(m.id)?.(m);
    else if (m.method === "Runtime.exceptionThrown") wrong.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    else if (m.method === "Runtime.consoleAPICalled" && ["error", "warning"].includes(m.params.type)) {
      wrong.push(m.params.args.map((a) => a.value ?? a.description).join(" "));
    } else if (m.method === "Network.requestWillBeSent" && !/^(data|blob):/.test(m.params.request.url)) asked.push(m.params.request.url);
  };
  const call = (method, params = {}) => new Promise((resolve, reject) => {
    const id = ++next;
    pending.set(id, (m) => (pending.delete(id), m.error ? reject(new Error(`${method}: ${m.error.message}`)) : resolve(m.result)));
    socket.send(JSON.stringify({ id, method, params }));
  });
  const evaluate = async (expression) => {
    const r = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  const press = async (type, x, y) => phone
    ? call("Input.dispatchTouchEvent", { type: { down: "touchStart", move: "touchMove", up: "touchEnd" }[type], touchPoints: type === "up" ? [] : [{ x, y }] })
    : call("Input.dispatchMouseEvent", { type: { down: "mousePressed", move: "mouseMoved", up: "mouseReleased" }[type], x, y, button: "left", buttons: type === "up" ? 0 : 1, clickCount: 1 });
  // The page may be busy when an input is sent, so it's waited for until the page has taken it in.
  const release = async (x, y) => {
    const before = await evaluate("releases");
    await press("up", x, y);
    for (let i = 0; i < 300 && (await evaluate("releases")) === before; i++) await sleep(20);
  };
  const tap = async (x, y) => (await press("down", x, y), await release(x, y));
  // Two frames on: what was asked for is drawn.
  const drawn = () => evaluate("new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(r))))");
  // How many colors the screen shows, looked at small, over the bar.
  const colors = async () => {
    const { data } = await call("Page.captureScreenshot", { format: "png", clip: { x: 0, y: 0, width, height: height * 0.8, scale: 320 / width } });
    return evaluate(`(async () => {
      const image = await createImageBitmap(await (await fetch("data:image/png;base64,${data}")).blob());
      const c = new OffscreenCanvas(image.width, image.height).getContext("2d");
      c.drawImage(image, 0, 0);
      return new Set(new Uint32Array(c.getImageData(0, 0, image.width, image.height).data.buffer)).size;
    })()`);
  };

  await call("Runtime.enable");
  await call("Network.enable");
  await call("Page.enable");
  await call("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: density, mobile: phone });
  if (phone) await call("Emulation.setTouchEmulationEnabled", { enabled: true });
  // Where the sounds go is noted, to see that they're running.
  await call("Page.addScriptToEvaluateOnNewDocument", { source: `
    const Context = AudioContext;
    globalThis.contexts = []; globalThis.sounds = 0;
    globalThis.AudioContext = class extends Context { constructor(...a) { super(...a); contexts.push(this); } };
    globalThis.releases = 0;
    addEventListener("pointerup", () => releases++);
    const start = AudioBufferSourceNode.prototype.start;
    globalThis.lines = 0;
    // The narrator's lines start with a place to start from.
    AudioBufferSourceNode.prototype.start = function (...a) { a.length > 1 ? lines++ : sounds++; return start.apply(this, a); };
    // What reaches the speaker is measured too: the loudest sample so far.
    globalThis.loudest = 0;
    const connect = AudioNode.prototype.connect;
    AudioNode.prototype.connect = function (to, ...a) {
      if (to instanceof AudioDestinationNode) {
        const heard = new AnalyserNode(this.context, { fftSize: 32768 }), samples = new Float32Array(32768);
        connect.call(this, heard);
        setInterval(() => {
          heard.getFloatTimeDomainData(samples);
          for (const s of samples) loudest = Math.max(loudest, Math.abs(s));
        }, 200);
      }
      return connect.call(this, to, ...a);
    };` });
  // As on an iPhone, where the page has to say that it plays a film.
  if (phone) {
    await call("Page.addScriptToEvaluateOnNewDocument", { source: "Object.defineProperty(Navigator.prototype, 'audioSession', { value: { type: 'auto' } });" });
  }
  // Whether the screen is kept on: by the browser, or by a video that plays where it refuses, as on the phone here.
  await call("Page.addScriptToEvaluateOnNewDocument", { source: `
    globalThis.locks = 0;
    WakeLock.prototype.request = async () => {
      if (${phone}) throw new DOMException("refused", "NotAllowedError");
      locks++;
      return Object.assign(new EventTarget(), { release: async () => { locks--; } });
    };` });
  const stays = () => evaluate(phone
    ? "(() => { const v = document.getElementById('awake'); return !v.paused && v.currentTime > 0 && !v.muted && !v.loop && v.duration > player.length(); })()"
    : "locks === 1");
  const sleeps = () => evaluate("locks === 0 && document.getElementById('awake').paused");
  if (args.includes("--cpu")) {
    await call("Page.addScriptToEvaluateOnNewDocument", { source: "Object.defineProperty(Navigator.prototype, 'gpu', { get: () => undefined });" });
  }
  // While it arrives: the server sends half of the film, waits, and then sends the rest or ends there.
  for (const whole of [true, false]) {
    let goOn;
    server.half = (response, bytes, from) => {
      response.write(bytes.subarray(0, from + (bytes.length - from) / 2));
      goOn = () => whole ? response.end(bytes.subarray(from + (bytes.length - from) / 2)) : streamed ? response.destroy() : response.end();
    };
    if (whole) await call("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
    await call("Page.navigate", { url: server.url });
    let far = 0;
    for (let i = 0; i < 300 && (far = await evaluate("document.querySelector('#loading progress')?.value ?? 0")) < 0.45; i++) await sleep(100);
    if (whole) {
      const shoot = async (name) => {
        if (out) fs.writeFileSync(path.join(out, name), Buffer.from((await call("Page.captureScreenshot", { format: "png" })).data, "base64"));
      };
      expect(far >= 0.4 && far < 0.6, `a bar shows how much is here (${Math.round(far * 100)}%)`);
      expect(await evaluate("document.getElementById('doing').textContent === 'Loading the film' && !document.getElementById('loading').getAnimations({ subtree: true }).some((a) => a.effect.getTiming().iterations === Infinity)"),
        "it says what it's doing, and nothing moves for whoever asks for that");
      await sleep(700);
      await shoot("loading.png");
      // The state after that: all here, and not compiled yet.
      expect(await evaluate("loading.arrived(1), document.querySelector('#loading progress:indeterminate') && document.getElementById('doing').textContent") === "Getting the film ready", "then that it's getting ready");
      await shoot("readying.png");
    }
    goOn();
    server.half = null;
    const done = whole ? "!!globalThis.player?.frame && !document.getElementById('loading')" : "!document.getElementById('trouble').hidden";
    for (let i = 0; i < 300 && !(await evaluate(done)); i++) await sleep(100);
    expect(await evaluate(done), whole ? "the cover takes the bar's place" : "a film that didn't arrive whole says so");
  }
  await call("Emulation.setEmulatedMedia", { features: [] });
  await call("Page.navigate", { url: address });
  for (let i = 0; !(await evaluate("!!globalThis.player?.frame")); i++) {
    if (i > 300 || !(await evaluate("document.getElementById('trouble')?.hidden ?? true"))) {
      throw new Error(`the player didn't start: ${await evaluate("document.body.innerText")}`);
    }
    await sleep(100);
  }
  await drawn();
  const [ready, first] = await evaluate("['compiled', 'drawn'].map((n) => performance.getEntriesByName(n)[0]?.startTime ?? 0)");
  console.log(`it's compiled after ${(ready / 1000).toFixed(2)} s, and its first frame is there after ${(first / 1000).toFixed(2)}`);
  const picture = async (name) => {
    if (out) fs.writeFileSync(path.join(out, `${name}.png`), Buffer.from((await call("Page.captureScreenshot", { format: "png" })).data, "base64"));
  };
  await picture("cover");
  // How opaque the controls' canvas is in the middle: whole with the cover on it, and clear over the film.
  const cover = () => evaluate("(() => { const c = document.getElementById('controls'); return c.getContext('2d').getImageData(c.width / 2, c.height / 5, 1, 1).data[3]; })()");
  expect(await cover() === 255, "its cover shows");
  expect(await evaluate("!player.playing()"), "it waits to be started");
  // The cover's button.
  await tap(width / 2, height * 0.71);
  await sleep(1500);
  const time = await evaluate("player.time()");
  expect(await cover() === 0, "the cover goes");
  expect(time > 0.3 && await evaluate("player.playing()"), `a press on Play starts it (${time.toFixed(2)} s after 1.5)`);
  // A busy computer takes a while to start its sound.
  for (let i = 0; i < 80 && await evaluate("sounds === 0 || loudest <= 0.02"); i++) await sleep(100);
  expect(await evaluate("contexts.length === 1 && contexts[0].state === 'running' && sounds > 0"), "its sounds play");
  const loudest = await evaluate("loudest");
  expect(loudest > 0.02 && loudest < 1, `they can be heard, and don't clip (loudest ${loudest.toFixed(3)} of 1)`);
  const along = () => evaluate("(() => { const q = document.getElementById('quiet'); return !q.paused && q.currentTime > 0 && !q.error; })()");
  if (phone) expect(await along() && await evaluate("navigator.audioSession.type === 'playback'"), "a phone on silent is told that it's a film");
  expect(await stays(), "the screen stays on while it plays");
  // The film goes from side to side.
  const [left, across] = await evaluate("(() => { const r = document.getElementById('film').getBoundingClientRect(); return [r.left, r.width]; })()");
  expect(left < 1 && across > width - 2, `it's as wide as the screen (${across.toFixed(1)} of ${width})`);
  expect(await evaluate("getComputedStyle(document.documentElement).backgroundColor === getComputedStyle(document.body).backgroundColor && document.documentElement.style.background !== ''"),
    "what a phone keeps around the page can have the scene's color");
  // A click on the film pauses it. A finger's first tap brings the bar back, if it's away.
  await tap(width / 2, onFilm);
  await drawn();
  if (phone && await evaluate("player.playing()")) await tap(width / 2, onFilm);
  await drawn();
  expect(await evaluate("!player.playing()"), "a press on the film pauses it");
  if (phone) expect(await evaluate("document.getElementById('quiet').paused"), "the silent sound pauses with it");
  expect(await sleeps(), "the screen may go off once it's paused");
  // A phone call or another app can put the sound to sleep: the next press wakes it.
  await evaluate("contexts[0].suspend().then(() => true)");
  await tap(width / 2, onFilm);
  for (let i = 0; i < 20 && await evaluate("contexts[0].state !== 'running'"); i++) await sleep(100);
  expect(await evaluate("contexts[0].state === 'running'"), "a press wakes a sound that was put to sleep");
  if (await evaluate("player.playing()")) await evaluate("player.key(' ')");
  await drawn();
  await picture("paused");
  // Along the bar.
  const bar = phone ? height - 30 : height - 36;
  await press("down", width * 0.4, bar);
  await press("move", width * 0.5, bar);
  await drawn();
  await picture("seeking");
  await release(width * 0.5, bar);
  const sought = await evaluate("player.time()");
  expect(sought > 60, `a drag along the bar goes there (${sought.toFixed(1)} s)`);
  await call("Input.dispatchKeyEvent", { type: "keyDown", key: "ArrowRight" });
  await drawn();
  expect(Math.abs(await evaluate("player.time()") - sought - 5) < 0.01, "the right arrow goes on 5 seconds");
  // Four and a half seconds in, the narrator is in the middle of the first line.
  const said = await evaluate("player.seek(4.5), lines");
  if (!await evaluate("player.playing()")) await evaluate("player.key(' ')");
  for (let i = 0; i < 30 && await evaluate("lines") === said; i++) await sleep(100);
  expect(await evaluate("lines") === said + 1, "the narrator goes on from the middle of a line");
  await evaluate("player.key(' ')");

  // The voice and pictures that aren't here yet: the film stands still, says so, and goes on with them.
  if (streamed) {
    const play = (on) => evaluate(`void (player.playing() === ${on} || player.key(' '))`);
    const until = async (what) => { for (let i = 0; i < 150 && !(await evaluate(what)); i++) await sleep(100); return evaluate(what); };
    await until("player.wants().length === 0");
    expect(asked.length > 10 && asked.length < 200, `what the film needs next is fetched ahead, and no more (${asked.length} files so far)`);
    for (const [what, how, says] of [["slow", "holds", "Loading the film"], ["lost", "fails", "Waiting for the connection"]]) {
      server[how] = (name) => name !== "";
      // In the middle of a line that's far from what's been fetched.
      const to = what === "slow" ? 400.6 : 1500.6;
      const lines = await evaluate(`player.seek(${to}), lines`);
      await play(true);
      expect(await until(`player.why() === ${JSON.stringify(says)}`), `where the connection is ${what} it says "${says}"`);
      expect(await until(`document.getElementById('said').textContent === ${JSON.stringify(says)}`), "to someone who can't see it, too");
      await picture(what);
      const time = await evaluate("player.time()");
      await sleep(1000);
      expect(await evaluate("player.time()") === time && await evaluate("lines") === lines, `the film stands still meanwhile (${time.toFixed(2)} s)`);
      server[how] = null;
      expect(await until(`player.time() > ${time + 0.5} && player.why() === ''`), "and goes on by itself");
      expect(await until(`lines > ${lines}`), "with the narrator");
      await play(false);
    }
    await until("player.wants().length === 0");
  }

  for (let i = 0; i < 600 && args.includes("--gpu") && !(await evaluate("player.on_gpu()")); i++) await sleep(100);
  const gpu = await evaluate("player.on_gpu()");
  console.log(`the ${gpu ? "GPU" : "CPU"} draws it`);
  if (args.includes("--gpu")) expect(gpu, "the GPU takes over");
  const scenes = await evaluate("[...player.scenes()]");
  let slowest = 0;
  for (const [i, start] of scenes.entries()) {
    const end = scenes[i + 1] ?? await evaluate("player.length()");
    const middle = start + (end - start) * 0.6;
    await evaluate(`player.seek(${middle})`);
    for (let i = 0; i < 100 && (await drawn(), await evaluate("player.lacks()")); i++) await sleep(50);
    await drawn();
    const seen = await colors();
    if (seen < 8) expect(false, `scene ${i} shows something (${seen} colors)`);
    if (out) await picture(`scene-${String(i).padStart(2, "0")}`);
    // A second of it, for how long its frames take.
    await evaluate("void (player.playing() || player.key(' '))");
    await sleep(1000);
    const [size, took] = await evaluate("[...player.measured()]");
    await evaluate("void (player.playing() && player.key(' '))");
    slowest = Math.max(slowest, took);
    console.log(`scene ${i} at ${middle.toFixed(1)} s: ${seen} colors, ${size} wide, ${took.toFixed(1)} ms a frame`);
  }
  expect(true, `${scenes.length} scenes show`);
  // In another language: the address's, then the menu's by key, which the next visit starts in.
  const visit = async (hash) => {
    await evaluate(`location.hash = ${JSON.stringify(hash)}, globalThis.player = null`);
    await call("Page.reload");
    for (let i = 0; i < 300 && !(await evaluate("!!globalThis.player?.frame")); i++) await sleep(100);
    await drawn();
    return evaluate("document.documentElement.lang");
  };
  if (!process.env.FILM_ENGLISH) {
    expect(await visit("#1:23&lang=fr") === "fr" && await evaluate("document.title === 'La vie secrète d’un bouton'"), "#lang=fr opens it in French");
    expect(Math.abs(await evaluate("player.time()") - 83) < 0.01, "at the time that's in the address too");
    await picture("french");
    for (const key of ["l", "ArrowRight", "Enter"]) {
      await evaluate(`player.key(${JSON.stringify(key)})`);
      await drawn();
      if (key === "ArrowRight") await picture("languages");
    }
    expect(await evaluate("document.documentElement.lang") === "de", "its menu changes that");
    expect(await visit("") === "de", "and it opens in the language chosen last");
  }
  const others = asked.map((url) => url.split("#")[0])
    .filter((url) => url !== address && url !== server.url && url !== `${server.url}favicon.ico` && !(streamed && url.startsWith(`${server.url}files/`)));
  expect(!others.length, `it asks for no other file ${others.join(" ")}`);
} catch (e) {
  wrong.push(e.message);
} finally {
  socket?.close();
  site.closeAllConnections();
  site.close();
  const closed = new Promise((r) => browser.on("exit", r));
  browser.kill();
  await closed;
  // Its helpers may hold on to their files a little longer: it's the system's temporary folder, so they can stay.
  try {
    fs.rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  } catch {}
}
if (wrong.length) {
  console.error(`the film's player is broken:\n  ${wrong.join("\n  ")}`);
  process.exit(1);
}
