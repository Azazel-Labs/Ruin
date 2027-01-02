// What record.mjs opens: see there. Positions are written as VS Code has them, from 0: lines, and UTF-16 columns.
"use strict";
const options = new URLSearchParams(location.search);
const post = (kind, text) => fetch(kind, { method: "POST", body: text });
// What Monaco itself can't do: the recording ends before it.
const ITS_OWN = /Overlapping ranges are not allowed/;
addEventListener("error", (e) => ITS_OWN.test(e.message) || post("/error", `${e.message}\n${e.error?.stack ?? ""}`));
addEventListener("unhandledrejection", (e) => ITS_OWN.test(e.reason) || post("/error", `${e.reason?.stack ?? e.reason}`));

let seed = Number(options.get("seed")) >>> 0;
const random = () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = Math.imul(seed ^ (seed >>> 15), seed | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const below = (n) => Math.floor(random() * n);
const pick = (list) => list[below(list.length)];
const chance = (p) => random() < p;

const PIECES = ["foo", "bar(", ")", "{", "}", "[", "]", " ", "  ", "    ", "\t", "\"text\"", "'a'", "// note", "/* in */", "/*", "*/",
  "camelCase", "snake_name", "HTTPServer2", "x", "+=", "->", ".", ",", ";", "é", "日本", "😀", "e\u0301", "case 1:", " * ", "foo", "foo bar"];
const TYPED = ["a", "b", "x", " ", " ", "(", ")", "{", "}", "[", "]", "\"", "'", "/", "*", "<", "\n", "\n", "\n", ".", ";", "é", "1", "foo", "a b"];
const MOVES = ["Left", "Right", "Up", "Down", "PageUp", "PageDown", "Home", "End", "LineStart", "LineEnd", "Top", "Bottom",
  ...["", "Start", "End", "Accessibility"].flatMap((kind) => [`Word${kind}Left`, `Word${kind}Right`]), "WordPartLeft", "WordPartRight"]
  .flatMap((move) => [`cursor${move}`, `cursor${move}Select`]);
const SELECTS = [...["Left", "Right", "Up", "Down", "PageUp", "PageDown"].map((way) => `cursorColumnSelect${way}`),
  ...["Right", "Down", "Right"].map((way) => `cursorColumnSelect${way}`),
  "editor.action.selectAll", "expandLineSelection", "cancelSelection", "removeSecondaryCursors", "editor.action.insertCursorAbove",
  "editor.action.insertCursorBelow", "editor.action.insertCursorAtEndOfEachLineSelected", "editor.action.addCursorsToBottom",
  "editor.action.addCursorsToTop", "editor.action.addSelectionToNextFindMatch", "editor.action.addSelectionToNextFindMatch",
  "editor.action.addSelectionToPreviousFindMatch", "editor.action.moveSelectionToNextFindMatch",
  "editor.action.moveSelectionToPreviousFindMatch", "editor.action.selectHighlights"];
const CHANGES = ["tab", "outdent", "deleteLeft", "deleteLeft", "deleteRight", "deleteWordLeft", "deleteWordStartLeft", "deleteWordEndLeft",
  "deleteWordRight", "deleteWordStartRight", "deleteWordEndRight", "deleteInsideWord", "deleteWordPartLeft", "deleteWordPartRight",
  "deleteAllLeft", "deleteAllRight", "lineBreakInsert", "editor.action.insertLineBefore", "editor.action.insertLineAfter",
  "editor.action.indentLines", "editor.action.outdentLines", "editor.action.copyLinesUpAction", "editor.action.copyLinesDownAction",
  "editor.action.duplicateSelection", "editor.action.moveLinesUpAction", "editor.action.moveLinesDownAction", "editor.action.deleteLines",
  "editor.action.joinLines", "editor.action.commentLine", "editor.action.addCommentLine", "editor.action.removeCommentLine",
  "editor.action.blockComment"];
// Ruin makes an undo stop where these select, as with every other way to. VS Code doesn't, so one is made for it here.
const NO_STOP = /FindMatch$|selectHighlights|addCursorsTo|AtEndOfEachLine/;

// Monaco takes VS Code's language configuration with its patterns made, as VS Code's workbench makes them.
const configured = (all) => {
  const pair = (p) => (Array.isArray(p) ? { open: p[0], close: p[1] } : p);
  const made = (o) => Object.fromEntries(Object.entries(o).map(([k, v]) => [k, /Text$|Pattern$/.test(k) && k !== "appendText" && k !== "removeText" ? new RegExp(v) : v]));
  const INDENT = { none: 0, indent: 1, indentOutdent: 2, outdent: 3 };
  return {
    ...all,
    autoClosingPairs: all.autoClosingPairs?.map(pair),
    surroundingPairs: all.surroundingPairs?.map(pair),
    indentationRules: all.indentationRules && made(all.indentationRules),
    onEnterRules: all.onEnterRules?.map(({ action, ...rest }) => ({ ...made(rest), action: { ...action, indentAction: INDENT[action.indent] } })),
  };
};

// The same tokens as the grammar that the test in Ruin has for these languages.
const tokens = {
  getInitialState: () => state(false),
  tokenize(line, { inside }) {
    const found = [];
    let at = 0;
    while (at < line.length) {
      const rest = line.slice(at);
      const match = inside ? /^.*?\*\/|^.*/.exec(rest) : /^\/\*|^\/\/.*|^"(?:[^"\\]|\\.)*"?|^'(?:[^'\\]|\\.)*'?/.exec(rest);
      if (!match) {
        if (found.at(-1)?.scopes !== "") found.push({ startIndex: at, scopes: "" });
        at += 1;
        continue;
      }
      const comment = inside || rest[0] === "/";
      if (found.at(-1)?.scopes !== "comment" || !inside) found.push({ startIndex: at, scopes: comment ? "comment" : "string" });
      if (inside) inside = !match[0].endsWith("*/");
      else if (match[0] === "/*") inside = true;
      at += match[0].length;
    }
    return { tokens: found, endState: state(inside) };
  },
};
function state(inside) {
  return { inside, clone: () => state(inside), equals: (other) => other.inside === inside };
}

