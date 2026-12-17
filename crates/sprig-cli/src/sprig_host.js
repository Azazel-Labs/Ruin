// Runs Sprig for the playground: one Playground (sprig-web, built with wasm-bindgen) on a canvas, handed the page's
// messages (Sprig's protocol, one string each: see sprig-web's protocol module) and drawing a frame every display
// frame. The playground runs it in a dedicated worker it hands its canvases to, so style, layout, paint and the
// GPU's submissions all happen off the page's thread; where a browser can't do that, or with ?main-thread, it runs
// in the page itself. Either way it says the same things back: `loading` (how its start is getting on), `ready`,
// `frames` (what was drawn, for the status line), `reply` (what an input or an edit did), `panic` and `error`.

// How often the page hears about frames that change nothing it acts on: as often as its status line changes.
const STATUS_MS = 250;
// A panic stops the module for good: it's loaded afresh, unless it panicked this recently before.
const RESTART_MS = 5000;
// Fonts for the scripts the built-in Inter lacks, as `sprig render` and `sprig view` have them: fetched the first
// time a page has text in one, since a page in the browser can't read the fonts installed here.
const FALLBACKS = [
  { url: "fonts/NotoSansArabic.ttf", script: /[\u0600-\u06ff\u0750-\u077f\u08a0-\u08ff\ufb50-\ufdff\ufe70-\ufeff]/ },
  { url: "fonts/NotoSansHebrew.ttf", script: /[\u0590-\u05ff\ufb1d-\ufb4f]/ },
];

export class Host {
  // `post(message)` is where what Sprig says goes: the page's handler, or the worker's `postMessage`.
  constructor(post) {
    this.post = post;
    this.sprig = null;
    this.module = null;
    this.canvases = null;
    this.generation = 0;
    this.restarted = -Infinity;
    // Messages that came while Sprig loaded, taken once it has.
    this.queue = [];
    // What a Sprig loaded afresh after a panic is told again: the page, and the last of each setting.
    this.page = null;
    this.settings = new Map();
    // The fallback fonts asked for (by URL) and those fetched, in the order they came, to give a Sprig loaded
    // afresh too.
    this.fallbacksAsked = new Set();
    this.fallbacks = [];
    this.clockStart = performance.now();
    this.running = false;
    this.stopped = false;
    this.frames = [];
    this.lastPost = 0;
    this.lastFrame = 0;
    this.shown = "";
  }

  // Seconds since the page was loaded: its animations start as it's shown.
  clock() {
    return (performance.now() - this.clockStart) / 1000;
  }

  // Loads Sprig to draw into `gpu`, with WebGPU, or `cpu` on the CPU where there's no WebGPU, and its inspector
  // into `overlay` or `overlayCpu` the same way. All are canvases in the page or offscreen canvases handed to the
  // worker.
  async start(gpu, cpu, overlay, overlayCpu) {
    this.canvases = [gpu, cpu, overlay, overlayCpu];
    // The first start says how it's getting on, for the page to show until the first frame: the download, then
    // the renderer's start, which on WebGPU is mostly compiling Sprig's shaders. A start after a panic is quiet:
    // the last frame is still up.
    const first = !this.generation;
    const loading = (message) => { if (first) this.post({ type: "loading", ...message }); };
    loading({ step: "download", loaded: 0, total: 0 });
    const m = await import("./sprig_web.js" + (this.generation ? "?restart=" + this.generation : ""));
    const wasm = new URL("./sprig_web_bg.wasm", import.meta.url);
    await m.default({ module_or_path: first ? fetchCounted(wasm, (loaded, total) => loading({ step: "download", loaded, total })) : undefined });
    // WebGPU where the browser has an adapter for it, so the page doesn't say shaders compile for the CPU.
    if (first) loading({ step: "renderer", gpu: !!(navigator.gpu && (await navigator.gpu.requestAdapter().catch(() => null))) });
    const offscreen = typeof OffscreenCanvas !== "undefined" && gpu instanceof OffscreenCanvas;
    const sprig = await (offscreen ? m.playground_offscreen(gpu, overlay) : m.playground(gpu, overlay));
    this.module = m;
    this.sprig = sprig;
    for (const font of this.fallbacks) sprig.add_fallback_font(font);
    this.post({ type: "ready", renderer: sprig.renderer(), cpuReason: sprig.cpu_reason() ?? null });
    for (const message of this.settings.values()) this.receive(message);
    if (this.page) this.receive(this.page);
    // What came while it loaded is answered now, as a message, since whoever sent it has moved on: an edit's
    // sender still waits on its answer.
    const queued = this.queue;
    this.queue = [];
    for (const message of queued) {
      const json = this.receive(message);
      if (json) this.post({ type: "reply", json });
    }
    this.run();
  }

  // Fetches the fallback fonts for the scripts `text` has that none fetched has, and gives them to Sprig.
  fallBackFor(text) {
    for (const { url, script } of FALLBACKS) {
      if (this.fallbacksAsked.has(url) || !script.test(text)) continue;
      this.fallbacksAsked.add(url);
      fetch(new URL(url, import.meta.url))
        .then((r) => r.ok ? r.arrayBuffer() : Promise.reject(new Error(r.status + " " + r.statusText)))
        .then((buffer) => {
          const font = new Uint8Array(buffer);
          this.fallbacks.push(font);
          this.sprig?.add_fallback_font(font);
        })
        .catch((e) => console.warn("Sprig couldn't fetch", url, e));
    }
  }

