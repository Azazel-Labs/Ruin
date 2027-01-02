// What record.mjs opens: see there. Positions are written as VS Code has them, from 0: lines, and UTF-16 columns.
"use strict";
const options = new URLSearchParams(location.search);
const post = (kind, text) => fetch(kind, { method: "POST", body: text });
// What Monaco itself can't do: the recording ends before it.
const ITS_OWN = /Overlapping ranges are not allowed|BracketPairsTree/;
// Its list of suggestions sometimes closes while it's being opened, and then goes to the first of none.
// And a snippet whose places all went with the one another was put in at can't be gone on in.
const LOSES = /SuggestWidget\] Invalid index|_placeholderGroupsIdx\] is not iterable/;
let lost = false;
addEventListener("error", (e) => (lost ||= LOSES.test(e.message)) || ITS_OWN.test(e.message + e.error?.stack) || post("/error", `${e.message}\n${e.error?.stack ?? ""}`));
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
  "editor.action.moveSelectionToPreviousFindMatch", "editor.action.selectHighlights", "editor.action.jumpToBracket",
  "editor.action.jumpToBracket", "editor.action.selectToBracket"];
const CHANGES = ["tab", "outdent", "deleteLeft", "deleteLeft", "deleteRight", "deleteWordLeft", "deleteWordStartLeft", "deleteWordEndLeft",
  "deleteWordRight", "deleteWordStartRight", "deleteWordEndRight", "deleteInsideWord", "deleteWordPartLeft", "deleteWordPartRight",
  "deleteAllLeft", "deleteAllRight", "lineBreakInsert", "editor.action.insertLineBefore", "editor.action.insertLineAfter",
  "editor.action.indentLines", "editor.action.outdentLines", "editor.action.copyLinesUpAction", "editor.action.copyLinesDownAction",
  "editor.action.duplicateSelection", "editor.action.moveLinesUpAction", "editor.action.moveLinesDownAction", "editor.action.deleteLines",
  "editor.action.joinLines", "editor.action.commentLine", "editor.action.addCommentLine", "editor.action.removeCommentLine",
  "editor.action.blockComment", "editor.action.removeBrackets"];
// What puts lines or letters in another order or writes them another way, and what selects more around the cursor.
const ARRANGES = [...["sortLinesAscending", "sortLinesDescending", "removeDuplicateLines", "reverseLines", "trimTrailingWhitespace", "reindentlines",
  "reindentselectedlines", "transformToUppercase", "transformToLowercase", "transformToTitlecase", "transformToSnakecase", "transformToCamelcase",
  "transformToPascalcase", "transformToKebabcase", "transpose", "transpose", "transposeLetters", "transposeLetters", "moveCarretLeftAction",
  "moveCarretRightAction", ...Array(4).fill(["smartSelect.expand", "smartSelect.expand", "smartSelect.shrink"]).flat()].map((id) => `editor.action.${id}`),
  ...Array(4).fill(["cursorUndo", "cursorUndo", "cursorRedo"]).flat()];
// Those that lose some of several cursors.
const ALONE = /transpose|moveCarret|trimTrailing/;
const FINDS = ["actions.find", "actions.findWithSelection", "editor.action.startFindReplaceAction", "closeFindWidget",
  ...Array(3).fill(["editor.action.nextMatchFindAction", "editor.action.previousMatchFindAction", "editor.action.replaceOne"]).flat(),
  "editor.action.nextSelectionMatchFindAction", "editor.action.previousSelectionMatchFindAction", "toggleFindCaseSensitive",
  "toggleFindWholeWord", "toggleFindRegex", "toggleFindInSelection", "toggleFindInSelection", "togglePreserveCase",
  "editor.action.selectAllMatches", "editor.action.replaceAll"];
const FOUND = ["foo", "FOO", "o", "x", " ", "bar(", "case", "é", "日", "foo\nfoo", "\n", "text", "name", "a", "", "C"];
const PATTERNS = ["o+", "\\w+", "^", "$", "^\\s*", "(\\w)(\\w*)", "a|$", "\\n", "foo\\n", "[", "(?<=o)", "\\bx\\b", ".", "[a-c]", "(x)|(a)", "\\W", "\\s+$",
  "(?:)", "o\\n?", "[^a]", "\\/\\*.*"];