const textOf = () => Array.from({ length: 1 + below(9) }, () =>
  pick(["", "", "  ", "    ", "\t"]) + Array.from({ length: below(6) }, () => pick(PIECES)).join("")).join("\n");

require.config({ paths: { vs: "/vs" } });
require(["vs/editor/editor.main"], async () => {
  const languages = await (await fetch("/languages.json")).json();
  for (const [id, all] of Object.entries(languages)) {
    monaco.languages.register({ id });
    monaco.languages.setLanguageConfiguration(id, configured(all));
    monaco.languages.setTokensProvider(id, tokens);
  }
  const editor = monaco.editor.create(document.getElementById("editor"), {
    lineHeight: 20, wordWrap: "off", quickSuggestions: false, suggestOnTriggerCharacters: false, wordBasedSuggestions: "off",
    parameterHints: { enabled: false }, scrollbar: { horizontal: "hidden", vertical: "hidden" }, minimap: { enabled: false },
    autoIndent: "full", detectIndentation: false, occurrencesHighlight: "off", codeLens: false, folding: false, links: false,
  });
  editor.layout({ width: 900, height: 440 });
  const place = (line, column) => [line - 1, column - 1];
  const selections = () => editor.getSelections().map((s) =>
    [...place(s.selectionStartLineNumber, s.selectionStartColumn), ...place(s.positionLineNumber, s.positionColumn)]);
  const anywhere = (model) => {
    const lineNumber = 1 + below(model.getLineCount());
    return model.validatePosition({ lineNumber, column: 1 + below(model.getLineMaxColumn(lineNumber)) });
  };
  const copied = () => {
    const { sourceText } = editor._getViewModel().getPlainTextToCopy(editor.getSelections(), true, false);
    const pieces = Array.isArray(sourceText) ? sourceText : null;
    const line = editor.getSelections().length === 1 && editor.getSelection().isEmpty();
    return { text: pieces ? pieces.join(editor.getModel().getEOL()) : sourceText, multicursorText: pieces, pasteOnNewLine: line };
  };
  let clipboard = null;
  let emptied = false;
  let broken = false;
  const press = (model) => {
    const to = anywhere(model);
    return {
      line: to.lineNumber - 1, at: to.column - 1, column: to.column - 1 + (chance(0.3) ? below(8) : 0),
      by: pick(["Character", "Character", "Character", "Word", "Line"]), grows: chance(0.4), adds: chance(0.4), columns: chance(0.15),
    };
  };
  const pressed = (p) => {
    // As the view's controller does for a mouse (`dispatchMouse`).
    const position = { lineNumber: p.line + 1, column: p.at + 1 };
    const run = (id, more) => trigger("mouse", id, { position, viewPosition: position, ...more });
    if (p.columns) return run("columnSelect", { mouseColumn: p.column + 1, doColumnSelect: p.grows });
    if (p.by === "Line") {
      if (p.adds) return p.grows ? run("lastCursorLineSelectDrag") : run("createCursor", { wholeLine: true });
      return p.grows ? run("_lineSelectDrag") : run("_lineSelect");
    }
    if (p.by === "Word") {
      if (p.adds) return run("lastCursorWordSelect");
      return p.grows ? run("_wordSelectDrag") : run("_wordSelect");
    }
    if (p.adds) return p.grows ? run("_lastCursorMoveToSelect") : run("createCursor");
    return p.grows ? run("_moveToSelect") : run("_moveTo");
  };

  const missing = new Set();
  const trigger = (source, id, payload) => {
    if (["undo", "redo", "editor.action.selectAll"].includes(id) || editor.getAction(id)) editor.trigger(source, id, payload);
    else if (!editor._triggerEditorCommand(source, id, payload)) missing.add(id);
  };
  const step = (model) => {
    const kind = random();
    if (kind < 0.1) {
      const count = pick([1, 1, 2, 3]);
      const set = Array.from({ length: count }, () => {
        const [a, b] = [anywhere(model), chance(0.5) ? anywhere(model) : null];
        return new monaco.Selection(a.lineNumber, a.column, (b ?? a).lineNumber, (b ?? a).column);
      });
      const op = ["set", set.map((s) => [...place(s.selectionStartLineNumber, s.selectionStartColumn), ...place(s.positionLineNumber, s.positionColumn)])];
      editor.pushUndoStop();
      editor.setSelections(set);
      return op;
    }
    if (kind < 0.42) {
      const text = pick(TYPED);
      editor.trigger("keyboard", "type", { text });
      return ["type", text];
    }
    if (kind < 0.47) {
      const p = press(model);
      pressed(p);
      return ["press", p];
    }
    if (kind < 0.5) {
      clipboard = copied();
      if (chance(0.5)) return ["copy", clipboard];
      const op = ["cut", clipboard];
      editor.trigger("keyboard", "cut");
      return op;
    }
    if (kind < 0.54 && clipboard) {
      editor.trigger("keyboard", "paste", clipboard);
      return ["paste", clipboard];
    }
    const id = kind < 0.64 && !emptied ? pick(["undo", "undo", "undo", "redo"]) : kind < 0.76 ? pick(MOVES) : kind < 0.85 ? pick(SELECTS) : pick(CHANGES);
    if (NO_STOP.test(id)) editor.pushUndoStop();
    trigger("keyboard", id, null);
    return ["run", id];
  };

  const cases = [];
  for (let i = 0; i < Number(options.get("cases")); i++) {
    const language = pick(["plain", "rich", "rich"]);
    const tabs = pick([{ tabSize: 4, indentSize: 4, insertSpaces: true }, { tabSize: 4, indentSize: 4, insertSpaces: false }, { tabSize: 2, indentSize: 2, insertSpaces: true }]);
    const text = textOf();
    const model = monaco.editor.createModel(text, language);
    // A line alone gets the line ends of the system that Chrome runs on.
    model.setEOL(monaco.editor.EndOfLineSequence.LF);
    model.updateOptions(tabs);
    editor.setModel(model);
    clipboard = null;
    // Some commands leave a step to undo though they changed nothing, and take away what could be done again. Ruin has
    // none for those, so what's pressed after one isn't to undo.
    const push = model.pushEditOperations;
    emptied = false;
    broken = false;
    model.pushEditOperations = function (...all) {
      const was = this.getValue();
      let given = null;
      try {
        given = push.apply(this, all);
      } catch (error) {
        broken = true;
        throw error;
      }
      emptied ||= this.getValue() === was;
      return given;
    };
    const steps = [];
    let before = text;
    for (let n = 0; n < Number(options.get("steps")); n++) {
      model.tokenization.forceTokenization(model.getLineCount());
      let op, what;
      try {
        [op, what] = step(model);
      } catch (error) {
        if (!broken) throw error;
      }
      if (broken) break;
      const now = model.getValue();
      steps.push([op, what, selections(), ...(now === before ? [] : [now])]);
      before = now;
      if (now.length > 4000) break;
    }
    cases.push({ language, tabs, text, steps });
    editor.setModel(null);
    model.dispose();
  }
  if (missing.size) throw new Error([...missing].join(" "));
  await post("/done", JSON.stringify(cases));
});
