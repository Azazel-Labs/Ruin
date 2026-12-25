// A page drawn by Ruin on a panel in a headset, with WebXR. Ruin runs in a worker (ruin_host.js), which hands its
// drawings over; vr_scene.js draws them in the room; and this points at the panel and tells Ruin what that does.
//
// How it's pointed at follows the headsets' own guidelines:
// - A controller or a hand far from the panel points with a laser. One of the two points at a time: the last to press.
//   Hovering is a mouse to Ruin and pressing is a touch, so a drag scrolls a list and a tap beside a button takes it.
// - A fingertip, or a controller's tip, close to the panel touches it, both hands at once, and its laser goes.
// - Headsets that follow the eyes (Vision Pro) keep where they look to themselves, until a pinch: that arrives as a
//   press with no hover before it.
// - Quest 3 doesn't follow the eyes. Turning the head can point instead, for whom hands don't work well: looking at a
//   control a moment presses it.
// - Aiming shakes most as a finger presses, so a press goes where it was aimed just before, and moves only once it's
//   dragged.
//
// `?page=NAME` picks a sample, `?layers=0` has the room draw the panel (to compare how sharp text is), `?cpu` has Ruin draw
// on the CPU, and `?scale=N` sets the device pixels drawn per CSS pixel.
import { Scene, add, ballAt, cross, dot, length, mix, quaternion, scaled, stickAt, sub, unit } from "./vr_scene.js";

const options = new URLSearchParams(location.search);
const $ = (id) => document.getElementById(id);

// The panel, in CSS pixels, and how big one is: 0.868 mm for each meter the panel is away (Android XR's measure), which
// is an angle, so the page looks as big wherever it hangs. Closer than arm's length it stays as big as it is there.
const WIDTH = 1024, HEIGHT = 640;
const MM_PER_METER = 0.868e-3;
const ARM = 0.5;
// Where it hangs, in meters away and degrees below the eyes: far enough to point at, or close enough to touch.
const FAR = { away: 1.5, below: 5 }, CLOSE = { away: 0.45, below: 18 };
const NEAREST = 0.3, FARTHEST = 5;
// Twice as many pixels as the page's, which is more than a Quest 3's display has there.
const SCALE = Number(options.get("scale")) || 2;

// A finger is about to touch this close to the panel, and lets go this far off it after touching, in meters. Reaching
// farther than `THROUGH` behind it isn't touching any more.
const NEAR = 0.1, OFF = 0.008, THROUGH = 0.15;
// How far a press is dragged before it moves, in CSS pixels: about half a degree for a laser.
const DRAG = 10;
// How long ago a press was aimed, in milliseconds: a pinch moves the hand more than a trigger does.
const AIMED = { hand: 90, controller: 45 };
// How long a look takes to press, in milliseconds.
const LOOK = 900;
// The most a thumbstick scrolls, in CSS pixels a second.
const STICK = 1600;
// The bar under the panel it's moved by, in CSS pixels, and how much farther than it is it can be taken.
const BAR = { width: 220, height: 14, gap: 26, reach: 16 };

const SEP = "\u001f";
const text = (s) => String(s).replaceAll("\u001b", "\u001b0").replaceAll(SEP, "\u001b1");

// Ruin's keyboard with keys as big as a headset's fingers and lasers need. A page's own rules for it come after.
const KEYS = `<style>
  ruin-keyboard { gap: 8px; padding: 14px; border-radius: 20px; font-size: 22px }
  ruin-keyrow { gap: 8px }
  ruin-key { width: 62px; height: 54px; border-radius: 12px }
  ruin-key:is([data-key="shift"], [data-key="symbols"], [data-key="backspace"], [data-key="enter"], [data-key=".com"]) {
    width: auto; min-width: 62px; padding: 0 14px;
  }
  ruin-key[data-key="space"] { width: 330px }
  ruin-key:hover { background-color: #5b6270 }
  ruin-key:active { background-color: #2f6fdf }
</style>`;

// Ruin in its worker, with a page.
class Page {
  constructor() {
    this.picture = null;
    this.control = null;
    this.typing = null;
    this.waiting = false;
    this.renderer = "";
    // Why the CPU draws, if it does.
    this.cpuReason = null;
    this.drawn = 0;
    this.scroll = 0;
    this.high = HEIGHT;
    // Told what was clicked, by its selector.
    this.onactivated = () => {};
    this.worker = new Worker("ruin_host.js", { type: "module" });
    this.worker.onmessage = (e) => this.heard(e.data);
    this.worker.onerror = (e) => status(`Ruin couldn't start: ${e.message}`, true);
    this.worker.postMessage({ handOver: true, noGpu: options.has("cpu") });
    this.send("size", WIDTH, HEIGHT, SCALE);
    this.send("osk", 1);
  }

  send(...fields) {
    this.worker.postMessage(fields.join(SEP));
  }

