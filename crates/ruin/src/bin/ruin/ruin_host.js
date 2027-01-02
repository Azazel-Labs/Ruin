// Runs Ruin for the playground: one Playground (ruin-web, built with wasm-bindgen) on a canvas, handed the page's
// messages (Ruin's protocol, one string each: see ruin-web's protocol module) and drawing a frame every display
// frame. The playground runs it in a dedicated worker it hands its canvases to, so style, layout, paint and the
// GPU's submissions all happen off the page's thread; where a browser can't do that, or with ?main-thread, it runs
// in the page itself. Either way it says the same things back: `loading` (how its start is getting on), `ready`,
// `access` (what changed for screen readers: see ruin_access.js), `frames` (what was drawn, and how many files the page still waits for, for the status line), `reply` (what an
// input or an edit did), `kept` (what it downloaded, for a new worker to start from), `lost` (the browser took the GPU
// device away: the page makes a new worker, and in the page itself Ruin loads afresh), `panic` and `error`.
//
// A page that shows Ruin's drawing somewhere of its own (on a panel in a headset: vr.js) starts the worker with
// `{ handOver: true }` instead of canvases (and `noGpu: true` to draw on the CPU). Ruin then draws a frame for each
// `{ type: "tick" }`, not each display frame, as a browser stops those while a headset shows a page. Each is answered by
// `ticked`, after a `picture` when the page changed: an ImageBitmap (`bitmap`) of the GPU's drawing, or the CPU's pixels
// (`pixels`, RGBA).

// Where the playground's files are. A worker made from the page's own copy of this script is told by its first message.
let site = import.meta.url;

// How often it's checked that the browser hasn't taken the GPU device away, and that frames still come.
const LOST_MS = 500;
// The checks in a row without a frame, the page in view, after which a timer draws them instead of the browser.
const STALLED = 4;
// The checks the GPU has to answer in once the page came back. At other times silence only means it's busy, for a minute
// where it draws in software.
const GPU_SILENT = 20;
// The waits before Ruin is started again when it couldn't, or when the GPU went away soon after the last start, in
// milliseconds: the last one is kept to from there on. The page shown again, or a new one, ends the wait.
const AGAIN_MS = [1000, 2000, 5000, 15000];
// A Ruin that ran this long had started well: the waits begin again from the first.
const LASTED_MS = 10000;
// How often the page hears about frames that change nothing it acts on: as often as its status line changes.
const STATUS_MS = 250;
// A panic stops the module for good: it's loaded afresh, unless it panicked this recently before.
const RESTART_MS = 5000;
// Fonts for the scripts the built-in Inter lacks, as `ruin render` and `ruin view` have them: fetched the first
// time a page has text in one, since a page in the browser can't read the fonts installed here.
const FALLBACKS = [
  { url: "fonts/NotoSansArabic.ttf", script: /[\u0600-\u06ff\u0750-\u077f\u08a0-\u08ff\ufb50-\ufdff\ufe70-\ufeff]/ },
  { url: "fonts/NotoSansHebrew.ttf", script: /[\u0590-\u05ff\ufb1d-\ufb4f]/ },
];

// The longest a frame spends taking in files that arrived, in milliseconds: decoding a big image takes a while, so a page
// of them takes in a few a frame.
const TAKE_MS = 6;
// The waits before a download that failed on the way is tried again, in milliseconds.
const RETRY_MS = [500, 2000];

// Ruin's files, by what they draw with: WebGPU, and WebGL 2 for a browser without it, which the most of them never
// download. Either draws on the CPU as well.
const FILES = { webgpu: "ruin_web", webgl2: "ruin_webgl", cpu: "ruin_web" };
// The bytes of each file their WebAssembly is packed in too, .br and .gz, by name: scripts/web-pack.mjs, which packs them,
// writes this. A server may pack those once more on the way, and then says how much it sends, not how much arrives.
const PACKED = null;

const scratch = () => typeof OffscreenCanvas !== "undefined" ? new OffscreenCanvas(1, 1) : document.createElement("canvas");

// Whether a canvas can be had for WebGPU: some browsers have `navigator.gpu` and nothing behind it.
function givesWebGpu() {
  try {
    return !!navigator.gpu && !!scratch().getContext("webgpu");
  } catch {
    return false;
  }
}

