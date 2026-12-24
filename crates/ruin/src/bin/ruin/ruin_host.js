// Runs Ruin for the playground: one Playground (ruin-web, built with wasm-bindgen) on a canvas, handed the page's
// messages (Ruin's protocol, one string each: see ruin-web's protocol module) and drawing a frame every display
// frame. The playground runs it in a dedicated worker it hands its canvases to, so style, layout, paint and the
// GPU's submissions all happen off the page's thread; where a browser can't do that, or with ?main-thread, it runs
// in the page itself. Either way it says the same things back: `loading` (how its start is getting on), `ready`,
// `frames` (what was drawn, and how many files the page still waits for, for the status line), `reply` (what an
// input or an edit did), `lost` (the browser took the GPU device away, and Ruin loads afresh on a new one, once
// it's handed new canvases if `canvases` says so), `panic` and `error`.
//
// A page that shows Ruin's drawing somewhere of its own (on a panel in a headset: vr.js) starts the worker with
// `{ handOver: true }` instead of canvases (and `noGpu: true` to draw on the CPU). Ruin then draws a frame for each
// `{ type: "tick" }`, not each display frame, as a browser stops those while a headset shows a page. Each is answered by
// `ticked`, after a `picture` when the page changed: an ImageBitmap (`bitmap`) of the GPU's drawing, or the CPU's pixels
// (`pixels`, RGBA).

// How often it's checked that the browser hasn't taken the GPU device away.
const LOST_MS = 500;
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

export class Host {
  // `post(message)` is where what Ruin says goes: the page's handler, or the worker's `postMessage`.
  constructor(post) {
    this.post = post;
    this.ruin = null;
    this.module = null;
    this.canvases = null;
    this.generation = 0;
    this.restarted = -Infinity;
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
    this.frames = [];
    this.lastPost = 0;
    this.lastFrame = 0;
    this.shown = "";
    // The CPU's drawing is copied into its canvas again, changed or not: the browser cleared the canvas.
    this.repaint = false;
    this.lostAt = -Infinity;
    // Frames are drawn when they're asked for, and handed over (see above), once one was.
    this.handOver = false;
    this.handed = false;
    // Not each frame: a worker's requestAnimationFrame may stop for good when the browser's GPU process ends.
    setInterval(() => {
      if (!this.stopped && this.ruin?.gpu_lost()) this.lost();
    }, LOST_MS);
  }

  // The page is shown again after it was put away, when a browser may have cleared its canvases.
  reshow() {
    this.repaint = true;
  }

  // Canvases nobody sees, to draw in and hand over from.
  ownCanvases() {
    this.handOver = true;
    this.handed = false;
    return Array.from({ length: 4 }, () => new OffscreenCanvas(1, 1));
  }

  // Seconds since the page was loaded: its animations start as it's shown.
  clock() {
    return (performance.now() - this.clockStart) / 1000;
  }

  // Loads Ruin to draw into `gpu`, with WebGPU, or `cpu` on the CPU where there's no WebGPU, and its inspector
  // into `overlay` or `overlayCpu` the same way. All are canvases in the page or offscreen canvases handed to the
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
    const first = !this.generation;
    const loading = (message) => { if (first) this.post({ type: "loading", ...message }); };
    loading({ step: "download", loaded: 0, total: 0 });
    const m = await import("./ruin_web.js" + (this.generation ? "?restart=" + this.generation : ""));
    const wasm = new URL("./ruin_web_bg.wasm", import.meta.url);
    await m.default({ module_or_path: first ? fetchCounted(wasm, (loaded, total) => loading({ step: "download", loaded, total })) : undefined });
    loading({ step: "start" });
    const offscreen = typeof OffscreenCanvas !== "undefined" && gpu instanceof OffscreenCanvas;
    const ruin = offscreen ? m.playground_offscreen(gpu, overlay) : m.playground(gpu, overlay);
    this.module = m;
    this.ruin = ruin;
    if (this.handOver) ruin.draw_changes_only();
    for (const font of this.fallbacks) ruin.add_fallback_font(font);
    this.post({ type: "ready" });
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