  load(name, html) {
    this.scroll = 0;
    this.control = null;
    // A sample built from Rust has no markup.
    const head = html.indexOf("<style");
    const styled = !html ? "" : head < 0 ? KEYS + html : html.slice(0, head) + KEYS + html.slice(head);
    this.send("load", text(name), text(styled));
  }

  // Asks for a frame, unless the last one asked for is still being drawn.
  tick() {
    if (this.waiting) return;
    this.waiting = true;
    this.worker.postMessage({ type: "tick" });
  }

  // `x`, `y` are on the panel; a page taller than it is scrolled under it.
  pointer(phase, kind, id, x, y, size = 1) {
    this.send("pointer", 1, phase, kind, id, x.toFixed(2), (y + this.scroll).toFixed(2), 0, phase === "up" ? 0 : 0.5,
      0, 0, 0, size, size, performance.now() / 1000);
  }

  heard(m) {
    if (m.type === "picture") {
      this.picture?.bitmap?.close();
      this.picture = m;
      this.renderer = m.renderer;
      this.high = m.height / m.scale;
      this.drawn++;
    } else if (m.type === "ticked") {
      this.waiting = false;
    } else if (m.type === "frames") {
      for (const { r } of m.frames) {
        this.scrollBy(r.unscrolled);
        if (r.shift) this.shiftBy(r.shift, r.page_height);
      }
      this.cpuReason = m.cpuReason;
    } else if (m.type === "reply") {
      const r = JSON.parse(m.json);
      if (r.unscrolled) this.scrollBy(r.unscrolled);
      if (r.control !== undefined) this.control = r.control;
      if (r.typing !== undefined) this.typing = r.typing;
      if (r.outcome === "activated") this.onactivated(r.target ?? "");
    } else if (m.type === "ready") {
      status("");
    } else if (m.type === "loading") {
      status(m.step === "download" && m.loaded ? `Loading Ruin: ${(m.loaded / 1e6).toFixed(1)} MB` : "Starting Ruin");
    } else if (m.type === "error" || m.type === "failed" || m.type === "panic") {
      status(m.message, true);
    }
  }

  // What the page didn't scroll itself moves it under the panel.
  scrollBy([dx, dy]) {
    if (!dx && !dy) return;
    const to = Math.min(Math.max(this.scroll + dy, 0), Math.max(this.high - HEIGHT, 0));
    const left = this.scroll + dy - to;
    if (to !== this.scroll) {
      this.scroll = to;
      // Fixed boxes stay on the panel, and lists open in view there.
      this.send("scroll", 0, to, 0);
    }
    if (left || dx) this.send("stopped", dx, left);
  }

  // What's above the panel is another size than it was, and the page `high`: what's on the panel stays there.
  shiftBy(dy, high) {
    this.scroll = Math.min(Math.max(this.scroll + dy, 0), Math.max(high - HEIGHT, 0));
    this.send("scroll", 0, this.scroll, dy);
  }

  // The part of the picture that's on the panel, from 0 to 1.
  picked() {
    return [0, this.scroll / this.high, 1, Math.min(HEIGHT / this.high, 1)];
  }
}

// The page's rectangle in the room: its center, the way its right, its up and its front face, and `scale`, the meters a
// CSS pixel is.
class Panel {
  constructor() {
    this.width = WIDTH;
    this.height = HEIGHT;
    this.going = null;
    this.face([0, 1.5, -FAR.away], [0, 1.6, 0]);
  }

  // Puts it at `center`, upright and facing the eyes.
  face(center, eyes) {
    this.center = center;
    this.out = unit(sub(eyes, center));
    this.right = unit(cross([0, 1, 0], this.out));
    this.up = cross(this.out, this.right);
    this.scale = MM_PER_METER * Math.max(length(sub(eyes, center)), ARM);
  }

  // Where it hangs `away` meters along `ahead` from the eyes, `below` them.
  static spot(eyes, ahead, { away, below }) {
    const level = unit([ahead[0], 0, ahead[2]]);
    const angle = (below * Math.PI) / 180;
    return add(eyes, add(scaled(level, Math.cos(angle) * away), [0, -Math.sin(angle) * away, 0]));
  }

  // `point` on the panel in CSS pixels, and how far in front of it, in meters.
  local(point) {
    const d = sub(point, this.center);
    return {
      x: dot(d, this.right) / this.scale + WIDTH / 2,
      y: HEIGHT / 2 - dot(d, this.up) / this.scale,
      z: dot(d, this.out),
    };
  }

  // The point in the room at `x`, `y` on it, `z` meters in front.
  at(x, y, z = 0) {
    const across = scaled(this.right, (x - WIDTH / 2) * this.scale), up = scaled(this.up, (HEIGHT / 2 - y) * this.scale);
    return add(add(this.center, scaled(this.out, z)), add(across, up));
  }

  // Where a ray from the front meets its plane.
  cast({ from, toward }) {
    const facing = dot(toward, this.out);
    if (facing > -0.05) return null;
    const away = dot(sub(this.center, from), this.out) / facing;
    if (away <= 0) return null;
    const point = add(from, scaled(toward, away));
    return { ...this.local(point), point, away };
  }