// Whether there's a GPU behind it, which takes a while to say.
async function hasAdapter() {
  try {
    return !!(await navigator.gpu.requestAdapter());
  } catch {
    return false;
  }
}

// Whether WebGL 2 draws with a graphics card, and compiles Ruin's shaders in seconds. Where the browser draws it in
// software, Ruin's own drawing on the CPU is the quicker one. Browsers on Windows put it through Direct3D 11, whose
// compiler keeps several cores busy with those shaders for minutes; nearly all of them have WebGPU.
const CPU_IS_BETTER = /swiftshader|llvmpipe|softpipe|software|basic render|direct3d/i;
function hasWebGl2() {
  try {
    const gl = scratch().getContext("webgl2", { failIfMajorPerformanceCaveat: true });
    if (!gl) return false;
    const info = gl.getExtension("WEBGL_debug_renderer_info");
    const card = String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
    // A page has only so many contexts.
    gl.getExtension("WEBGL_lose_context")?.loseContext();
    return !CPU_IS_BETTER.test(card);
  } catch {
    return false;
  }
}

export class Host {
  // `post(message)` is where what Ruin says goes: the page's handler, or the worker's `postMessage`. `wasm`, `code` and
  // `draws` are what a worker before `kept`; `replaced` is whether the page makes a new worker once this one lost the GPU.
  // `draws` alone has Ruin draw with that ("webgpu", "webgl2" or "cpu") and not look for the best.
  // `hdr` keeps colors past white: `true` on a screen that shows them, `false` for them only to glow.
  constructor(post, { wasm = null, code = null, draws = null, replaced = false, hdr = undefined } = {}) {
    this.post = post;
    this.hdr = hdr;
    this.replaced = replaced;
    this.over = false;
    this.ruin = null;
    this.module = null;
    this.canvases = null;
    this.generation = 0;
    this.restarted = -Infinity;
    // Ruin's WebAssembly, compiled, and its JavaScript, kept to start it afresh with: a phone that wakes often has no
    // network yet.
    this.wasm = wasm;
    this.code = code;
    // What it draws with, by the file that's loaded, and what stops that file's download.
    this.draws = draws;
    this.downloading = null;
    // Whether Ruin has started once, whether it's starting, and the start that waits its turn, with its timer.
    this.began = false;
    this.starting = false;
    this.next = null;
    this.timer = 0;
    this.tries = 0;
    this.startedAt = -Infinity;
    // Messages that came while Ruin loaded, taken once it has.
    this.queue = [];
    // What a Ruin loaded afresh after a panic is told again: the page, and the last of each setting.
    this.page = null;
    this.settings = new Map();
    // The fallback fonts asked for (by URL) and those fetched, in the order they came, to give a Ruin loaded
    // afresh too.
    this.fallbacksAsked = new Set();
    this.fallbacks = [];
    // The files a page names (images, style sheets, animations, fonts) being fetched, by the addresses it calls them,
    // and those that arrived, for the next frames to take in.
    this.fetching = new Set();
    this.arrived = [];
    this.clockStart = performance.now();
    this.running = false;
    this.stopped = false;
    // The loop that draws now: an older one ends. The checks since its last frame, and whether a timer drives it.
    this.loop = 0;
    this.quiet = 0;
    this.timed = false;
    // The checks the GPU has left to answer in, once it was asked for a sign of life, whether no frame was drawn since,
    // and the checks without a frame when it answered.
    this.silent = null;
    this.idle = false;
    this.answered = null;
    this.hidden = !!globalThis.document?.hidden;
    this.frames = [];
    this.lastPost = 0;
    this.lastFrame = 0;
    this.shown = "";
    // The next frame is drawn, or the CPU's copied into its canvas, changed or not: the browser cleared the canvas.
    this.repaint = false;
    // Frames are drawn when they're asked for, and handed over (see above), once one was.
    this.handOver = false;
    this.handed = false;
    // Not each frame: a worker's requestAnimationFrame may stop for good when the browser's GPU process ends, or while
    // the tab is put away.
    setInterval(() => {
      if (this.stopped || !this.ruin) return;
      if (this.ruin.gpu_lost() || this.gpuSilent()) {
        this.lost();
      } else if (this.running && !this.hidden && ++this.quiet >= STALLED) {
        // A browser waits for a busy GPU before the next frame: it's only stalled when the GPU isn't, and one that took
        // long to answer takes as long again to show what it drew.
        if (this.onGpu() && this.answered === null) {
          if (this.silent === null) this.askGpu(Infinity);
        } else if (this.quiet >= (this.answered ?? 0) + 2 + Math.max(0, (this.answered ?? 0) - STALLED)) {
          this.timed = true;
          this.runAfresh();
        }
      }
    }, LOST_MS);
  }