  // Fetches the fallback fonts for the scripts `text` has that none fetched has, and gives them to Ruin.
  fallBackFor(text) {
    for (const { url, script } of FALLBACKS) {
      if (this.fallbacksAsked.has(url) || !script.test(text)) continue;
      this.fallbacksAsked.add(url);
      fetch(new URL(url, import.meta.url))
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
    // The page shown again, or (to try what the page does then) `ruin.send({ type: "lose-gpu" })`.
    if (message?.type === "shown") {
      this.reshow();
      return "";
    }
    if (message?.type === "tick") {
      if (this.ruin && !this.stopped) this.frame();
      this.post({ type: "ticked" });
      return "";
    }
    if (message?.type === "lose-gpu") {
      this.ruin?.lose_gpu();
      return "";
    }
    // The new canvases asked for when the GPU device was lost.
    if (message?.type === "canvases") {
      this.restart([message.gpu, message.cpu, message.overlay, message.overlayPixels]);
      return "";
    }
    this.fallBackFor(message);
    if (!this.ruin) {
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
      const reply = this.ruin.message(message, this.clock());
      if (tag === "load") {
        this.fetchFiles();
        this.run();
      }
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
    if (this.running || this.handOver || !this.ruin) return;
    this.running = true;
    const next = globalThis.requestAnimationFrame
      ? (f) => globalThis.requestAnimationFrame(f)
      : (f) => setTimeout(f, 1000 / 60);
    const generation = this.generation;
    const tick = () => {
      // Ruin loaded afresh meanwhile, and has a loop of its own.
      if (generation !== this.generation) return;
      if (this.stopped || !this.ruin) {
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
    const ruin = this.ruin;
    if (ruin.gpu_lost()) {
      this.lost();
      return;
    }
    const started = performance.now();
    let r;
    try {
      this.takeFiles();
      r = JSON.parse(ruin.draw(this.clock()));
      this.fetchFiles();
    } catch (e) {
      this.failed(e, true);
      return;
    }
    if (this.handOver) this.handPicture(r);
    else if (r.renderer !== "webgpu") {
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
      // The inspector, see-through around its panel, into its own canvas.
      const i = r.inspector;
      if (i) {
        const overlay = this.canvases[3];
        const resized = overlay.width !== i.width || overlay.height !== i.height;
        if (overlay.width !== i.width) overlay.width = i.width;
        if (overlay.height !== i.height) overlay.height = i.height;
        const px = (i.changed || resized || this.repaint) && ruin.overlay_pixels();
        if (px && i.width && i.height) {
          const image = new ImageData(new Uint8ClampedArray(px.buffer, px.byteOffset, px.length), i.width, i.height);
          overlay.getContext("2d").putImageData(image, 0, 0);
        }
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
    const shown = `${r.renderer} ${compiling} ${gpu} ${r.width}x${r.height}@${r.scale} ${r.notes.join("\n")} files ${this.fetching.size} ` +
      (i ? `inspector ${i.width}x${i.height} ${i.error}` : "");
    const acts = shown !== this.shown || r.unscrolled[0] || r.unscrolled[1] || r.diagnostics !== null || i?.opened;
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
    if (r.renderer === "webgpu") {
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
  // did that only a moment ago (a page that panics every frame stops instead). A drawing that fails stops the
  // frames until the next page; a message that doesn't read is only reported.
  failed(e, drawing) {
    let panic = null;
    try {
      panic = this.module?.last_panic?.();
    } catch {}
    const message = String((e && e.message) || e);
    let lost = false;
    try {
      lost = !panic && this.ruin?.gpu_lost();
    } catch {}
    if (lost) {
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
  // process restarts, and nothing drawn on it shows after. Ruin loads afresh, on a new device, with the page it
  // had; unless the last device went only a moment ago.
  //
  // A canvas handed to a worker shows what's drawn through a connection to the GPU process, which the browser makes
  // once: Chrome makes another only for WebGL. After that process ended, WebGPU's frames would be drawn and never
  // shown, so the page is asked for new canvases, and Ruin waits for them. A canvas in the page needs none.
  lost() {
    const again = performance.now() - this.lostAt < RESTART_MS;
    const canvases = !again && !this.handOver && typeof OffscreenCanvas !== "undefined" && this.canvases[0] instanceof OffscreenCanvas;
    this.post({ type: "lost", canvases });
    if (again) {
      this.stopped = true;
      this.post({ type: "error", message: "the browser keeps taking the GPU device away", fatal: true });
      return;
    }
    this.lostAt = performance.now();
    // Nothing is drawn meanwhile, and what comes is kept for the new Ruin.
    if (canvases) this.ruin = this.module = null;
    else this.restart(this.handOver ? this.ownCanvases() : undefined);
  }

  // Loads Ruin afresh into `canvases`, the ones it had if none are given, and tells it the page and the settings it
  // had.
  restart(canvases = this.canvases) {
    this.generation++;
    this.ruin = null;
    this.module = null;
    this.running = false;
    this.start(...canvases).catch((err) => this.post({ type: "error", message: String(err), fatal: true }));
  }
}

// The file a page calls `src`, from the playground's own files beside this script (`ruin playground --export` writes them
// there): its bytes, or an error that says why not. The browser's cache keeps it for the next page that names it.
//
// This is the one place that decides what's fetched for an address. Ruin tells an image by its bytes, not its name, so a
// site that also has its images in a GPU's own format could fetch the copy that suits this GPU here.
async function fetchFile(src) {
  const site = new URL("./", import.meta.url);
  const url = new URL(src, site);
  if (!url.href.startsWith(site.href)) throw new Error("the playground loads only its own files");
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

// Fetches Ruin's WebAssembly for wasm-bindgen to compile as it streams in, telling `progress(loaded, total)` the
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

// In a worker: the first message brings the canvases, the rest are Ruin's messages. Answers to pointer moves, the
// wheel and sticks that say what the last one said are left out: they come many a frame.
if (typeof WorkerGlobalScope !== "undefined" && globalThis instanceof WorkerGlobalScope) {
  const QUIET = new Set(["pointer", "wheel", "axis"]);
  let host = null, last = "";
  addEventListener("message", (e) => {
    const message = e.data;
    if (message?.type) {
      host?.receive(message);
      return;
    }
    if (typeof message !== "string") {
      host = new Host((m, transfer = []) => postMessage(m, transfer));
      // Asked to draw on the CPU: as in a browser with no WebGPU.
      if (message.noGpu) Object.defineProperty(navigator, "gpu", { value: undefined });
      const canvases = message.handOver ? host.ownCanvases()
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