  static holds(p, margin = 0) {
    return p.x >= -margin && p.x <= WIDTH + margin && p.y >= -margin && p.y <= HEIGHT + margin;
  }

  static onBar(p) {
    const y = p.y - HEIGHT - BAR.gap - BAR.height / 2;
    return Math.abs(p.x - WIDTH / 2) < BAR.width / 2 + BAR.reach && Math.abs(y) < BAR.height / 2 + BAR.reach;
  }
}

// Steadies a shaking direction or point: slow movement is smoothed a lot and quick movement hardly (the 1€ filter).
class Steady {
  constructor(slowest, quicken) {
    this.slowest = slowest;
    this.quicken = quicken;
    this.value = null;
    this.speed = 0;
  }

  take(value, dt) {
    if (!this.value || dt <= 0 || dt > 0.25) {
      this.speed = 0;
      return (this.value = value);
    }
    const share = (hz) => 1 - Math.exp(-2 * Math.PI * hz * dt);
    this.speed += (length(sub(value, this.value)) / dt - this.speed) * share(4);
    return (this.value = mix(this.value, value, share(this.slowest + this.quicken * this.speed)));
  }
}

let handCount = 0;

// One thing that points: a `controller`, a `hand`, the `head`, `eyes` that pinched, or the `mouse`.
class Hand {
  constructor(kind, source = null) {
    this.kind = kind;
    this.source = source;
    // Its touches are told from the others' by it.
    this.id = 10 + handCount++;
    this.toward = new Steady(kind === "hand" ? 1.2 : kind === "head" ? 0.9 : 5, 10);
    this.from = new Steady(kind === "hand" ? 2 : 8, 20);
    this.ray = null;
    this.hit = null;
    this.tip = null;
    this.tipOn = null;
    this.near = false;
    // How far in front of the panel its tip was.
    this.front = null;
    // The press it has down: where, whether it's by touch, and what it's dragged by.
    this.press = null;
    // The panel, held: how far away, and by what point of it.
    this.grab = null;
    this.trail = [];
    this.wants = [];
    this.looked = { control: null, since: 0, done: false };
  }

  aim(from, toward, dt) {
    this.ray = this.kind === "mouse" || this.kind === "eyes" ? { from, toward }
      : { from: this.from.take(from, dt), toward: unit(this.toward.take(toward, dt)) };
  }

  // Where it was aimed a moment ago, unless it was moving on purpose.
  aimed(now) {
    const { hit, trail } = this;
    const ago = now - (AIMED[this.kind] ?? 0);
    const then = trail.findLast((p) => p.t <= ago) ?? hit;
    return Math.hypot(then.x - hit.x, then.y - hit.y) < 40 ? then : hit;
  }

  // Ticks in the hand, where it can be felt.
  feel(strength, ms) {
    this.source?.gamepad?.hapticActuators?.[0]?.pulse?.(strength, ms)?.catch?.(() => {});
  }
}

// Short sounds, as hands feel nothing.
const sound = {
  context: null,
  start() {
    this.context ??= new AudioContext();
    this.context.resume();
  },
  play(from, to, loud, ms) {
    const c = this.context;
    if (!c) return;
    const wave = c.createOscillator(), gain = c.createGain(), end = c.currentTime + ms / 1000;
    wave.frequency.setValueAtTime(from, c.currentTime);
    wave.frequency.exponentialRampToValueAtTime(to, end);
    gain.gain.setValueAtTime(loud, c.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.0001, end);
    wave.connect(gain).connect(c.destination);
    wave.start();
    wave.stop(end);
  },
};

function status(message, failed = false) {
  $("status").textContent = message;
  $("status").classList.toggle("failed", failed);
}

const canvas = $("room");
const gl = canvas.getContext("webgl2", { antialias: true, alpha: true });
if (!gl) status("This browser has no WebGL 2", true);
const scene = new Scene(gl);
const page = new Page();
const panel = new Panel();

// What's pointing, by its input source (or "mouse", "head"), and which one hovers.
const hands = new Map();
let active = null;
let lastFrame = 0;
// The control last ticked for, and where Ruin was told the pointer hovers.
let felt = null;
let hovered = null;
// The eyes, and the way they face.
let eyes = [0, 1.6, 0], ahead = [0, 0, -1];

page.onactivated = (target) => {
  if (target.endsWith("#closer")) go(CLOSE);
  if (target.endsWith("#farther")) go(FAR);
};

// Moves the panel to hang at `spot`, in front of the eyes.
function go(spot) {
  panel.going = Panel.spot(eyes, sub(panel.center, eyes), spot);
}

