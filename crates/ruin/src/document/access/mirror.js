// Keeps a browser page's elements as a Ruin page's accessibility tree is, for screen readers to read: Ruin draws into a
// canvas, which to them is a picture. The elements are in a layer over the canvas, unseen, each where Ruin draws what it
// stands for, so that a reader's cursor, a finger exploring the screen and a magnifier find it there. They have ARIA's
// roles and states, and are changed in place, so that the browser announces live regions itself.
//
// `ruin::AccessMirror` (Rust) says what to make and what changed. For a host of your own:
//
//   const mirror = new AccessMirror(layer, (node, action, value) => { /* Document::access_action */ });
//   mirror.apply(update);          // each of AccessMirror::update's, in order
//   mirror.focus();                // the reader's focus follows Ruin's, while the page has the keyboard
//
// `layer` is an element over the canvas, as big as the whole Ruin page, that scrolls with it. Its elements take the
// pointer, as browsers look for what's under a finger that explores the screen by it: hand Ruin the pointer's events and
// the keys that come to the layer as you do the canvas's. A click that comes with no press is the reader's, and is told
// to `act` as are the focus and a slider's steps: `click`, `focus`, `increment` and `decrement`.

const STYLE = `
.ruin-access { position: absolute; left: 0; top: 0; overflow: clip; opacity: 0; pointer-events: none; z-index: 1;
  -webkit-user-select: none; user-select: none; -webkit-touch-callout: none; forced-color-adjust: none }
.ruin-access * { position: absolute; left: 0; top: 0; margin: 0; padding: 0; border: 0; outline: none; background: none;
  box-sizing: border-box; pointer-events: auto; touch-action: none; cursor: inherit; font: 16px/1.2 sans-serif;
  color: transparent; white-space: pre-wrap }
.ruin-access .leaf { overflow: clip }
`;
// How long after a press or its release a click is still its own, in milliseconds.
const PRESS_MS = 700;

let made = 0;

export class AccessMirror {
  constructor(layer, act) {
    this.layer = layer;
    this.act = act;
    // Ids are the page's, which may have several mirrors.
    this.prefix = `ruin-access-${++made}-`;
    this.nodes = new Map();
    // Ruin's focus, and whether the browser's is being moved there.
    this.focused = null;
    this.moving = false;
    // The text box that stands in for the field being typed into, that field, and the one it has the place of.
    this.box = this.typing = null;
    this.boxed = this.boxHad = this.boxText = this.boxAttrs = null;
    this.pressed = -Infinity;
    this.ended = new AbortController();
    const { signal } = this.ended;
    layer.classList.add("ruin-access");
    // Its text is Ruin's to change, not a translator's.
    layer.translate = false;
    if (!document.getElementById("ruin-access-style")) {
      const style = document.createElement("style");
      style.id = "ruin-access-style";
      style.textContent = STYLE;
      document.head.append(style);
    }
    // Chrome has a reader's click come as a mouse's press first, in the middle of the element, where something else may
    // be. A mouse's own press has a pressure (0.5), and this one none: it's kept from the host, and the click counts.
    let simulated = false;
    for (const type of ["pointerdown", "mousedown", "pointerup", "mouseup"]) {
      addEventListener(type, (e) => {
        if (type === "pointerdown") {
          simulated = e.pointerType === "mouse" && e.pressure === 0 && this.has(e.target);
          if (simulated) this.pressed = -Infinity;
        }
        if (simulated) e.stopImmediatePropagation();
        else this.pressed = performance.now();
      }, { capture: true, signal });
    }
    layer.addEventListener("focusin", (e) => {
      const node = this.node(e.target);
      if (node && !this.moving && node !== this.focused) this.act(node, "focus");
    }, { signal });
    // A browser steps a slider for a reader by pressing arrows on it, whatever has the focus.
    layer.addEventListener("keydown", (e) => {
      const node = this.node(e.target);
      if (!node || e.target === document.activeElement || !/^(slider|spinbutton)$/.test(e.target.getAttribute("role"))) return;
      const step = { ArrowUp: "increment", ArrowRight: "increment", ArrowDown: "decrement", ArrowLeft: "decrement" }[e.key];
      if (!step) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      this.act(node, step);
    }, { capture: true, signal });
    this.onClick = (e) => {
      const node = this.node(e.currentTarget);
      // A press's own click: Ruin had the press.
      if (!node || performance.now() - this.pressed < PRESS_MS) return;
      e.stopPropagation();
      this.act(node, this.nodes.get(node)?.field ? "focus" : "click");
    };
  }