  // Asks the GPU for a sign of life, in `checks` checks, or sooner if it was asked for one sooner: a browser may lose it
  // with a tab put away and not say so.
  askGpu(checks) {
    checks = Math.min(checks, this.silent ?? checks);
    this.silent = this.onGpu() && this.ruin.ask_gpu() ? checks : null;
    this.idle = true;
    this.answered = null;
  }

  // Whether it answered that it's gone, or didn't in time.
  gpuSilent() {
    if (this.silent === null || this.hidden) return false;
    const answer = this.ruin.gpu_answer();
    if (answer === undefined) return --this.silent <= 0;
    this.silent = null;
    // It may be busy with a frame drawn since.
    this.answered = this.idle ? this.quiet : null;
    return !answer;
  }

  // The page's canvases were cleared, or may have been.
  reshow() {
    this.repaint = true;
  }

  // Canvases nobody sees, to draw in and hand over from.
  ownCanvases() {
    this.handOver = true;
    this.handed = false;
    return Array.from({ length: 4 }, () => new OffscreenCanvas(1, 1));
  }

  // The page is shown again after it was put away, when a browser may have cleared its canvases, stopped its frames or
  // left a start undone.
  comeBack() {
    this.hidden = false;
    this.reshow();
    this.wake();
    this.timed = false;
    if (this.running) this.runAfresh();
    if (this.ruin && !this.stopped) this.askGpu(GPU_SILENT);
  }

  // Starts Ruin now if it isn't running and waits to be started again, or gave up.
  wake() {
    if (this.next) this.now();
    else if (!this.ruin && !this.starting && !this.over && this.canvases) this.restart();
  }

  // Does `next`, a start of Ruin, after `wait` milliseconds, or as soon as `wake` is called.
  later(next, wait) {
    this.next = next;
    this.timer = setTimeout(() => this.now(), wait);
  }

  now() {
    clearTimeout(this.timer);
    const next = this.next;
    this.next = null;
    next();
  }

  // Seconds since the page was loaded: its animations start as it's shown.
  clock() {
    return (performance.now() - this.clockStart) / 1000;
  }

  // Finds what Ruin can draw with here. A browser that seems to have WebGPU is taken at its word, so that Ruin's download
  // doesn't wait: if there's no GPU behind it after all, Ruin is loaded again, for WebGL 2.
  choose() {
    if (givesWebGpu()) {
      this.draws = "webgpu";
      hasAdapter().then((has) => {
        if (has || this.draws !== "webgpu" || !hasWebGl2()) return;
        this.draws = "webgl2";
        this.wasm = this.code = null;
        this.downloading?.abort();
        if (this.canvases && !this.over) this.restart();
      });
    } else {
      this.draws = hasWebGl2() ? "webgl2" : "cpu";
    }
  }