function press(hand, x, y, touch) {
  // One laser presses at a time, and a second one takes over from it.
  if (!touch) {
    for (const other of hands.values()) if (other.press && !other.press.touch) release(other, true);
    active = hand;
  }
  hand.press = { x, y, touch, dragged: null, last: [x, y] };
  if (hand.kind !== "eyes") page.pointer("move", "mouse", 0, x, y);
  // It takes a control beside it, as far as a fingertip covers.
  page.pointer("down", "touch", hand.id, x, y, 28);
  hand.feel(0.5, 18);
  sound.play(620, 420, 0.06, 45);
}

function drag(hand, x, y) {
  const p = hand.press;
  if (!p.dragged) {
    if (Math.hypot(x - p.x, y - p.y) < DRAG) return;
    // From here on it moves as the hand does, without the step it took to get going.
    p.dragged = [x - p.x, y - p.y];
  }
  const to = [x - p.dragged[0], y - p.dragged[1]];
  if (to[0] === p.last[0] && to[1] === p.last[1]) return;
  p.last = to;
  page.pointer("move", "touch", hand.id, ...to, 28);
}

function release(hand, cancelled = false) {
  if (!hand.press) return;
  page.pointer(cancelled ? "cancel" : "up", "touch", hand.id, ...hand.press.last, 28);
  hand.press = null;
  hand.trail = [];
}

function take(hand) {
  hand.grab = { away: hand.hit.away, off: [hand.hit.x, hand.hit.y] };
  panel.going = null;
  active = hand;
  hand.feel(0.4, 15);
}

// Whether a laser is on the panel, or on the bar it's moved by.
const onPanel = (hand) => !!hand?.hit && (Panel.holds(hand.hit) || Panel.onBar(hand.hit));

// Does what each hand does to the panel in a frame `dt` seconds after the last.
function interact(now, dt) {
  for (const hand of hands.values()) {
    hand.hit = hand.ray && !hand.press?.touch ? panel.cast(hand.ray) : null;
    touch(hand);
    if (hand.near) hand.hit = null;
  }
  // The laser that hovers: the one that pressed last, unless only another is on the panel.
  const pointing = [...hands.values()].filter((h) => h.kind !== "eyes");
  if (!pointing.includes(active)) active = null;
  if (!onPanel(active) && !active?.press && !active?.grab) active = pointing.find(onPanel) ?? active;

  for (const hand of hands.values()) {
    for (const want of hand.wants.splice(0)) {
      if (want === "press" && hand.hit && !hand.press) {
        const p = hand.aimed(now);
        if (Panel.onBar(hand.hit)) take(hand);
        else if (Panel.holds(p)) press(hand, p.x, p.y, false);
      } else if (want === "take" && hand.hit && Panel.holds(hand.hit, 60)) {
        take(hand);
      } else if (want === "release") {
        if (hand.press && !hand.press.touch) release(hand);
        hand.grab = null;
      }
    }
    if (hand.grab && hand.ray) {
      // Its stick pushes the panel away and pulls it in. The point held stays under the laser.
      hand.grab.away = Math.min(Math.max(hand.grab.away * Math.exp(-stick(hand)[1] * 1.6 * dt), NEAREST), FARTHEST);
      const at = add(hand.ray.from, scaled(hand.ray.toward, hand.grab.away));
      for (let i = 0; i < 2; i++) panel.face(add(panel.center, sub(at, panel.at(...hand.grab.off))), eyes);
      hand.hit = { ...panel.local(at), point: at, away: hand.grab.away };
    } else if (hand.press && !hand.press.touch && hand.hit) {
      drag(hand, hand.hit.x, hand.hit.y);
    }
    if (hand.hit) hand.trail.push({ t: now, x: hand.hit.x, y: hand.hit.y });
    while (hand.trail.length && hand.trail[0].t < now - 250) hand.trail.shift();
  }

  // One pointer hovers: the fingertip nearest to touching, or the laser.
  const free = active && !active.press && !active.grab;
  const [finger] = pointing.filter((h) => h.near && !h.press && Panel.holds(h.tipOn)).sort((a, b) => a.tipOn.z - b.tipOn.z);
  const point = finger ? finger.tipOn : free && active.hit && Panel.holds(active.hit) ? active.hit : null;
  const busy = [...hands.values()].some((h) => h.press);
  hover(point, busy);
  if (!busy && page.control !== felt) {
    felt = page.control;
    const by = finger ?? active;
    if (felt && point) {
      by.feel(0.15, 8);
      if (by.kind === "hand") sound.play(1500, 1300, 0.012, 14);
    }
  }
  if (free && active.hit) {
    const [x, y] = stick(active);
    if (x || y) page.send("wheel", 1, (x * STICK * dt).toFixed(2), (y * STICK * dt).toFixed(2));
    if (active.kind === "head" && !active.source) look(active, now);
  }

  if (panel.going) {
    const to = mix(panel.center, panel.going, 1 - Math.exp(-dt * 9));
    const there = length(sub(to, panel.going)) < 0.002;
    panel.face(there ? panel.going : to, eyes);
    if (there) panel.going = null;
  }
}