  // Takes the elements and the listeners away.
  remove() {
    this.unbox();
    this.ended.abort();
    this.nodes.clear();
    this.layer.replaceChildren();
  }

  // The node element `el` stands for.
  node(el) {
    return el?.id?.startsWith(this.prefix) ? el.id.slice(this.prefix.length) : null;
  }

  // Whether `el` is one of the mirror's.
  has(el) {
    return !!el && el !== this.layer && this.layer.contains(el);
  }

  // Brings the elements up to date with one of Ruin's updates, an object or its JSON.
  apply(update) {
    if (typeof update === "string") update = JSON.parse(update);
    const had = this.has(document.activeElement);
    if (update.full) {
      this.unbox();
      this.nodes.clear();
      this.layer.replaceChildren();
    }
    for (const n of update.nodes) this.set(n);
    // Once all are there, each goes in its place.
    for (const n of update.nodes) this.fill(n);
    for (const id of update.removed) {
      const n = this.nodes.get(id);
      if (!n) continue;
      if (this.boxed === id) this.unbox();
      (n.around ?? n.el).remove();
      this.nodes.delete(id);
    }
    if (update.full && update.nodes.length) this.layer.append(this.outer(update.nodes[0].id));
    this.focused = update.focus;
    // Another page's field, if any.
    if (update.full) this.typing = update.focus;
    if (this.box) this.typeIn(this.box, this.typing);
    // What had the focus went, or moved in the page, which takes it away.
    if (had) this.focus();
  }

  // What's put in a node's parent for it: its element, or what's around that.
  outer(id) {
    const n = this.nodes.get(id);
    return n && (n.around ?? n.el);
  }

  set(n) {
    let was = this.nodes.get(n.id);
    if (!was) {
      const el = document.createElement("div");
      el.id = this.prefix + n.id;
      was = { el, around: null, attrs: {}, role: null, text: null, field: false };
      this.nodes.set(n.id, was);
      // A field's text box has its place in this, which stays (see typeIn).
      if (n.field) (was.around = document.createElement("div")).append(el);
    }
    const { el } = was;
    const [x, y, w, h] = n.at ?? [0, 0, 0, 0];
    const place = `left:${x}px;top:${y}px;width:${w}px;height:${h}px`;
    if (was.place !== place) el.style.cssText = was.place = place;
    this.name(was, n);
    Object.assign(was, { attrs: n.attrs, role: n.role, field: n.field });
    // Only on what takes one: a reader calls everything with a listener "clickable".
    if (n.click || n.field) el.addEventListener("click", this.onClick);
    else el.removeEventListener("click", this.onClick);
  }

  // Gives node `was`'s element the role and attributes of `n`, in place of those it has.
  name(was, n) {
    const { el } = was;
    if (el.getAttribute("role") !== n.role) {
      if (n.role) el.setAttribute("role", n.role);
      else el.removeAttribute("role");
    }
    for (const name of Object.keys(was.attrs)) if (!(name in n.attrs)) el.removeAttribute(name);
    for (const [name, value] of Object.entries(n.attrs)) {
      const to = this.value(name, value);
      if (el.getAttribute(name) !== to) el.setAttribute(name, to);
    }
  }

  // An attribute's value, with the ids of nodes as those of their elements.
  value(name, value) {
    if (name !== "aria-controls" && name !== "aria-activedescendant") return value;
    return value.split(" ").map((id) => this.prefix + id).join(" ");
  }