  // Loads Ruin to draw into `gpu`, with WebGPU or WebGL 2, or `cpu` on the CPU where there's neither, and its inspector
  // into `overlay` with WebGPU, else `overlayCpu`. All are canvases in the page or offscreen canvases handed to the
  // worker.
  async start(gpu, cpu, overlay, overlayCpu) {
    // A browser takes a 2D canvas's memory back from a tab put away, and gives it back cleared.
    if (gpu !== this.canvases?.[0]) {
      this.canvases = [gpu, cpu, overlay, overlayCpu];
      for (const canvas of [cpu, overlayCpu]) canvas.addEventListener?.("contextrestored", () => this.reshow());
    }
    // The first start says how it's getting on, for the page to show until the first frame: the download, then
    // the start itself. That's quick, as the CPU draws until the browser has compiled Ruin's shaders for WebGPU. A
    // start after a panic is quiet: the last frame is still up.
    const generation = this.generation, first = !this.began;
    if (!this.draws) this.choose();
    const loading = (message) => { if (first) this.post({ type: "loading", ...message }); };
    let m = null;
    this.starting = true;
    try {
      for (let tries = 0; !m; tries++) {
        loading({ step: "download", loaded: 0, total: 0 });
        try {
          m = await this.download((loaded, total) => loading({ step: "download", loaded, total }));
        } catch (e) {
          if (generation !== this.generation) return;
          if (!first || tries >= RETRY_MS.length) throw e;
          await new Promise((r) => setTimeout(r, RETRY_MS[tries]));
        }
        // Started again meanwhile.
        if (generation !== this.generation) return;
      }
    } finally {
      if (generation === this.generation) this.starting = false;
    }
    loading({ step: "start" });
    // A canvas has one kind of context: the GPU gets none of this one, and the CPU draws.
    if (this.draws === "cpu") gpu.getContext("2d");
    const offscreen = typeof OffscreenCanvas !== "undefined" && gpu instanceof OffscreenCanvas;
    const ruin = offscreen ? m.playground_offscreen(gpu, overlay, this.hdr) : m.playground(gpu, overlay, this.hdr);
    this.module = m;
    this.ruin = ruin;
    if (this.handOver) ruin.hand_over();
    this.began = true;
    this.startedAt = performance.now();
    for (const font of this.fallbacks) ruin.add_fallback_font(font);
    this.post({ type: "ready" });
    for (const message of this.settings.values()) this.receive(message);
    // What came while it loaded is answered now, as a message, since whoever sent it has moved on: an edit's
    // sender still waits on its answer.
    const queued = this.page ? [this.page, ...this.queue] : this.queue;
    this.queue = [];
    for (const message of queued) {
      const json = this.receive(message);
      if (json) this.post({ type: "reply", json });
    }
    this.run();
  }

  // Ruin's module, ready to make a Ruin with: each time a new one, as a panic stops a module for good. What's downloaded
  // is kept, so only the first needs the network.
  async download(progress) {
    const draws = this.draws;
    try {
      return await this.load(FILES[draws], progress);
    } catch (e) {
      // A site may not have the file for WebGL 2.
      if (draws !== "webgl2" || this.draws !== draws) throw e;
      this.draws = "cpu";
      this.wasm = this.code = null;
      return this.load(FILES.cpu, progress);
    }
  }

  async load(name, progress) {
    let m = null;
    if (this.code) {
      const url = URL.createObjectURL(new Blob([this.code], { type: "text/javascript" }));
      // Where a site's rules don't let a script be made here, it's loaded again.
      m = await import(url).catch(() => null);
      URL.revokeObjectURL(url);
    }
    m ??= await import(new URL(`./${name}.js` + (this.generation ? "?restart=" + this.generation : ""), site));
    let wasm = this.wasm;
    if (!wasm) {
      this.downloading = new AbortController();
      const { signal } = this.downloading, file = `./${name}_bg.wasm`;
      wasm = await fetchWasm(file, PACKED, progress, signal).then(compile).catch((e) => {
        if (!PACKED || signal.aborted) throw e;
        console.warn("Ruin's packed download didn't work:", e);
        return fetchWasm(file, null, progress, signal).then(compile);
      });
      // Another is wanted by now.
      if (FILES[this.draws] !== name) throw new Error(`${name} isn't wanted any more`);
      this.wasm = wasm;
    }
    await m.default({ module_or_path: wasm });
    if (!this.code) {
      fetch(new URL(`./${name}.js`, site))
        .then((r) => r.ok ? r.text() : null)
        .then((code) => {
          if (FILES[this.draws] !== name) return;
          this.code = code;
          if (code && this.replaced) this.post({ type: "kept", wasm, code, draws: this.draws });
        })
        .catch(() => {});
    }
    return m;
  }

  // Fetches the fallback fonts for the scripts `text` has that none fetched has, and gives them to Ruin.
  fallBackFor(text) {
    for (const { url, script } of FALLBACKS) {
      if (this.fallbacksAsked.has(url) || !script.test(text)) continue;
      this.fallbacksAsked.add(url);
      fetch(new URL(url, site))
        .then((r) => r.ok ? r.arrayBuffer() : Promise.reject(new Error(r.status + " " + r.statusText)))
        .then((buffer) => {
          const font = new Uint8Array(buffer);
          this.fallbacks.push(font);
          this.ruin?.add_fallback_font(font);
        })
        .catch((e) => console.warn("Ruin couldn't fetch", url, e));
    }
  }