// Tells Ruin where the pointer hovers, or that it left.
function hover(point, busy) {
  if (point) {
    if (hovered && Math.hypot(point.x - hovered.x, point.y - hovered.y) < 0.3) return;
    hovered = { x: point.x, y: point.y };
    page.pointer("move", "mouse", 0, point.x, point.y);
  } else if (hovered && !busy) {
    page.pointer("leave", "mouse", 0, hovered.x, hovered.y);
    hovered = null;
    page.control = null;
  }
}

// A tip that comes to the panel from its front touches it: down as it goes through, up as it comes off again.
function touch(hand) {
  hand.near = false;
  if (!hand.tip) {
    if (hand.press?.touch) release(hand, true);
    hand.front = null;
    return;
  }
  const p = panel.local(hand.tip.at);
  p.z -= hand.tip.radius;
  hand.tipOn = p;
  const over = Panel.holds(p, hand.press?.touch ? 80 : 20) && p.z > -THROUGH;
  if (hand.press?.touch) {
    hand.near = true;
    if (!over) release(hand, true);
    else if (p.z > OFF) release(hand);
    else drag(hand, p.x, p.y);
  } else if (over && p.z < NEAR && !hand.press && !hand.grab) {
    hand.near = true;
    if (hand.front > 0 && p.z <= 0) press(hand, p.x, p.y, true);
  }
  hand.front = over ? p.z : null;
}

// A look that stays on a control presses it, once until it looks elsewhere.
function look(hand, now) {
  const seen = hand.looked;
  if (page.control !== seen.control) {
    hand.looked = { control: page.control, since: now, done: false };
  } else if (seen.control && !seen.done && now - seen.since > LOOK) {
    seen.done = true;
    press(hand, hand.hit.x, hand.hit.y, false);
    release(hand);
  }
}

// How far a look has got to pressing, from 0 to 1.
const turnOf = ({ looked }, now) =>
  looked.control && !looked.done ? Math.min(Math.max((now - looked.since - 150) / (LOOK - 150), 0), 1) : 0;

// Its thumbstick, right and down, with nothing from one at rest.
function stick(hand) {
  const axes = hand.source?.gamepad?.axes ?? [];
  const eased = (v) => (Math.abs(v) < 0.15 ? 0 : Math.sign(v) * ((Math.abs(v) - 0.15) / 0.85) ** 1.5);
  return [eased(axes[2] ?? 0), eased(axes[3] ?? 0)];
}

// What the room shows: a dark one with a floor, or `behind` it, the real one.
function room(now, { behind = false, hole = false, floor = 0 } = {}) {
  const solids = [], beams = [], cursors = [];
  for (const hand of hands.values()) {
    for (const j of hand.joints ?? []) solids.push({ ball: true, model: ballAt(j.at, j.radius), color: [0.62, 0.68, 0.85, 1] });
    if (hand.body) solids.push({ model: stickAt(hand.body.from, hand.body.to, 0.032), color: [0.3, 0.34, 0.45, 1] });
    if (hand.near) {
      // A fingertip's cursor closes in on where it will touch.
      const p = hand.tipOn;
      if (Panel.holds(p)) {
        const size = (hand.press ? 10 : 14 + 260 * Math.max(p.z, 0)) * panel.scale;
        cursors.push({ center: panel.at(p.x, p.y, 0.002), size, turn: 0 });
      }
      continue;
    }
    if (!hand.ray) continue;
    const { from, toward } = hand.ray;
    const pointing = hand === active && onPanel(hand);
    if (hand.kind === "controller" || hand.kind === "hand") {
      // The one that points is bright up to the panel; the other only hints.
      const start = add(from, scaled(toward, 0.04));
      const end = add(from, scaled(toward, pointing ? Math.max(hand.hit.away, 0.05) : 0.35));
      const a = pointing ? (hand.press ? 1 : 0.75) : 0.3;
      beams.push({ model: stickAt(start, end, 0.0035), color: [0.75 * a, 0.95 * a, a, a] });
    }
    if (pointing) {
      const size = (hand.press || hand.grab ? 15 : 21) * panel.scale * (hand.kind === "head" ? 1.8 : 1);
      cursors.push({ center: panel.at(hand.hit.x, hand.hit.y, 0.004), size, turn: hand.kind === "head" ? turnOf(hand, now) : 0 });
    }
  }
  const lit = [...hands.values()].some((h) => h.grab) || (active?.hit && Panel.onBar(active.hit));
  return {
    sky: behind ? null : [0.055, 0.07, 0.125, 1], floor, panel, hole, picked: page.picked(), solids, beams, cursors,
    bar: { ...BAR, center: panel.at(WIDTH / 2, HEIGHT + BAR.gap + BAR.height / 2),
      color: lit ? [1, 1, 1, 1] : [0.45, 0.45, 0.45, 0.6] },
  };
}

// Takes Ruin's newest drawing. True when there was one.
function newPicture() {
  const { picture } = page;
  if (!picture) return false;
  page.picture = null;
  scene.setPicture(picture);
  return true;
}

