// What record.mjs opens with `--what view`: which lines stay at the top of the editor, and what its minimap shows, for
// texts that are scrolled and folded at random. Lines are written from 0. Monaco looks up how many pixels the screen has
// for one of the page's only as it starts, so the page is opened again for each such number.
"use strict";
const options = new URLSearchParams(location.search);
const post = (kind, text) => fetch(kind, { method: "POST", body: text });
addEventListener("error", (e) => post("/error", `${e.message}\n${e.error?.stack ?? ""}`));
addEventListener("unhandledrejection", (e) => post("/error", `${e.reason?.stack ?? e.reason}`));

let seed = Number(options.get("seed")) >>> 0;
const random = () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = Math.imul(seed ^ (seed >>> 15), seed | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const below = (n) => Math.floor(random() * n);
const chance = (p) => random() < p;

const RATIOS = [1, 1.5, 2];
const PICTURES = 1;
const turn = Number(sessionStorage.getItem("turn") ?? 0);
const ratio = RATIOS[turn];
Object.defineProperty(window, "devicePixelRatio", { get: () => ratio });
seed = (seed + turn * 7919) >>> 0;

// Blocks in blocks, some of them long and some with no end.
const written = () => {
  const lines = [];
  let depth = 0;
  for (let left = (chance(0.2) ? 300 : 5) + below(90); left > 0; left--) {
    if (chance(0.06)) lines.push("");
    else if (chance(0.05)) lines.push(chance(0.5) ? "// #region a" : "// #endregion");
    else if (chance(0.1)) lines.push("\t".repeat(depth) + "\u6f22\u5b57 caf\u00e9 \ud83d\ude00\tx".repeat(1 + below(9)));
    else lines.push("  ".repeat(depth) + "aB{(=;_9".charAt(below(8)).repeat(1 + below(30)));
    if (chance(0.25)) depth += 1 + below(2);
    else if (chance(0.25)) depth = Math.max(0, depth - 1 - below(3));
  }
  return lines.join("\n");
};

require.config({ paths: { vs: "/vs" } });
require(["vs/editor/editor.main"], async () => {
  monaco.languages.register({ id: "marked" });
  monaco.languages.setLanguageConfiguration("marked", { folding: { markers: { start: /^\s*\/\/\s*#region\b/, end: /^\s*\/\/\s*#endregion\b/ } } });
  const editor = monaco.editor.create(document.getElementById("editor"), {
    lineHeight: 20, wordWrap: "off", minimap: { enabled: true }, scrollbar: { horizontal: "hidden" }, detectIndentation: false, tabSize: 2,
    smoothScrolling: false, stickyScroll: { enabled: true }, scrollBeyondLastLine: false,
  });
  const sticky = editor.getContribution("store.contrib.stickyScrollController");
  // Each text has another.
  const minimap = () => editor._modelData.view._viewParts.find((part) => part._actual?._slider)._actual;
  // The lines that the minimap has, and where the mark for what's on screen is.
  const mapped = () => {
    editor.render(true);
    const { startLineNumber, endLineNumber, sliderNeeded, sliderTop, sliderHeight } = minimap()._lastRenderData.renderedLayout;
    return [startLineNumber - 1, endLineNumber, sliderNeeded ? sliderTop : -1, sliderHeight];
  };
  // How light the minimap's first pixels are, in a light theme and in a dark one.
  const pictures = () => ["vs", "vs-dark"].map((theme) => {
    monaco.editor.setTheme(theme);
    editor.setScrollTop(0);
    editor.render(true);
    const canvas = minimap()._canvas.domNode;
    const { width, height } = canvas;
    const { data } = canvas.getContext("2d").getImageData(0, 0, width, Math.min(height, 16));
    return Array.from({ length: data.length / 4 }, (_, at) => data[at * 4].toString(16).padStart(2, "0")).join("");
  });
  const cases = JSON.parse(sessionStorage.getItem("cases") ?? "[]");
  for (let i = 0; i < Number(options.get("cases")) / RATIOS.length; i++) {
    const text = written();
    const tall = 60 + below(500);
    const wide = 150 + below(1300);
    editor.layout({ width: wide, height: tall });
    const model = monaco.editor.createModel(text, "marked");
    model.setEOL(monaco.editor.EndOfLineSequence.LF);
    model.updateOptions({ tabSize: 2, indentSize: 2 });
    editor.setModel(model);
    const folding = await editor.getContribution("editor.contrib.folding").getFoldingModel();
    const regions = folding.regions;
    folding.toggleCollapseState(Array.from({ length: regions.length }, (_, at) => regions.toRegion(at)).filter(() => chance(0.1)));
    await sticky._stickyLineCandidateProvider.update();
    await sticky._updateState?.();
    const closed = [];
    for (let at = 0; at < regions.length; at++) if (regions.isCollapsed(at)) closed.push(regions.getStartLineNumber(at) - 1);
    const most = chance(0.7) ? 5 : 1 + below(8);
    editor.updateOptions({ stickyScroll: { enabled: true, maxLineCount: most } });
    const places = [];
    for (let n = 0; n < 12; n++) {
      editor.setScrollTop(chance(0.3) ? 20 * below(model.getLineCount()) : below(20 * model.getLineCount()));
      const { startLineNumbers, endLineNumbers, lastLineRelativePosition } = sticky.findScrollWidgetState();
      places.push([editor.getScrollTop(), startLineNumbers.map((line) => line - 1), endLineNumbers.map((line) => line - 1), -lastLineRelativePosition, ...mapped()]);
    }
    const { contentLeft, minimap } = editor.getLayoutInfo();
    const letter = editor.getOption(monaco.editor.EditorOption.fontInfo).typicalHalfwidthCharacterWidth;
    const size = [minimap.minimapWidth, minimap.minimapScale, minimap.minimapCanvasInnerWidth, minimap.minimapCanvasInnerHeight];
    const shown = i < PICTURES ? pictures() : [];
    cases.push({ text, tall, most, closed, places, ratio, letter, room: wide - contentLeft, size, pictures: shown });
    editor.setModel(null);
    model.dispose();
  }
  sessionStorage.setItem("turn", turn + 1);
  sessionStorage.setItem("cases", JSON.stringify(cases));
  if (turn + 1 < RATIOS.length) location.reload();
  else await post("/done", JSON.stringify(cases));
});