  // Fetches the files the page newly names. It's drawn without them meanwhile.
  fetchFiles() {
    for (const src of this.ruin.files_to_fetch()) {
      if (this.fetching.has(src)) continue;
      this.fetching.add(src);
      fetchFile(src).then((bytes) => ({ src, bytes }), (e) => ({ src, why: String((e && e.message) || e) }))
        .then((file) => this.arrived.push(file));
    }
  }

  // Hands Ruin the files that arrived, as many as a frame has time for.
  takeFiles() {
    const until = performance.now() + TAKE_MS;
    while (this.arrived.length && performance.now() < until) {
      const { src, bytes, why } = this.arrived.shift();
      this.fetching.delete(src);
      if (bytes) this.ruin.file_fetched(src, bytes);
      else this.ruin.file_failed(src, why);
    }
  }

  // Takes a message for Ruin, and gives back what it answered (JSON), or "" when it says nothing.
  receive(message) {
    // The page put away and shown again, or (to try what the page does then) `ruin.send({ type: "lose-gpu" })`.
    if (message?.type === "hidden") {
      this.hidden = true;
      return "";
    }
    if (message?.type === "shown") {
      this.comeBack();
      return "";
    }
    // The frame drawn again though nothing changed, as a script that reads the GPU's own needs (web-draws.mjs).
    if (message?.type === "redraw") {
      this.reshow();
      return "";
    }
    if (message?.type === "tick") {
      if (this.ruin && !this.stopped) this.frame();
      this.post({ type: "ticked" });
      return "";
    }
    if (message?.type === "lose-gpu") {
      // On the CPU there's none to lose: Ruin starts afresh the same way.
      if (this.onGpu()) this.ruin.lose_gpu();
      else if (this.ruin) this.lost();
      return "";
    }
    this.fallBackFor(message);
    const tag = message.slice(0, message.indexOf("\u001f") >>> 0);
    const setting = tag === "size" || tag === "osk" || tag === "density" || tag === "scroll" || tag === "access" || tag === "prefers";
    if (!this.ruin) {
      // A start tells Ruin the settings and the page first: what was meant for the page before is moot.
      if (setting) {
        this.settings.set(tag, message);
      } else if (tag === "load") {
        this.page = message;
        this.queue = [];
        this.wake();
      } else {
        this.queue.push(message);
      }
      return "";
    }
    if (tag === "load") {
      // A new page may do better than one that panicked.
      if (message !== this.page) this.restarted = -Infinity;
      this.page = message;
      this.clockStart = performance.now();
      this.frames = [];
      this.lastFrame = 0;
      this.shown = "";
      this.stopped = false;
    } else if (setting) {
      this.settings.set(tag, message);
    }
    try {
      const reply = this.ruin.message(message, this.clock());
      if (tag === "load") {
        this.fetchFiles();
        this.run();
        this.askGpu(Infinity);
      }
      return reply;
    } catch (e) {
      this.failed(e, false);
      return "";
    }
  }

  // Brings the page up to date every display frame, as a game's or an app's UI does: one that changes nothing is an
  // update with nothing to do, and nothing is drawn. A worker has its own requestAnimationFrame in browsers that let it draw on a canvas; a
  // timer stands in where it hasn't, or where the browser stopped calling it back.
  run() {
    if (this.running || this.handOver || !this.ruin) return;
    this.running = true;
    const next = globalThis.requestAnimationFrame && !this.timed
      ? (f) => globalThis.requestAnimationFrame(f)
      : (f) => setTimeout(f, 1000 / 60);
    const loop = ++this.loop;
    this.quiet = 0;
    this.answered = null;
    const tick = () => {
      // Another loop draws now.
      if (loop !== this.loop) return;
      this.quiet = 0;
      this.idle = false;
      this.answered = null;
      if (this.stopped || !this.ruin) {
        this.running = false;
        return;
      }
      // The browser waits for the GPU between its frames. The timer waits for its answer after each, or frames would
      // queue up faster than they're drawn. An answer that the GPU is gone is left for the check above.
      const paced = this.timed && this.onGpu();
      if (!paced || this.silent === null || this.ruin.gpu_answer()) {
        this.frame();
        if (paced && this.ruin) this.askGpu(Infinity);
      }
      next(tick);
    };
    next(tick);
    if (!this.timed) return;
    // Once the browser asks for a frame after all, it does again.
    globalThis.requestAnimationFrame(() => {
      if (loop !== this.loop) return;
      this.timed = false;
      this.runAfresh();
    });
  }