  // Puts in a node's element what's in it: its children, moving only those out of order, or its text.
  fill(n) {
    const was = this.nodes.get(n.id), { el } = was;
    el.classList.toggle("leaf", !n.in.length);
    if (!n.in.length) {
      if (was.text !== null && n.text !== null && el.firstChild?.nodeType === 3) {
        // The same text node: a live region announces what changed in it.
        if (el.firstChild.data !== n.text) el.firstChild.data = n.text;
      } else if (was.text !== n.text || el.firstChild) {
        el.textContent = n.text ?? "";
      }
      was.text = n.text;
      return;
    }
    if (was.text !== null) el.textContent = "";
    was.text = null;
    let next = null;
    for (let i = n.in.length - 1; i >= 0; i--) {
      const child = this.outer(n.in[i]);
      if (!child) continue;
      if (child.parentNode !== el || child.nextSibling !== next) {
        // Moved, not taken out and put in, where the browser can: it keeps the focus.
        if (child.isConnected && el.isConnected && el.moveBefore) el.moveBefore(child, next);
        else el.insertBefore(child, next);
      }
      next = child;
    }
  }

  // Has the browser's focus on the element with Ruin's. Call it when Ruin's moves, or when the canvas gets the keyboard,
  // and only then: it takes the keyboard from whatever has it. False when Ruin's focus is on nothing here, or on a field
  // with a text box of its own. `node`, where the host knows it already, is the one Ruin's went to, or null.
  focus(node = this.focused) {
    this.focused = node;
    const was = node !== null && this.nodes.get(node);
    if (!was || !("tabindex" in was.attrs) || this.boxed === node) return false;
    const { el } = was;
    if (document.activeElement !== el) {
      this.moving = true;
      el.focus({ preventScroll: true });
      this.moving = false;
    }
    return true;
  }

  // Field `node`, Ruin's focus if it isn't given, is typed into in `box`, a text box of the host's (an `<input>` it
  // keeps over the field, for input methods and a phone's keyboard): it's read in the field's place, by the field's name.
  // Call it before the box gets the focus, so that it's read there from the first. `null`: none is typed into.
  typeIn(box, node = this.focused) {
    const field = box && node !== null ? this.nodes.get(node) : null;
    this.typing = box ? node : null;
    if (!box || !field?.field) {
      this.unbox();
      this.box = box;
      return;
    }
    if (this.boxed !== node) {
      this.unbox();
      this.boxed = node;
      // Only what has no role of its own changes: a reader would take the box, focused in the same moment, for gone
      // with an element that became something else around it.
      field.el.hidden = true;
      box.id ||= this.prefix + "box";
      field.around?.setAttribute("aria-owns", box.id);
    }
    this.box = box;
    // What the box has of its own, to give back.
    this.boxHad ??= Object.fromEntries(["role", "aria-label", "aria-description"].map((a) => [a, box.getAttribute(a)]));
    // The box is emptied as it's typed into: what the field has in it is said as it gets the focus.
    this.boxText ??= box.type === "password" ? "" : field.text ?? "";
    const attrs = { ...field.attrs };
    for (const name of ["tabindex", "aria-live", "aria-atomic", "aria-relevant"]) delete attrs[name];
    const description = [this.boxText, attrs["aria-description"]].filter(Boolean).join(", ");
    if (description) attrs["aria-description"] = description;
    if (field.role !== "textbox") attrs.role = field.role;
    for (const name of Object.keys(this.boxAttrs ?? {})) if (!(name in attrs)) box.removeAttribute(name);
    for (const [name, value] of Object.entries(attrs)) {
      const to = this.value(name, value);
      if (box.getAttribute(name) !== to) box.setAttribute(name, to);
    }
    this.boxAttrs = attrs;
  }

  // The field's own element is read again.
  unbox() {
    if (this.boxed === null) return;
    const was = this.nodes.get(this.boxed), { box } = this;
    this.boxed = null;
    for (const name of Object.keys(this.boxAttrs)) box.removeAttribute(name);
    for (const [name, value] of Object.entries(this.boxHad)) {
      if (value === null) box.removeAttribute(name);
      else box.setAttribute(name, value);
    }
    this.boxHad = this.boxText = this.boxAttrs = null;
    if (!was) return;
    was.around?.removeAttribute("aria-owns");
    was.el.hidden = false;
  }
}
