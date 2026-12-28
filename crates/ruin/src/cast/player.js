// Shows a page that an app draws with Ruin somewhere else, from the steps `ruin::cast` makes of it.
//
// Each step is a list of changes to elements that this script made: it creates them one by one, by name, and never
// hands the browser markup or code from the stream. An element or attribute that could run something, load a page or
// send a form is left out here too, whatever the stream says.
//
//   const player = new RuinPlayer(document);
//   player.play(step);        // a parsed step; false when one was missed and the whole page is needed again
//   player.onask = (ask) => { ... };  // what the viewer clicked and typed, to send to the app. Leave it out to only show
"use strict";

const SVG = "http://www.w3.org/2000/svg";
const MATHML = "http://www.w3.org/1998/Math/MathML";

const words = (text) => new Set(text.split(/\s+/));

const HTML_TAGS = words(
  `a abbr address article aside b bdi bdo blockquote br button caption cite code col colgroup data dd del details dfn
  dialog div dl dt em fieldset figcaption figure footer h1 h2 h3 h4 h5 h6 header hgroup hr i img input ins kbd label
  legend li main map mark menu meter nav ol optgroup option output p picture pre progress q rp rt ruby s samp search
  section select small span strong sub summary sup table tbody td textarea tfoot th thead time tr u ul var wbr canvas`,
);

// Ruin writes every name in small letters, and SVG has some that aren't.
const SVG_TAGS = new Map(
  `circle clipPath defs desc ellipse feBlend feColorMatrix feComposite feDropShadow feFlood feGaussianBlur feMerge
  feMergeNode feMorphology feOffset feTurbulence filter foreignObject g image line linearGradient marker mask path pattern
  polygon polyline radialGradient rect stop svg symbol text textPath tspan use`
    .split(/\s+/)
    .map((name) => [name.toLowerCase(), name]),
);
const SVG_ATTRIBUTES = new Map(
  `baseFrequency clipPathUnits filterUnits gradientTransform gradientUnits markerHeight markerUnits markerWidth
  maskContentUnits maskUnits numOctaves pathLength patternContentUnits patternTransform patternUnits preserveAspectRatio
  primitiveUnits refX refY spreadMethod startOffset stdDeviation textLength viewBox`
    .split(/\s+/)
    .map((name) => [name.toLowerCase(), name]),
);
const MATHML_TAGS = words(
  `math menclose merror mfrac mi mmultiscripts mn mo mover mpadded mphantom mprescripts mroot mrow ms mspace msqrt mstyle
  msub msubsup msup mtable mtd mtext mtr munder munderover none semantics`,
);

const NAME = /^[a-z_][a-z0-9_:.-]*$/;
const REFUSED = words("action formaction ping srcdoc srcset target download autofocus http-equiv");
const ADDRESSES = words("src href xlink:href poster");

// Starts an element's animations again: they're taken away and come back.
const RESTART = "[data-ruin-restart], [data-ruin-restart]::before, [data-ruin-restart]::after { animation: none !important }";

class RuinPlayer {
  constructor(page) {
    this.page = page;
    this.window = page.defaultView;
    this.onask = null;
    this.onsize = null;
    this.restarts = this.sheet(RESTART);
    this.clear();
    // A link or a form is the app's business, not the browser's.
    page.addEventListener("submit", (event) => event.preventDefault());
    page.addEventListener("click", (event) => this.clicked(event));
    page.addEventListener("input", (event) => this.edited(event));
  }

  // Shows nothing, until the next whole page.
  clear() {
    this.number = null;
    this.nodes = new Map();
    this.ids = new WeakMap();
    this.kept = new WeakMap();
    // What was typed here and the app hasn't answered yet, oldest first.
    this.asked = [];
    this.page.body.replaceChildren();
    for (const element of [this.page.documentElement, this.page.body]) {
      for (const name of element.getAttributeNames()) element.removeAttribute(name);
    }
    this.page.adoptedStyleSheets = [];
  }

  play(step) {
    if (step.whole) this.clear();
    else if (this.number === null || step.step !== this.number + 1) return false;
    this.number = step.step;
    const animations = [];
    for (const change of step.changes) {
      if (change[0] === "animation") animations.push(change);
      else this.make(change);
    }
    if (animations.length > 0) this.catchUp(animations);
    return true;
  }