  // Draws in a new loop: the one before may never be called back.
  runAfresh() {
    this.running = false;
    this.run();
  }

  frame() {
    if (!this.page) return;
    const ruin = this.ruin;
    if (ruin.gpu_lost()) {
      this.lost();
      return;
    }
    const started = performance.now();
    let r;
    try {
      if (this.repaint) ruin.redraw();
      this.takeFiles();
      r = JSON.parse(ruin.draw(this.clock()));
      this.fetchFiles();
      const access = ruin.access_changes();
      if (access) this.post({ type: "access", update: access });
    } catch (e) {
      this.failed(e, true);
      return;
    }
    if (this.handOver) this.handPicture(r);
    else if (r.renderer === "wasm") {
      // One canvas, drawn over each time; resized only when the drawing's size changes, as resizing clears it. A
      // frame that changed nothing leaves it as it is.
      const canvas = this.canvases[1];
      const resized = canvas.width !== r.width || canvas.height !== r.height;
      if (canvas.width !== r.width) canvas.width = r.width;
      if (canvas.height !== r.height) canvas.height = r.height;
      const px = (r.changed || resized || this.repaint) && ruin.pixels();
      if (px && r.width && r.height) {
        const image = new ImageData(new Uint8ClampedArray(px.buffer, px.byteOffset, px.length), r.width, r.height);
        canvas.getContext("2d").putImageData(image, 0, 0);
      }
    }
    // The inspector, see-through around its panel, into its own canvas: only WebGPU draws into two.
    if (!this.handOver && r.renderer !== "webgpu" && r.inspector) {
      const i = r.inspector, overlay = this.canvases[3];
      const resized = overlay.width !== i.width || overlay.height !== i.height;
      if (overlay.width !== i.width) overlay.width = i.width;
      if (overlay.height !== i.height) overlay.height = i.height;
      const px = (i.changed || resized || this.repaint) && ruin.overlay_pixels();
      if (px && i.width && i.height) {
        const image = new ImageData(new Uint8ClampedArray(px.buffer, px.byteOffset, px.length), i.width, i.height);
        overlay.getContext("2d").putImageData(image, 0, 0);
      }
    }
    this.repaint = false;
    // How long the frame took here, and since the last: how often frames are presented.
    const now = performance.now();
    this.frames.push({ r, took: now - started, interval: this.lastFrame ? now - this.lastFrame : 0 });
    this.lastFrame = now;
    // Until the GPU has finished its first frame there's nothing in its canvas, so the page still shows the CPU's.
    const compiling = ruin.compiling(), gpu = ruin.gpu_shows();
    // At once when the page has to act on the frame: its size or renderer changed, it scrolled past the page,
    // or it has new diagnostics or notes. Else a few times a second.
    const i = r.inspector;
    const shown = `${r.renderer} ${compiling} ${gpu} ${r.width}x${r.height}@${r.scale} of ${r.page_height} ${r.notes.join("\n")} files ${this.fetching.size} ` +
      (i ? `inspector ${i.width}x${i.height} ${i.error}` : "");
    const acts = shown !== this.shown || r.unscrolled[0] || r.unscrolled[1] || r.shift || r.diagnostics !== null || i?.opened;
    if (acts || now - this.lastPost >= STATUS_MS) {
      this.shown = shown;
      this.lastPost = now;
      this.post({ type: "frames", frames: this.frames, files: this.fetching.size, compiling, gpu, cpuReason: ruin.cpu_reason() ?? null });
      this.frames = [];
    }
  }

  // Hands over the frame drawn, `r`, if it differs from the last.
  handPicture(r) {
    const { width, height, scale } = r;
    if (r.renderer !== "wasm") {
      // Its first frame waits for shaders: the CPU's last picture stays till then.
      if (!r.changed) return;
      const bitmap = this.canvases[0].transferToImageBitmap();
      this.post({ type: "picture", width, height, scale, renderer: r.renderer, bitmap }, [bitmap]);
    } else {
      if (!r.changed && this.handed) return;
      const pixels = this.ruin.pixels();
      this.post({ type: "picture", width, height, scale, renderer: r.renderer, pixels }, [pixels.buffer]);
    }
    this.handed = true;
  }

