// What record.mjs opens with `--what view`: which lines stay at the top of the editor, for texts that are scrolled and
// folded at random. Lines are written from 0.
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

// Blocks in blocks, some of them long and some with no end.
const written = () => {
  const lines = [];
  let depth = 0;
  for (let left = 5 + below(90); left > 0; left--) {
    if (chance(0.06)) lines.push("");
    else if (chance(0.05)) lines.push(chance(0.5) ? "// #region a" : "// #endregion");
    else lines.push("  ".repeat(depth) + "a".repeat(1 + below(30)));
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
    lineHeight: 20, wordWrap: "off", minimap: { enabled: false }, scrollbar: { horizontal: "hidden" }, detectIndentation: false,
    smoothScrolling: false, stickyScroll: { enabled: true }, scrollBeyondLastLine: false,
  });
  const sticky = editor.getContribution("store.contrib.stickyScrollController");
  const cases = [];
  for (let i = 0; i < Number(options.get("cases")); i++) {
    const text = written();
    const tall = 60 + below(500);
    editor.layout({ width: 600, height: tall });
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
      places.push([editor.getScrollTop(), startLineNumbers.map((line) => line - 1), endLineNumbers.map((line) => line - 1), -lastLineRelativePosition]);
    }
    cases.push({ text, tall, most, closed, places });
    editor.setModel(null);
    model.dispose();
  }
  await post("/done", JSON.stringify(cases));
});