// Without a headset: the room in the window, looked around by dragging beside the panel, with a mouse or finger for the
// laser.
const flat = { yaw: 0, pitch: 0, turning: false, x: 0, y: 0 };

function camera() {
  const w = canvas.width || 1, h = canvas.height || 1, near = 0.05, far = 60;
  // The panel fits beside the menu, whatever the window's shape.
  const menu = canvas.clientWidth > 800 ? 332 / canvas.clientWidth : 0;
  const f = Math.min(1 / Math.tan(0.44), (1 / Math.tan(0.52)) * (w / h) * (1 - menu));
  const projection = new Float32Array([(f * h) / w, 0, 0, 0, 0, f, 0, 0, -menu, 0, (far + near) / (near - far), -1, 0, 0,
    (2 * far * near) / (near - far), 0]);
  const [cy, sy, cp, sp] = [Math.cos(flat.yaw), Math.sin(flat.yaw), Math.cos(flat.pitch), Math.sin(flat.pitch)];
  const right = [cy, 0, -sy], out = [sy * cp, -sp, cy * cp], up = cross(out, right);
  const view = new Float32Array([right[0], up[0], out[0], 0, right[1], up[1], out[1], 0, right[2], up[2], out[2], 0,
    -dot(right, eyes), -dot(up, eyes), -dot(out, eyes), 1]);
  // The way to a point of the window.
  const toward = (px, py) => {
    const x = (((px / canvas.clientWidth) * 2 - 1 - menu) * w) / h / f, y = (1 - (py / canvas.clientHeight) * 2) / f;
    return unit(add(add(scaled(right, x), scaled(up, y)), scaled(out, -1)));
  };
  return { projection, view, toward };
}

function flatFrame(now) {
  if (session) return;
  requestAnimationFrame(flatFrame);
  const dt = Math.min((now - lastFrame) / 1000, 0.1);
  lastFrame = now;
  const w = Math.round(canvas.clientWidth * devicePixelRatio), h = Math.round(canvas.clientHeight * devicePixelRatio);
  if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
  const { projection, view, toward } = camera();
  hands.get("mouse")?.aim(eyes, toward(flat.x, flat.y), dt);
  interact(now, dt);
  newPicture();
  scene.draw(null, { x: 0, y: 0, width: w, height: h }, projection, view, room(now));
  page.tick();
}

canvas.addEventListener("pointermove", (e) => {
  if (session) return;
  if (flat.turning) {
    flat.yaw += (e.clientX - flat.x) * 0.003;
    flat.pitch = Math.min(Math.max(flat.pitch + (e.clientY - flat.y) * 0.003, -1.2), 1.2);
  }
  [flat.x, flat.y] = [e.clientX, e.clientY];
  if (!hands.has("mouse")) hands.set("mouse", new Hand("mouse"));
});
canvas.addEventListener("pointerdown", (e) => {
  if (session || e.button !== 0) return;
  sound.start();
  [flat.x, flat.y] = [e.clientX, e.clientY];
  canvas.setPointerCapture(e.pointerId);
  if (!hands.has("mouse")) hands.set("mouse", new Hand("mouse"));
  const mouse = hands.get("mouse");
  // A finger wasn't anywhere before it landed.
  mouse.aim(eyes, camera().toward(flat.x, flat.y), 0);
  mouse.hit = panel.cast(mouse.ray);
  if (onPanel(mouse)) mouse.wants.push("press");
  else flat.turning = true;
});
for (const end of ["pointerup", "pointercancel"]) {
  canvas.addEventListener(end, () => {
    flat.turning = false;
    hands.get("mouse")?.wants.push("release");
  });
}
canvas.addEventListener("wheel", (e) => {
  e.preventDefault();
  if (hovered) page.send("wheel", 1, e.deltaX, e.deltaY);
}, { passive: false });

// In a headset.
let session = null;
let space = null;
let layers = null;
let placed = false;
let floor = 0;
// How many a headset was given.
let frames = 0;

async function enter(mode) {
  sound.start();
  try {
    const s = await navigator.xr.requestSession(mode, { optionalFeatures: ["local-floor", "hand-tracking", "layers"] });
    await gl.makeXRCompatible();
    space = await s.requestReferenceSpace("local-floor").catch(() => null);
    floor = space ? 0 : -1.6;
    space ??= await s.requestReferenceSpace("local");
    // The headset was recentered: so is the panel.
    space.addEventListener("reset", () => { placed = false; });
    hands.clear();
    active = null;
    placed = false;
    layers = null;
    s.addEventListener("end", left);
    const wants = (kind) => (e) => {
      const source = e.inputSource;
      // Eyes that pinch weren't anywhere before that.
      if (kind === "press" && source.targetRayMode === "transient-pointer") hands.set(source, new Hand("eyes", source));
      hands.get(source)?.wants.push(kind);
      // While the head points, a hand's press is where it looks.
      if (kind !== "take") hands.get("head")?.wants.push(kind);
    };
    s.addEventListener("selectstart", wants("press"));
    s.addEventListener("selectend", wants("release"));
    s.addEventListener("squeezestart", wants("take"));
    s.addEventListener("squeezeend", wants("release"));
    // The headset's own menu is up: nothing stays pressed.
    s.addEventListener("visibilitychange", () => {
      if (s.visibilityState !== "visible") for (const h of hands.values()) release(h, true);
    });
    if (!layered(s)) plain(s);
    // Its best steady rate, up to 90 frames a second.
    const rate = Math.max(0, ...[...(s.supportedFrameRates ?? [])].filter((r) => r <= 90));
    if (rate) s.updateTargetFrameRate?.(rate)?.catch?.(() => {});
    session = s;
    behind = mode === "immersive-ar";
    s.requestAnimationFrame(headsetFrame);
  } catch (e) {
    status(`The headset didn't start: ${e.message}`, true);
  }
}