const REPLACEMENTS = ["", "x", "bar", "Foo-Bar", "$1", "\\u$1", "$&$&", "\\U$1", "\\t$2-$0", "$$", "\\L$&\\n", "foo_bar"];
const FOLDS = [...["fold", "unfold", "toggleFold"].flatMap((id) => [id, id, id, `${id}Recursively`]), "foldAll", "foldAll", "unfoldAll",
  "foldAllExcept", "unfoldAllExcept", "foldLevel1", "foldLevel2", "foldLevel3", "foldAllBlockComments", "foldAllMarkerRegions",
  "unfoldAllMarkerRegions", "createFoldingRangeFromSelection", "createFoldingRangeFromSelection", "removeManualFoldingRanges",
  "gotoParentFold", "gotoPreviousFold", "gotoNextFold"].map((id) => `editor.${id}`);
const PARTS = ["foo", "bar ", " ", "x", "(", ")", "{", "}", ", ", "\n", "\n", "\n\t", "\n    ", "\t", "é", "$1", "$1", "$2", "$3", "$0", "${1:foo}", "${2:bar}",
  "${3:a b}", "${0:end}", "${1:foo $2}", "${2:x${3:y}z}", "${1:}", "${1:a\nb}", "${1/(.*)/${1:/upcase}/}", "${2/o/0/g}", "${1:${2:in}}",
  "$TM_SELECTED_TEXT", "${1:$TM_SELECTED_TEXT}", "$TM_LINE_NUMBER", "$CURSOR_INDEX", "${NOTHING:else}", "$TM_CURRENT_LINE", "\\$"];
const CHOICES = ["${1|foo,bar|}", "${2|a,foo,b b|}", "${1|x|}", "$1", " ", "x", "(", "\n"];
// What's typed when something is suggested.
const WORDS = ["f", "f", "fo", "foo", "o", "b", "b", "ba", "a", "x", "c", "F", "_", "t", "1", "日", ".", ".", ".", " ", " ", "(", ";", "\"", "/", "\n"];
const NAMES = ["foo", "foo", "fooBar", "foo_bar", "bar", "baz", "barFoo", "x", "xFoo", "case", "camelCase", "text", "print", "Foo", "日本", "a b", "for", "of", "é", "b.foo"];
const TEXTS = ["foo()", "foo(${1:a}, $2)$0", "bar$0baz", "x\n\ty\n", "$1", "", "${1|foo,bar|}", "foo", "$TM_LINE_NUMBER", "a\\$b"];
const IN_LIST = [...Array(6).fill("acceptSelectedSuggestion"), "acceptAlternativeSelectedSuggestion", "acceptAlternativeSelectedSuggestion",
  "selectNextSuggestion", "selectNextSuggestion", "selectPrevSuggestion", "selectNextPageSuggestion", "selectPrevPageSuggestion",
  "selectFirstSuggestion", "selectLastSuggestion", "hideSuggestWidget"];
const BY_LIST = ["editor.action.triggerSuggest", "editor.action.triggerSuggest", "editor.action.triggerSuggest", "deleteLeft", "deleteLeft", "deleteLeft",
  "cursorLeft", "cursorRight", "cursorLeft", "cursorWordLeft", "cursorDown", "deleteRight", "deleteWordLeft", "undo", "undo", "redo", "cursorEnd",
  "editor.action.insertCursorBelow", "removeSecondaryCursors"];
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
    folding: all.folding && { ...all.folding, markers: all.folding.markers && { start: new RegExp(all.folding.markers.start), end: new RegExp(all.folding.markers.end) } },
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