  // After a call into Ruin failed: if it panicked, says what panicked, where, and loads Ruin afresh, unless it
  // did that only a moment ago (a page that panics every frame stops instead). A drawing that fails on the GPU is
  // taken as the GPU gone: a phone's browser may give a canvas nothing to draw into after the tab was put away. One
  // that fails on the CPU stops the frames until the next page; a message that doesn't read is only reported.
  failed(e, drawing) {
    let panic = null;
    try {
      panic = this.module?.last_panic?.();
    } catch {}
    const message = String((e && e.message) || e);
    let lost = false, gpu = false;
    try {
      lost = !panic && this.ruin?.gpu_lost();
      gpu = !panic && drawing && this.onGpu();
    } catch {}
    if (gpu && !lost) this.post({ type: "error", message, fatal: false });
    if (lost || gpu) {
      this.lost();
      return;
    }
    if (!panic) {
      if (drawing) this.stopped = true;
      this.post({ type: "error", message, fatal: drawing });
      return;
    }
    this.post({ type: "panic", message: panic });
    if (performance.now() - this.restarted < RESTART_MS) {
      this.stopped = true;
      this.post({ type: "error", message: panic, fatal: true });
      return;
    }
    this.restarted = performance.now();
    this.restart();
  }

  // The browser took the GPU device away: a phone's does when a tab is put away a while, a desktop's when its GPU
  // process restarts, and nothing drawn on it shows after. A worker is replaced with a new one, handed new canvases:
  // - A canvas handed to a worker shows what's drawn through a connection to the GPU process, which the browser makes
  //   once: Chrome makes another only for WebGL. After that process ended, WebGPU's frames are drawn and never shown.
  // - Safari, before a fix of November 2026, gives a worker or a page whose GPU process ended no WebGPU again
  //   (https://bugs.webkit.org/show_bug.cgi?id=331190).
  // In the page, or handing its drawing over, Ruin loads afresh, on a new device or on the CPU, with the page it had:
  // at once, or after a wait when the last start was only a moment ago.
  lost() {
    // Nothing is drawn meanwhile, and what comes is kept for the new Ruin.
    this.unload();
    this.over = this.replaced;
    this.post({ type: "lost" });
    if (this.replaced) return;
    this.tries = performance.now() - this.startedAt < LASTED_MS ? this.tries + 1 : 0;
    if (!this.tries) {
      this.restart();
      return;
    }
    if (this.tries > 1) this.post({ type: "error", message: "the browser keeps taking the GPU device away", fatal: true });
    this.later(() => this.restart(), this.wait());
  }

  onGpu() {
    return !!this.ruin && !this.ruin.compiling() && this.ruin.cpu_reason() === undefined;
  }

  // How long the next start waits.
  wait() {
    return AGAIN_MS[Math.min(this.tries, AGAIN_MS.length) - 1];
  }

  unload() {
    this.generation++;
    this.loop++;
    this.ruin = null;
    this.module = null;
    this.running = false;
    this.silent = null;
  }

  // Loads Ruin afresh into the canvases it had (or new ones of its own), and tells it the page and the settings it had.
  // A start that fails is tried again, for as long as it takes.
  restart() {
    this.unload();
    clearTimeout(this.timer);
    this.next = null;
    const generation = this.generation;
    this.start(...(this.handOver ? this.ownCanvases() : this.canvases)).catch((err) => {
      // Started again meanwhile.
      if (generation !== this.generation) return;
      this.post({ type: "error", message: String((err && err.message) || err), fatal: true });
      this.tries++;
      this.later(() => this.restart(), this.wait());
    });
  }
}

// The file a page calls `src`, from the playground's own files beside this script (`ruin playground --export` writes them
// there): its bytes, or an error that says why not. The browser's cache keeps it for the next page that names it.
//
// This is the one place that decides what's fetched for an address. Ruin tells an image by its bytes, not its name, so a
// site that also has its images in a GPU's own format could fetch the copy that suits this GPU here.
async function fetchFile(src) {
  const files = new URL("./", site);
  const url = new URL(src, files);
  if (!url.href.startsWith(files.href)) throw new Error("the playground loads only its own files");
  for (let tries = 0; ; tries++) {
    let response = null;
    try {
      response = await fetch(url);
      if (response.ok) return new Uint8Array(await response.arrayBuffer());
    } catch {
      // Offline, or the connection dropped.
      response = null;
    }
    if (response && response.status < 500) {
      throw new Error(response.status === 404 ? "the playground has no such file" : `the server answered ${response.status}`);
    }
    if (tries >= RETRY_MS.length) {
      throw new Error(response ? `the server answered ${response.status}` : "the download failed");
    }
    await new Promise((r) => setTimeout(r, RETRY_MS[tries]));
  }
}