let behind = false;

// The headset was taken off, or the page left: back to the window.
function left() {
  session = null;
  layers = null;
  hands.clear();
  active = null;
  eyes = [0, 1.6, 0];
  panel.going = null;
  panel.face([0, 1.5, -FAR.away], eyes);
  requestAnimationFrame(flatFrame);
}

const sharpest = (s) => XRWebGLLayer.getNativeFramebufferScaleFactor?.(s) || 1;

// The panel as a layer of its own, under the room's. False where the headset has no such layers.
function layered(s) {
  const asked = options.get("layers");
  if (asked === "0" || typeof XRWebGLBinding === "undefined" || !XRWebGLBinding.prototype.createQuadLayer) return false;
  if (asked !== "1" && !(s.enabledFeatures?.includes("layers") ?? true)) return false;
  try {
    const binding = new XRWebGLBinding(s, gl);
    const eye = binding.createProjectionLayer({ textureType: "texture", colorFormat: gl.RGBA8, depthFormat: 0,
      scaleFactor: sharpest(s) });
    if ("fixedFoveation" in eye) eye.fixedFoveation = 0;
    const quad = binding.createQuadLayer({
      space, viewPixelWidth: Math.round(WIDTH * SCALE), viewPixelHeight: Math.round(HEIGHT * SCALE), layout: "mono",
      colorFormat: gl.RGBA8, depthFormat: 0, transform: place(), ...size(),
    });
    if ("quality" in quad) quad.quality = "text-optimized";
    const made = { binding, eye, quad, stale: true, scroll: 0 };
    quad.addEventListener?.("redraw", () => { made.stale = true; });
    // From back to front.
    s.updateRenderState({ layers: [quad, eye] });
    layers = made;
    return true;
  } catch (e) {
    console.warn("the room draws the panel, as this headset's layers don't:", e);
    return false;
  }
}

function plain(s) {
  const layer = new XRWebGLLayer(s, gl, { antialias: true, alpha: true, framebufferScaleFactor: sharpest(s) });
  // Sharp to the edges, where the panel's text is too.
  if ("fixedFoveation" in layer) layer.fixedFoveation = 0;
  s.updateRenderState({ baseLayer: layer });
}

// A layer's size is half the panel's each way.
const size = () => ({ width: (WIDTH * panel.scale) / 2, height: (HEIGHT * panel.scale) / 2 });
const place = () => {
  const [x, y, z] = panel.center;
  return new XRRigidTransform({ x, y, z }, quaternion(panel.right, panel.up, panel.out));
};

const vector = (p) => [p.x, p.y, p.z];
// The way a pose's -z points.
const forward = ({ matrix: m }) => [-m[8], -m[9], -m[10]];

function headsetFrame(now, frame) {
  const s = frame.session;
  if (s !== session) return;
  s.requestAnimationFrame(headsetFrame);
  frames++;
  const dt = Math.min((now - lastFrame) / 1000, 0.1);
  lastFrame = now;
  const viewer = frame.getViewerPose(space);
  if (!viewer) return;
  eyes = vector(viewer.transform.position);
  ahead = forward(viewer.transform);
  if (!placed) {
    placed = true;
    panel.going = null;
    panel.face(Panel.spot(eyes, ahead, FAR), eyes);
  }
  sense(frame, dt);
  interact(now, dt);
  const fresh = newPicture();
  if (layers) {
    const { quad, binding, eye } = layers;
    if (scene.picture && (fresh || layers.stale || quad.needsRedraw || page.scroll !== layers.scroll)) {
      scene.copyTo(binding.getSubImage(quad, frame), page.picked());
      layers.stale = false;
      layers.scroll = page.scroll;
    }
    quad.transform = place();
    Object.assign(quad, size());
    const what = room(now, { behind, floor, hole: true });
    for (const view of viewer.views) {
      scene.eyeTo(binding.getViewSubImage(eye, view), view.projectionMatrix, view.transform.inverse.matrix, what);
    }
  } else {
    const base = s.renderState.baseLayer;
    const what = room(now, { behind, floor });
    for (const view of viewer.views) {
      const v = base.getViewport(view);
      if (v) scene.draw(base.framebuffer, v, view.projectionMatrix, view.transform.inverse.matrix, what);
    }
  }
  page.tick();
}