  make(change) {
    const [kind, id] = change;
    const node = this.nodes.get(id);
    switch (kind) {
      case "size":
        this.onsize?.(change[1], change[2]);
        break;
      case "sheets":
        this.page.adoptedStyleSheets = [...change[1].map((css) => this.sheet(css)), this.restarts];
        break;
      case "element":
        this.element(change);
        break;
      case "text": {
        const [, , parent, before, text] = change;
        this.put(id, this.page.createTextNode(text), parent, before);
        break;
      }
      case "write":
        if (node) node.data = change[2];
        break;
      case "attr":
        if (node) this.attribute(node, change[2], change[3]);
        break;
      case "move":
        if (node) this.put(id, node, change[2], change[3]);
        break;
      case "offset":
        if (node) this.offset(node, change.slice(2));
        break;
      case "scroll":
        node?.scrollTo({ left: change[2], top: change[3], behavior: "instant" });
        break;
      case "value":
        if (node) this.value(id, node, change[2]);
        break;
      case "checked":
        if (node) node.checked = change[2];
        break;
      case "remove":
        if (node) this.remove(node);
        break;
      case "restart":
        if (node) {
          node.setAttribute("data-ruin-restart", "");
          node.getBoundingClientRect();
          node.removeAttribute("data-ruin-restart");
        }
        break;
      // A newer Ruin's change that this player doesn't know.
      default:
        break;
    }
  }

  element([, id, parent, before, tag, attributes]) {
    // The page has these two from the start.
    const own = { html: this.page.documentElement, body: this.page.body }[tag];
    const node = own ?? this.create(this.nodes.get(parent), tag);
    for (let i = 0; i + 1 < attributes.length; i += 2) this.attribute(node, attributes[i], attributes[i + 1]);
    if (own) this.know(id, own);
    else this.put(id, node, parent, before);
  }

  create(parent, tag) {
    const inside = parent?.namespaceURI;
    const name = parent?.localName;
    if (tag === "svg" || (inside === SVG && !["foreignObject", "desc", "title"].includes(name))) {
      return this.page.createElementNS(SVG, SVG_TAGS.get(tag) ?? "g");
    }
    if (tag === "math" || (inside === MATHML && !["mi", "mo", "mn", "ms", "mtext"].includes(name))) {
      return this.page.createElementNS(MATHML, MATHML_TAGS.has(tag) ? tag : "mrow");
    }
    // A name with a hyphen is nothing to a browser but a box to style.
    const known = HTML_TAGS.has(tag) || /^[a-z][a-z0-9]*-[a-z0-9-]+$/.test(tag);
    return this.page.createElement(known ? tag : "div");
  }

  know(id, node) {
    this.nodes.set(id, node);
    this.ids.set(node, id);
  }

  put(id, node, parent, before) {
    this.know(id, node);
    const into = this.nodes.get(parent) ?? this.page.body;
    const next = this.nodes.get(before) ?? null;
    into.insertBefore(node, next?.parentNode === into ? next : null);
  }

  remove(node) {
    const forget = (n) => {
      this.nodes.delete(this.ids.get(n));
      for (const child of n.childNodes) forget(child);
    };
    forget(node);
    if (node === this.page.body || node === this.page.documentElement) this.page.body.replaceChildren();
    else node.remove();
  }

  attribute(node, name, value) {
    if (!NAME.test(name) || name.startsWith("on") || REFUSED.has(name)) return;
    if (value !== null && ADDRESSES.has(name) && !this.mayLoad(name, value)) return;
    const written = node.namespaceURI === SVG ? (SVG_ATTRIBUTES.get(name) ?? name) : name;
    if (value === null) node.removeAttribute(written);
    else node.setAttribute(written, value);
    if (name === "style") {
      const kept = this.kept.get(node) ?? {};
      kept.style = value;
      this.kept.set(node, kept);
      if (kept.offset) this.offset(node, kept.offset);
    }
  }