// What unpacks a stream packed as `format` ("brotli" or "gzip"), or null in a browser that can't.
function unpacker(format) {
  try {
    return new DecompressionStream(format);
  } catch {
    return null;
  }
}

// Fetches Ruin's WebAssembly for wasm-bindgen to compile as it streams in, telling `progress(loaded, total)` the bytes that
// came so far, a few times a second. Where the site has it `packed`, it comes the smallest way this browser can unpack.
async function fetchWasm(name, packed, progress, signal) {
  const streams = typeof TransformStream !== "undefined";
  const [end, unpack] = !packed || !streams ? ["", null]
    : [[".br", unpacker("brotli")], [".gz", unpacker("gzip")]].find(([, by]) => by) ?? ["", null];
  const response = await fetch(new URL(name + end, site), { signal });
  if (!response.ok || !response.body || !streams) return response;
  let body = counted(response, progress, packed?.[name.slice(2) + end]);
  if (unpack) body = body.pipeThrough(unpack);
  return new Response(body, { headers: { "Content-Type": "application/wasm" } });
}

// A response's body, telling `progress` as `fetchWasm` does. `total` is its `size` where that's known, or what the server
// says, or 0: the length of a download that the server packed counts the bytes sent, not the ones read.
function counted(response, progress, size) {
  const said = response.headers.get("content-encoding") ? 0 : Number(response.headers.get("content-length")) || 0;
  const total = size ?? said;
  let loaded = 0, told = 0;
  return response.body.pipeThrough(new TransformStream({
    transform(chunk, controller) {
      loaded += chunk.byteLength;
      const now = performance.now();
      if (now - told > 50) {
        told = now;
        progress(loaded, total);
      }
      controller.enqueue(chunk);
    },
    flush() {
      progress(loaded, total);
    },
  }));
}

// Ruin's WebAssembly, compiled as it streams in, or once it's there where a server doesn't say what it is.
async function compile(response) {
  if (!response.ok) throw new Error(`the server answered ${response.status} for Ruin's WebAssembly`);
  if (WebAssembly.compileStreaming && response.headers.get("content-type") === "application/wasm") {
    return WebAssembly.compileStreaming(response);
  }
  return WebAssembly.compile(await response.arrayBuffer());
}

// In a worker: the first message brings the canvases and what a worker before downloaded, the rest are Ruin's messages.
// Answers to pointer moves, the wheel and sticks that say what the last one said are left out: they come many a frame.
if (typeof WorkerGlobalScope !== "undefined" && globalThis instanceof WorkerGlobalScope) {
  const QUIET = new Set(["pointer", "wheel", "axis"]);
  let host = null, last = "";
  addEventListener("message", (e) => {
    const message = e.data;
    // Whether the worker still answers: see `startWorker` in the page.
    if (message?.type === "ping") {
      postMessage({ type: "pong" });
      return;
    }
    if (message?.type) {
      host?.receive(message);
      return;
    }
    if (typeof message !== "string") {
      site = message.site ?? site;
      const { wasm, code, handOver, hdr } = message;
      // Asked to draw on the CPU, or with one of the others.
      const draws = message.noGpu ? "cpu" : message.draws;
      host = new Host((m, transfer = []) => postMessage(m, transfer), { wasm, code, draws, hdr, replaced: !handOver });
      const canvases = handOver ? host.ownCanvases()
        : [message.gpu, message.cpu, message.overlay, message.overlayPixels];
      host.start(...canvases).catch((err) => postMessage({ type: "failed", message: String((err && err.message) || err) }));
      return;
    }
    const json = host.receive(message);
    if (!json) return;
    const tag = message.slice(0, message.indexOf("\u001f") >>> 0);
    if (QUIET.has(tag) && json === last) return;
    last = json;
    postMessage({ type: "reply", json });
  });
}