const line = () => pick(["", "", "  ", "    ", "\t"]) + Array.from({ length: below(6) }, () => pick(PIECES)).join("");
const textOf = () => Array.from({ length: 1 + below(9) }, line).join("\n");
// One with more to fold.
const foldedText = () => Array.from({ length: 4 + below(16) }, () =>
  chance(0.15) ? "" : pick(["", "  ", "    ", "    ", "        ", "\t"]) + (chance(0.2) ? pick(["// #region a", "// #endregion"]) : line().trim())).join("\n");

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
  // VS Code's own setting, which Monaco has no value for.
  editor._configurationService.updateValues([["files.trimTrailingWhitespaceInRegexAndStrings", true]]);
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
  const finder = editor.getContribution("editor.contrib.findController");
  const find = finder.getState();
  const IDLE = { isRevealed: false, isReplaceRevealed: false, searchScope: null, searchString: "", replaceString: "", isRegex: false,
    matchCase: false, wholeWord: false, preserveCase: false };
  // After an edit it looks again a moment later, which is now.
  const settled = () => {
    const later = finder._model?._updateDecorationsScheduler;
    if (!later?.isScheduled()) return;
    later.cancel();
    finder._model.research(false);
  };
  // What can be folded is found a moment later too, and what a cursor is in is opened later still: both are now.
  const folding = editor.getContribution("editor.contrib.folding");
  const nextTurn = () => new Promise((r) => setTimeout(r));
  let changed = false;
  let moved = false;
  const startFolding = async () => {
    const model = folding.foldingModel;
    folding.updateScheduler.dispose();
    folding.cursorChangedScheduler.dispose();
    folding.foldingModelPromise = Promise.resolve(model);
    folding.updateScheduler = { trigger: () => ((changed = true), Promise.resolve(model)), cancel() {}, dispose() {} };
    folding.cursorChangedScheduler = { schedule: () => (moved = true), cancel() {}, dispose() {} };
    changed = true;
    await settleFolds();
  };
  const settleFolds = async () => {
    await nextTurn();
    for (let i = 0; i < 5 && (changed || moved); i++) {
      if (changed) {
        changed = false;
        const model = folding.foldingModel;
        const ranges = await folding.getRangeProvider(model.textModel).compute({ isCancellationRequested: false, onCancellationRequested() {} });
        const starts = editor.getSelections().map((s) => s.startLineNumber);
        model.update(ranges, { startsInside: (first, last) => starts.some((line) => line >= first && line <= last) });
      }
      if (moved) {
        moved = false;
        folding.revealCursor();
      }
      await nextTurn();
    }
  };
  const folded = () => {
    const regions = folding.foldingModel.regions;
    return Array.from({ length: regions.length }, (_, i) => [regions.getStartLineNumber(i) - 1, regions.getEndLineNumber(i) - 1, regions.isCollapsed(i) ? 1 : 0, regions.getSource(i)]);
  };
  const focus = async () => {
    editor.focus();
    for (let i = 0; i < 2; i++) await new Promise((r) => setTimeout(r));
  };
  const found = () => {
    if (!find.isRevealed) return null;
    const within = finder._model._decorations.getFindScopes();
    const ranges = (all) => all.map((r) => [...place(r.startLineNumber, r.startColumn), ...place(r.endLineNumber, r.endColumn)]);
    return {
      text: find.searchString, count: find.matchesCount, at: find.matchesPosition, replaces: find.isReplaceRevealed,
      first: ranges(finder._model._findMatches(within, false, 9).slice(0, 8).map(({ range }) => range)), within: ranges(within ?? []),
    };
  };
  // The brackets that are marked for the main cursor.
  const brackets = (model) => {
    // It colors what was typed a moment later, and doesn't know until then whether a bracket there is in a string.
    model.tokenization.forceTokenization(model.getLineCount());
    const at = editor.getPosition();
    const pair = model.bracketPairs.matchBracket(at) ?? model.bracketPairs.findEnclosingBrackets(at);
    return (pair ?? []).map((r) => [...place(r.startLineNumber, r.startColumn), ...place(r.endLineNumber, r.endColumn)]);
  };
  const finding = async (model) => {
    if (chance(0.35)) {
      const regex = chance(0.5);
      const to = { text: pick(regex ? PATTERNS : FOUND), replacement: pick(REPLACEMENTS), regex, matchCase: chance(0.3), wholeWords: chance(0.2), keepCase: chance(0.3) };
      const typed = find.isRevealed && chance(0.6);
      // Its own field has the keys as someone types.
      document.activeElement.blur();
      find.change({ searchString: to.text, replaceString: to.replacement, isRegex: regex, matchCase: to.matchCase, wholeWord: to.wholeWords, preserveCase: to.keepCase }, typed);
      return [typed ? "typed" : "find", to];
    }
    let id = pick(FINDS);
    // It goes back to where the part that it looks in was before the edits, once it's opened again.
    if (find.searchScope && (/^actions|start|SelectionMatch/.test(id) || (/MatchFindAction/.test(id) && !find.matchesCount))) id = "closeFindWidget";
    if (!find.isRevealed && /toggleFindInSelection|replace|selectAllMatches/.test(id)) id = "actions.find";
    // With several lines in the replacement, it goes on from a column that counts them all.
    if (id === "editor.action.replaceOne" && find.isRegex && (/\\n/.test(find.replaceString) || editor.getSelection().startLineNumber < editor.getSelection().endLineNumber)) id = "editor.action.replaceAll";
    // Of several parts that it looks in, it replaces only in the first, and a word or line that goes on past the part isn't one to it
    // though it's marked as one. Ruin replaces what's marked.
    if (id === "editor.action.replaceOne" && (find.searchScope?.length > 1 || (find.searchScope && (find.wholeWord || find.isRegex)))) id = "editor.action.replaceAll";
    trigger("keyboard", id, null);
    for (let i = 0; i < 20; i++) await null;
    // Opening it takes its model away and makes another, in its own time.
    for (let i = 0; i < 50 && find.isRevealed && !finder._model; i++) await new Promise((r) => setTimeout(r));
    if (/replace(One|All)/.test(id)) finder._model?._updateDecorationsScheduler.cancel();
    return ["run", id];
  };
  const snippets = editor.getContribution("snippetController2");
  const filling = () => {
    const snippet = Array.from({ length: 1 + below(6) }, () => pick(suggests && chance(0.5) ? CHOICES : PARTS)).join("");
    // It asks for a place at its end when it's put in another, and a session has none that isn't in the text.
    snippets.insert(snippet);
    return ["snippet", snippet];
  };
  // Monaco mixes up what the cursors put in when some touch each other and they aren't in the text's order.
  const touch = () => {
    const all = editor.getSelections();
    const sorted = [...all].sort(monaco.Range.compareRangesUsingStarts);
    const near = sorted.some((s, i) => i > 0 && !sorted[i - 1].getEndPosition().isBefore(s.getStartPosition()));
    return near && sorted.some((s, i) => s !== all[i]);
  };
  // The places of the snippets that are being filled in, and whether there's one after this and before it.
  const places = (model) => {
    // Undoing a snippet ends it in Monaco, but only once the cursor moves after that.
    snippets._updateState();
    if (!snippets.isInSnippet()) return null;
    // One that was in a place that another snippet was put in is gone, but Monaco still marks where it was.
    const marked = (s) => [...s._placeholderDecorations].filter(([of]) => s._placeholderGroups.some((group) => group.includes(of)));
    const all = snippets._session._snippets.flatMap(marked).map(([of, id]) => {
      const r = model.getDecorationRange(id);
      return [...place(r.startLineNumber, r.startColumn), ...place(r.endLineNumber, r.endColumn), of.isFinalTabstop ? 1 : 0];
    });
    return { all, next: !!snippets._hasNextTabstop.get(), prev: !!snippets._hasPrevTabstop.get() };
  };
  // What an app suggests: the same wherever it's asked for, but for what each replaces.
  const suggested = () => {
    const some = (p, make) => (chance(p) ? make() : undefined);
    const item = () => ({
      label: pick(NAMES), kind: pick([0, 1, 13, 18]), text: some(0.5, () => pick(TEXTS)), snippet: chance(0.6), sort: some(0.15, () => pick(NAMES)),
      filter: some(0.15, () => pick(NAMES)), commit: some(0.3, () => pick([".", "(", ";", ".;"])), preselect: chance(0.15),
      ...some(0.25, () => ({ back: below(4), wide: some(0.5, () => below(4)) })), edit: some(0.1, () => "use x\n"), again: chance(0.08),
    });
    return {
      typed: chance(0.85), words: chance(0.7), characters: some(0.6, () => "."), incomplete: chance(0.2),
      items: chance(0.25) ? [] : Array.from({ length: 1 + below(chance(0.2) ? 30 : 9) }, item),
    };
  };
  const provide = (all) => (model, { lineNumber, column }) => {
    const at = (column) => Math.min(Math.max(1, column), model.getLineMaxColumn(lineNumber));
    const range = (from, to) => new monaco.Range(lineNumber, at(from), lineNumber, at(to));
    const ofItem = ({ back, wide }) => {
      if (back === undefined) return {};
      const short = range(column - back, column);
      return { range: wide === undefined ? short : { insert: short, replace: range(column - back, column + wide) } };
    };
    const suggestions = all.items.map((item) => ({
      label: item.label, kind: item.kind, insertText: item.text ?? item.label, insertTextRules: item.snippet ? 4 : 0, sortText: item.sort, filterText: item.filter,
      commitCharacters: item.commit?.split(""), preselect: item.preselect, ...ofItem(item),
      additionalTextEdits: item.edit ? [{ range: new monaco.Range(1, 1, 1, 1), text: item.edit }] : undefined,
      command: item.again ? { id: "editor.action.triggerSuggest", title: "" } : undefined,
    }));
    return { suggestions, incomplete: all.incomplete };
  };
  const suggest = editor.getContribution("editor.contrib.suggestController");
  // What's suggested comes a moment later, which is waited for.
  const settleSuggestions = async () => {
    const { model, widget } = suggest;
    for (let i = 0; i < 400 && (model._triggerQuickSuggest._token !== undefined || (model._triggerState && !model._completionModel)); i++) await nextTurn();
    // When the list closes while it opens, Monaco goes on as if it were open, and doesn't open it when asked to.
    if (widget.value._state === 0) widget.value._ctxSuggestWidgetVisible.reset();
  };
  const listed = () => {
    const widget = suggest.widget.value;
    // Open, or as it was before what was typed since.
    if (![3, 4].includes(widget._state)) return { count: 0, chosen: 0, rows: [] };
    const { items } = widget._completionModel;
    return { count: items.length, chosen: widget.getFocusedItem()?.index ?? -1, rows: items.slice(0, 12).map((item) => item.textLabel) };
  };
  const press = (model) => {
    let to = anywhere(model);
    // Someone can only press a line that's in sight.
    while (folds && folding.hiddenRangeModel.isHidden(to.lineNumber)) to = anywhere(model);
    return {
      line: to.lineNumber - 1, at: to.column - 1, column: to.column - 1 + (chance(0.3) ? below(8) : 0),
      by: pick(["Character", "Character", "Character", "Word", "Line"]), grows: chance(0.4), adds: chance(0.4), columns: chance(0.15),
    };
  };
  const pressed = (p) => {
    // As the view's controller does for a mouse (`dispatchMouse`).
    const position = { lineNumber: p.line + 1, column: p.at + 1 };
    const run = (id, more) => trigger("mouse", id, { position, viewPosition, ...more });
    const viewPosition = editor._getViewModel().coordinatesConverter.convertModelPositionToViewPosition(new monaco.Position(p.line + 1, p.at + 1));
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
  let undone = -1;
  const trigger = (source, id, payload) => {
    if (["undo", "redo", "editor.action.selectAll"].includes(id) || editor.getAction(id)) editor.trigger(source, id, payload);
    else if (!editor._triggerEditorCommand(source, id, payload)) missing.add(id);
    if (/^(un|re)do$/.test(id)) undone = editor.getModel().getAlternativeVersionId();
  };
  const step = async (model) => {
    if (arranges && chance(0.5)) {
      let id = pick(ARRANGES);
      if (ALONE.test(id) && editor.getSelections().length > 1) id = "removeSecondaryCursors";
      // After undoing, Monaco still goes back to where the cursor was before that, which was another text.
      if (/^cursor.*do$/.test(id) && model.getAlternativeVersionId() === undone) id = "cursorRight";
      // What's around the cursor is asked for, and comes later.
      if (/smartSelect/.test(id)) await editor.getAction(id).run();
      else trigger("keyboard", id, null);
      return ["run", id];
    }
    if (finds && chance(0.5)) return finding(model);
    if (folds && chance(0.4)) {
      let id = pick(FOLDS);
      // From the last one there is, it goes to the first line.
      const { regions } = folding.foldingModel;
      if (id === "editor.gotoNextFold" && regions.length && regions.getStartLineNumber(regions.length - 1) === editor.getSelection().startLineNumber) id = "editor.gotoPreviousFold";
      trigger("keyboard", id, null);
      return ["run", id];
    }
    if (fills && snippets.isInSnippet() && chance(0.4)) {
      const { next, prev } = places(model);
      const id = chance(0.05) ? "leaveSnippet" : prev && (!next || chance(0.3)) ? "jumpToPrevSnippetPlaceholder" : "jumpToNextSnippetPlaceholder";
      trigger("keyboard", id, null);
      return ["run", id];
    }
    if (fills && chance(snippets.isInSnippet() ? 0.06 : 0.35) && !touch()) return filling();
    if (suggests && chance(0.8)) {
      const shown = listed().count > 0;
      if (chance(shown ? 0.4 : 0.6)) {
        const text = pick(WORDS);
        editor.trigger("keyboard", "type", { text });
        return ["type", text];
      }
      let id = pick(shown && chance(0.6) ? IN_LIST : BY_LIST);
      if (emptied && id === "undo") id = "deleteLeft";
      trigger("keyboard", id, null);
      return ["run", id];
    }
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
    let id = kind < 0.64 && !emptied ? pick(["undo", "undo", "undo", "redo"]) : kind < 0.76 ? pick(MOVES) : kind < 0.85 ? pick(SELECTS) : pick(CHANGES);
    // With several cursors, it looks for the others' brackets where they were before it took the first one's away.
    if (id === "editor.action.removeBrackets" && editor.getSelections().length > 1) id = "removeSecondaryCursors";
    if (NO_STOP.test(id)) editor.pushUndoStop();
    trigger("keyboard", id, null);
    return ["run", id];
  };

  const cases = [];
  let finds = false;
  let folds = false;
  let fills = false;
  let arranges = false;
  let suggests = null;
  for (let i = 0; i < Number(options.get("cases")); i++) {
    const language = pick(["plain", "rich", "rich"]);
    const tabs = pick([{ tabSize: 4, indentSize: 4, insertSpaces: true }, { tabSize: 4, indentSize: 4, insertSpaces: false }, { tabSize: 2, indentSize: 2, insertSpaces: true }]);
    folds = chance(0.4);
    const text = folds ? foldedText() : textOf();
    const model = monaco.editor.createModel(text, language);
    // A line alone gets the line ends of the system that Chrome runs on.
    model.setEOL(monaco.editor.EndOfLineSequence.LF);
    model.updateOptions(tabs);
    suggests = chance(0.35) ? suggested() : null;
    const provided = suggests && monaco.languages.registerCompletionItemProvider(language, {
      triggerCharacters: suggests.characters?.split("") ?? [], provideCompletionItems: provide(suggests),
    });
    editor.updateOptions({
      folding: folds, quickSuggestions: suggests?.typed ? { other: "on", comments: "off", strings: "off" } : false, quickSuggestionsDelay: 0,
      suggestOnTriggerCharacters: !!suggests, wordBasedSuggestions: suggests?.words ? "currentDocument" : "off",
    });
    editor.setModel(model);
    // It would go by where the cursor was in the text before.
    suggest.model._currentSelection = editor.getSelection();
    if (folds) {
      model.updateOptions(tabs);
      await startFolding();
    }
    clipboard = null;
    // Some commands leave a step to undo though they changed nothing, and take away what could be done again. Ruin has
    // none for those, so what's pressed after one isn't to undo.
    const push = model.pushEditOperations;
    emptied = false;
    broken = lost = false;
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
    undone = -1;
    // It keeps what it had for the text before.
    editor.getContribution("editor.contrib.smartSelectController")._state = undefined;
    find.change(IDLE, false);
    finds = !suggests && chance(0.4);
    fills = !finds && chance(0.4);
    arranges = !finds && !fills && !suggests && chance(0.5);
    if (!editor.hasTextFocus()) await focus();
    let before = text;
    for (let n = 0; n < Number(options.get("steps")); n++) {
      model.tokenization.forceTokenization(model.getLineCount());
      // Monaco's own settings are given to it again now and then.
      model.updateOptions(tabs);
      let op, what;
      try {
        const was = String(selections());
        [op, what] = await step(model);
        settled();
        if (folds) await settleFolds();
        if (suggests) await settleSuggestions();
        // Typing over a match that was gone to isn't undone along with what was typed before. Monaco does both at once.
        if (finds && (/MatchFindAction|selectAllMatches/.test(what) || ((FINDS.includes(what) || op === "typed") && String(selections()) !== was))) editor.pushUndoStop();
        if (finds && (!editor.hasTextFocus() || /^actions|start/.test(what))) {
          // Undoing and others go by where the keys go, which the find box notices a moment later.
          await focus();
        }
      } catch (error) {
        lost ||= LOSES.test(error.message);
        if (!broken && !lost) throw error;
      }
      if (broken || lost) break;
      const now = model.getValue();
      steps.push([op, what, selections(), now === before ? null : now, finds ? found() : null, brackets(model), folds ? folded() : null, fills || suggests ? places(model) : null, suggests ? listed() : null]);
      before = now;
      if (now.length > 4000) break;
    }
    cases.push({ language, tabs, text, suggests, steps });
    editor.setModel(null);
    provided?.dispose();
    model.dispose();
  }
  if (missing.size) throw new Error([...missing].join(" "));
  await post("/done", JSON.stringify(cases));
});