  // An address of a picture or another page: never a script's.
  mayLoad(name, value) {
    try {
      const { protocol } = new URL(value, this.page.baseURI);
      return ["http:", "https:"].includes(protocol) || (name !== "href" && /^data:image\//i.test(value.trim()));
    } catch {
      return false;
    }
  }

  // Where the app moved a box to, from where the page has it: pixels, and percent of its own size.
  offset(node, [x, y, xPercent, yPercent]) {
    const kept = this.kept.get(node) ?? {};
    if (x || y || xPercent || yPercent) {
      kept.offset = [x, y, xPercent, yPercent];
      node.style.translate = `calc(${x}px + ${xPercent}%) calc(${y}px + ${yPercent}%)`;
    } else {
      kept.offset = null;
      if (kept.style) node.setAttribute("style", kept.style);
      else node.removeAttribute("style");
    }
    this.kept.set(node, kept);
  }

  value(id, node, value) {
    const answered = this.asked.findIndex(([asked, text]) => asked === id && text === value);
    if (answered >= 0) {
      // The answer to what was typed here, and perhaps typed on since.
      this.asked = this.asked.filter(([asked], i) => asked !== id || i > answered);
      return;
    }
    this.asked = this.asked.filter(([asked]) => asked !== id);
    if (node.value !== value) node.value = value;
  }

  sheet(css) {
    const sheet = new this.window.CSSStyleSheet();
    sheet.replaceSync(css);
    return sheet;
  }

  // Someone who comes late has the animations where everyone else does.
  catchUp(changes) {
    const running = new Map();
    for (const animation of this.page.getAnimations()) {
      const { target, pseudoElement } = animation.effect ?? {};
      const key = `${this.ids.get(target)} ${pseudoElement ?? ""} ${animation.animationName}`;
      running.set(key, [...(running.get(key) ?? []), animation]);
    }
    for (const [, id, pseudo, name, nth, seconds] of changes) {
      const same = running.get(`${id} ${pseudo} ${name}`) ?? [];
      const animation = same[same.length - 1 - nth];
      if (animation) animation.currentTime = seconds * 1000;
    }
  }

  clicked(event) {
    if (event.target.closest?.("a")) event.preventDefault();
    if (!this.onask) return;
    const what = "a, button, summary, label, input[type=checkbox], input[type=radio], [role=button], [tabindex]";
    const node = event.target.closest?.(what);
    const id = this.ids.get(node);
    // A label's click comes again as its control's own.
    if (id !== undefined && node.localName !== "label") this.onask(["activate", id]);
  }

  edited(event) {
    const node = event.target;
    const id = this.ids.get(node);
    if (!this.onask || id === undefined || ["checkbox", "radio"].includes(node.type)) return;
    this.asked.push([id, node.value]);
    this.onask(["value", id, node.value]);
  }
}

// On the page `ruin::cast::Host` serves, the steps come from there. `?delay=4` shows them four seconds late, to go with
// a video that is.
function watch(page) {
  const { search } = page.location;
  const delay = Number(new URLSearchParams(search).get("delay")) * 1000 || 0;
  const player = new RuinPlayer(page);
  const frame = page.defaultView.frameElement;
  // The page is laid out at the app's own size, where what it places by the pixel is right, and scaled to fit here.
  player.onsize = (width, height) => {
    if (!frame) return;
    const outside = frame.ownerDocument.defaultView;
    const fit = () => {
      const scale = Math.min(outside.innerWidth / width, outside.innerHeight / height);
      frame.style.width = `${width}px`;
      frame.style.height = `${height}px`;
      frame.style.transform = `scale(${scale})`;
    };
    fit();
    outside.onresize = fit;
  };

  let stream;
  const later = (what) => (delay > 0 ? setTimeout(what, delay) : what());
  const open = () => {
    stream?.close();
    stream = new EventSource(`/ruin/stream${search}`);
    const mine = stream;
    stream.onmessage = (event) => {
      const step = JSON.parse(event.data);
      later(() => {
        if (mine !== stream) return;
        if (!player.play(step)) {
          open();
          return;
        }
        // A frame shows what's behind it only while both have one color scheme.
        if (frame && step.whole) frame.style.colorScheme = getComputedStyle(page.documentElement).colorScheme;
      });
    };
    // The app closed. Its last frame shouldn't stay; the browser tries again by itself.
    stream.onerror = () => later(() => mine === stream && player.clear());
    stream.addEventListener("asks", () => {
      player.onask = (ask) => fetch(`/ruin/ask${search}`, { method: "POST", body: JSON.stringify(ask) });
    });
  };
  open();
}

if (typeof document !== "undefined" && document.documentElement.hasAttribute("data-ruin-cast")) watch(document);