  // Takes a message for Sprig, and gives back what it answered (JSON), or "" when it says nothing.
  receive(message) {
    this.fallBackFor(message);
    if (!this.sprig) {
      this.queue.push(message);
      return "";
    }
    const tag = message.slice(0, message.indexOf("\u001f") >>> 0);
    if (tag === "load") {
      this.page = message;
      this.clockStart = performance.now();
      this.frames = [];
      this.lastFrame = 0;
      this.shown = "";
      this.stopped = false;
    } else if (tag === "size" || tag === "osk" || tag === "density" || tag === "scroll") {
      this.settings.set(tag, message);
    }
    try {
      const reply = this.sprig.message(message, this.clock());
      if (tag === "load") this.run();
      return reply;
    } catch (e) {
      this.failed(e, false);
      return "";
    }
  }

  // Draws a frame every display frame, as a game's or an app's UI does: one that changes nothing is an update
  // with nothing to do. A worker has its own requestAnimationFrame in browsers that let it draw on a canvas; a
  // timer stands in where it hasn't.
  run() {
    if (this.running || !this.sprig) return;
    this.running = true;
    const next = globalThis.requestAnimationFrame
      ? (f) => globalThis.requestAnimationFrame(f)
      : (f) => setTimeout(f, 1000 / 60);
    const tick = () => {
      if (this.stopped || !this.sprig) {
        this.running = false;
        return;
      }
      this.frame();
      next(tick);
    };
    next(tick);
  }

  frame() {
    if (!this.page) return;
    const sprig = this.sprig;
    const started = performance.now();
    let r;
    try {
      r = JSON.parse(sprig.draw(this.clock()));
    } catch (e) {
      this.failed(e, true);
      return;
    }
    if (r.renderer !== "webgpu") {
      // One canvas, drawn over each time; resized only when the drawing's size changes, as resizing clears it. A
      // frame that changed nothing leaves it as it is.
      const canvas = this.canvases[1];
      const resized = canvas.width !== r.width || canvas.height !== r.height;
      if (canvas.width !== r.width) canvas.width = r.width;
      if (canvas.height !== r.height) canvas.height = r.height;
      const px = (r.changed || resized) && sprig.pixels();
      if (px && r.width && r.height) {
        const image = new ImageData(new Uint8ClampedArray(px.buffer, px.byteOffset, px.length), r.width, r.height);
        canvas.getContext("2d").putImageData(image, 0, 0);
      }
      // The inspector, see-through around its panel, into its own canvas.
      const i = r.inspector;
      if (i) {
        const overlay = this.canvases[3];
        const resized = overlay.width !== i.width || overlay.height !== i.height;
        if (overlay.width !== i.width) overlay.width = i.width;
        if (overlay.height !== i.height) overlay.height = i.height;
        const px = (i.changed || resized) && sprig.overlay_pixels();
        if (px && i.width && i.height) {
          const image = new ImageData(new Uint8ClampedArray(px.buffer, px.byteOffset, px.length), i.width, i.height);
          overlay.getContext("2d").putImageData(image, 0, 0);
        }
      }
    }
    // How long the frame took here, and since the last: how often frames are presented.
    const now = performance.now();
    this.frames.push({ r, took: now - started, interval: this.lastFrame ? now - this.lastFrame : 0 });
    this.lastFrame = now;
    // At once when the page has to act on the frame: its size or renderer changed, it scrolled past the page,
    // or it has new diagnostics or notes. Else a few times a second.
    const i = r.inspector;
    const shown = `${r.renderer} ${r.width}x${r.height}@${r.scale} ${r.notes.join("\n")} ` +
      (i ? `inspector ${i.width}x${i.height} ${i.error}` : "");
    const acts = shown !== this.shown || r.unscrolled[0] || r.unscrolled[1] || r.diagnostics !== null || i?.opened;
    if (acts || now - this.lastPost >= STATUS_MS) {
      this.shown = shown;
      this.lastPost = now;
      this.post({ type: "frames", frames: this.frames, cpuReason: sprig.cpu_reason() ?? null });
      this.frames = [];
    }
  }

  // After a call into Sprig failed: if it panicked, says what panicked, where, and loads Sprig afresh, unless it
  // did that only a moment ago (a page that panics every frame stops instead). A drawing that fails stops the
  // frames until the next page; a message that doesn't read is only reported.
  failed(e, drawing) {
    let panic = null;
    try {
      panic = this.module?.last_panic?.();
    } catch {}
    const message = String((e && e.message) || e);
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
    this.generation++;
    this.sprig = null;
    this.module = null;
    this.running = false;
    this.start(...this.canvases).catch((err) => this.post({ type: "error", message: String(err), fatal: true }));
  }
}

// Fetches Sprig's WebAssembly for wasm-bindgen to compile as it streams in, telling `progress(loaded, total)` the
// bytes read so far, a few times a second. `total` is 0 where the size isn't known: a compressed download's length
// counts the bytes sent, not the ones read.
async function fetchCounted(url, progress) {
  const response = await fetch(url);
  if (!response.ok || !response.body || typeof TransformStream === "undefined") return response;
  const total = response.headers.get("content-encoding") ? 0 : Number(response.headers.get("content-length")) || 0;
  let loaded = 0, told = 0;
  const counted = response.body.pipeThrough(new TransformStream({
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
  return new Response(counted, { headers: { "Content-Type": "application/wasm" } });
}

// In a worker: the first message brings the canvases, the rest are Sprig's messages. Answers to pointer moves, the
// wheel and sticks that say what the last one said are left out: they come many a frame.
if (typeof WorkerGlobalScope !== "undefined" && globalThis instanceof WorkerGlobalScope) {
  const QUIET = new Set(["pointer", "wheel", "axis"]);
  let host = null, last = "";
  addEventListener("message", (e) => {
    const message = e.data;
    if (typeof message !== "string") {
      host = new Host((m) => postMessage(m));
      host.start(message.gpu, message.cpu, message.overlay, message.overlayPixels).catch((err) => postMessage({ type: "failed", message: String((err && err.message) || err) }));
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