// Finds where the hands and controllers are.
function sense(frame, dt) {
  const sources = new Set(frame.session.inputSources);
  const byHead = $("look").checked;
  for (const [key, hand] of hands) {
    if (key === "head" ? byHead : sources.has(key)) continue;
    // Eyes that pinched are let go as they go. The rest lost track of what they held.
    release(hand, !hand.wants.includes("release"));
    hands.delete(key);
  }
  if (byHead) {
    if (!hands.has("head")) hands.set("head", new Hand("head"));
    hands.get("head").aim(eyes, ahead, dt);
  }
  for (const source of sources) {
    const mode = source.targetRayMode;
    if (!hands.has(source)) {
      if (mode === "transient-pointer" || mode === "screen") continue;
      hands.set(source, new Hand(mode === "gaze" ? "head" : source.hand ? "hand" : "controller", source));
    }
    const hand = hands.get(source);
    const ray = frame.getPose(source.targetRaySpace, space)?.transform;
    if (!ray) {
      Object.assign(hand, { ray: null, tip: null, joints: null, body: null });
      continue;
    }
    hand.aim(vector(ray.position), forward(ray), dt);
    if (hand.kind === "controller") {
      const grip = source.gripSpace && frame.getPose(source.gripSpace, space)?.transform;
      hand.body = grip && { from: add(vector(grip.position), scaled(forward(grip), -0.06)), to: vector(ray.position) };
      hand.tip = { at: vector(ray.position), radius: 0.004 };
    } else if (hand.kind === "hand") {
      hand.joints = [];
      hand.tip = null;
      for (const [name, joint] of source.hand) {
        const p = frame.getJointPose?.(joint, space);
        if (!p) continue;
        const j = { at: vector(p.transform.position), radius: p.radius || 0.008 };
        hand.joints.push(j);
        if (name === "index-finger-tip") hand.tip = j;
      }
    }
    // The head points alone: two ways of pointing at once confuse. Touching still works.
    if (byHead) hand.ray = null;
  }
}

async function offer() {
  const can = async (mode) => (await navigator.xr?.isSessionSupported?.(mode).catch(() => false)) ?? false;
  $("vr").disabled = !(await can("immersive-vr"));
  $("ar").disabled = !(await can("immersive-ar"));
  $("pretend").hidden = !$("vr").disabled;
}

$("vr").onclick = () => enter("immersive-vr");
$("ar").onclick = () => enter("immersive-ar");

// Meta's emulator (MIT), which pretends a Quest 3 in any browser, with controls to move it and its controllers by.
const PRETEND = [
  ["https://cdn.jsdelivr.net/npm/iwer@2.10.0/build/iwer.min.js", "sha384-aCH7gkqaZEoKxdSYQEUequBomLR9e7b+l9RqB1dOsIjsF8U+pqQnrJyRGb5me4V3"],
  ["https://cdn.jsdelivr.net/npm/@iwer/devui@2.10.0/build/iwer-devui.min.js", "sha384-R89ZVXrvZQjXX2AGIHgrOlNMrD9x5LDwo3aLlU41spphjqHxvAhQlf0ezf5Ql5sT"],
];
$("pretend").onclick = async () => {
  $("pretend").disabled = true;
  try {
    for (const [src, integrity] of PRETEND) {
      await new Promise((loaded, failed) => {
        const script = Object.assign(document.createElement("script"), { src, integrity, crossOrigin: "anonymous" });
        script.onload = loaded;
        script.onerror = () => failed(new Error("the download failed"));
        document.head.append(script);
      });
    }
    const device = new IWER.XRDevice(IWER.metaQuest3);
    device.installRuntime({ forceInstall: true });
    new IWER_DevUI.DevUI(device);
    await offer();
  } catch (e) {
    status(`The pretend headset didn't load: ${e.message}`, true);
    $("pretend").disabled = false;
  }
};

const samples = await (await fetch("samples.json")).json();
for (const group of new Set(samples.map((s) => s[2]))) {
  const box = Object.assign(document.createElement("optgroup"), { label: group });
  for (const [name] of samples.filter((s) => s[2] === group)) box.append(new Option(name, name));
  $("page").append(box);
}
const show = (name) => {
  const sample = samples.find((s) => s[0] === name) ?? samples[0];
  $("page").value = sample[0];
  page.load(sample[0], sample[1]);
};
$("page").onchange = () => show($("page").value);
show(options.get("page") ?? "headset.html");
await offer();
requestAnimationFrame(flatFrame);

// For the check of all this (scripts/web-vr.mjs).
globalThis.vr = {
  page, panel, scene, hands,
  get layers() { return !!layers; },
  get frames() { return frames; },
  get active() { return active; },
  get session() { return session; },
};
