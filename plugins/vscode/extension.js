// What VS Code asks about a .rnx file, asked of `ruin lsp`. It has no package to install: the protocol's shapes are close to
// VS Code's own, and what has to be turned into the other is here.
"use strict";

const vscode = require("vscode");
const { Server } = require("./server.js");

const GUIDE = "https://github.com/Azazel-Labs/Ruin/blob/main/docs/rnx.md";
const FILES = { language: "rnx", scheme: "file" };
/** A server that ends this often within a minute isn't started again. */
const ENDS = 3;

let server;
let mistakes;
let log;
let ends = [];

exports.activate = (context) => {
  log = vscode.window.createOutputChannel("Ruin");
  mistakes = vscode.languages.createDiagnosticCollection("ruin");
  const watcher = vscode.workspace.createFileSystemWatcher("**/*.{rnx,css,html}");
  const changed = (type) => (uri) => tell("workspace/didChangeWatchedFiles", { changes: [{ uri: String(uri), type }] });
  context.subscriptions.push(
    log,
    mistakes,
    watcher,
    watcher.onDidCreate(changed(1)),
    watcher.onDidChange(changed(2)),
    watcher.onDidDelete(changed(3)),
    vscode.workspace.onDidOpenTextDocument(opened),
    vscode.workspace.onDidChangeTextDocument(typed),
    vscode.workspace.onDidCloseTextDocument((doc) => isOurs(doc) && tell("textDocument/didClose", named(doc))),
    vscode.workspace.onDidChangeConfiguration((e) => e.affectsConfiguration("ruin.path") && restart()),
    vscode.workspace.onDidGrantWorkspaceTrust(start),
    vscode.commands.registerCommand("ruin.restart", restart),
    ...providers(),
  );
  start();
};

exports.deactivate = () => server?.stop();

// ---- The server

function start() {
  if (!vscode.workspace.isTrusted || server) return;
  const command = vscode.workspace.getConfiguration("ruin").get("path") || "ruin";
  const started = new Server(command, {
    log: (text) => log.append(text),
    told: (method, params) => method === "textDocument/publishDiagnostics" && show(params),
    ended: (why) => server === started && ended(command, why),
  });
  server = started;
  const can = { textDocument: { completion: { completionItem: { snippetSupport: true } } } };
  server
    .ask("initialize", { processId: process.pid, rootUri: null, capabilities: can, initializationOptions: { listsAgain: true } })
    .catch(() => {});
  tell("initialized", {});
  vscode.workspace.textDocuments.forEach(opened);
}

async function restart() {
  const old = server;
  server = undefined;
  ends = [];
  mistakes.clear();
  await old?.stop();
  start();
}

async function ended(command, why) {
  server = undefined;
  mistakes.clear();
  log.appendLine(`\`${command} lsp\`: ${why}`);
  const now = Date.now();
  ends = [...ends.filter((at) => now - at < 60_000), now];
  if (why !== "missing" && ends.length < ENDS) return start();
  const text =
    why === "missing"
      ? `There's no \`${command}\` command, which has all of Ruin's help with .rnx files but their colors. \`cargo install ruin --features cli\` adds it.`
      : `\`${command} lsp\` keeps ending. It may be a Ruin from before it had that: \`cargo install ruin --features cli\` has the newest.`;
  const chosen = await vscode.window.showWarningMessage(text, "Guide", "Set Its Path", "What It Said");
  if (chosen === "Guide") vscode.env.openExternal(vscode.Uri.parse(GUIDE));
  if (chosen === "Set Its Path") vscode.commands.executeCommand("workbench.action.openSettings", "ruin.path");
  if (chosen === "What It Said") log.show();
}

const tell = (method, params) => server?.tell(method, params);

/** The answer, turned by `into` into VS Code's own. Nothing when there's none. */
async function ask(method, params, token, into) {
  if (!server) return undefined;
  try {
    const answer = await server.ask(method, params, token);
    return answer ? into(answer) : undefined;
  } catch (e) {
    // What was asked can't be done, and why is for who asked. The rest is the server's own trouble.
    if (e.code === -32803) throw e;
    if (e.code !== -32800) log.appendLine(`${method}: ${e.message}`);
    return undefined;
  }
}

// ---- The files that are open

const isOurs = (doc) => doc.uri.scheme === "file" && doc.languageId === "rnx";
const named = (doc) => ({ textDocument: { uri: String(doc.uri) } });
const place = (doc, position) => ({ ...named(doc), position: { line: position.line, character: position.character } });

function opened(doc) {
  if (!isOurs(doc)) return;
  const { uri } = named(doc).textDocument;
  tell("textDocument/didOpen", { textDocument: { uri, languageId: "rnx", version: doc.version, text: doc.getText() } });
}

function typed({ document: doc, contentChanges: changes, reason }) {
  if (!isOurs(doc) || !changes.length) return;
  tell("textDocument/didChange", { ...named(doc), contentChanges: [{ text: doc.getText() }] });
  const editor = vscode.window.activeTextEditor;
  const closes = changes.length === 1 && changes[0].text === ">" && !changes[0].rangeLength && reason === undefined;
  if (closes && editor?.document === doc && vscode.workspace.getConfiguration("ruin", doc).get("closeTags")) {
    closeTag(editor, changes[0].range.start.translate(0, 1));
  }
}

async function closeTag(editor, at) {
  const doc = editor.document;
  const { version } = doc;
  const tag = await ask("ruin/closeTag", place(doc, at), undefined, (tag) => tag);
  // Whoever types on has passed it.
  if (!tag || doc.version !== version || !editor.selections.every((s) => s.isEmpty && s.active.isEqual(at))) return;
  editor.insertSnippet(new vscode.SnippetString("$0").appendText(tag), at, { undoStopBefore: false, undoStopAfter: false });
}

// ---- The protocol's shapes, as VS Code's

const range = ({ start, end }) => new vscode.Range(start.line, start.character, end.line, end.character);
const edit = (e) => new vscode.TextEdit(range(e.range), e.newText);
const location = (l) => new vscode.Location(vscode.Uri.parse(l.uri, true), range(l.range));
const markdown = (text) => new vscode.MarkdownString(text.value);

function edits({ changes }) {
  const all = new vscode.WorkspaceEdit();
  for (const [uri, list] of Object.entries(changes)) all.set(vscode.Uri.parse(uri, true), list.map(edit));
  return all;
}

function mistake(d) {
  const one = new vscode.Diagnostic(range(d.range), d.message, d.severity - 1);
  return Object.assign(one, { source: d.source, code: d.code, tags: d.tags });
}

function show({ uri, diagnostics }) {
  mistakes.set(vscode.Uri.parse(uri, true), diagnostics.map(mistake));
}

function completion(i) {
  const item = new vscode.CompletionItem(i.label, i.kind - 1);
  item.detail = i.detail;
  item.documentation = i.documentation && markdown(i.documentation);
  item.sortText = i.sortText;
  item.range = range(i.textEdit.range);
  item.insertText = new vscode.SnippetString(i.textEdit.newText);
  item.additionalTextEdits = i.additionalTextEdits?.map(edit);
  item.command = i.command;
  return item;
}

function signature(help) {
  const all = new vscode.SignatureHelp();
  all.signatures = help.signatures.map((s) => {
    const one = new vscode.SignatureInformation(s.label, markdown(s.documentation));
    one.parameters = s.parameters.map((p) => new vscode.ParameterInformation(p.label));
    return one;
  });
  all.activeSignature = help.activeSignature;
  all.activeParameter = help.activeParameter;
  return all;
}

function action(a) {
  const one = new vscode.CodeAction(a.title, vscode.CodeActionKind.QuickFix);
  return Object.assign(one, { edit: edits(a.edit), diagnostics: a.diagnostics.map(mistake), isPreferred: a.isPreferred });
}

function symbol(s) {
  return new vscode.DocumentSymbol(s.name, "", s.kind - 1, range(s.range), range(s.selectionRange));
}

function providers() {
  const { languages } = vscode;
  const at = (method, into, more) => (doc, position, token) =>
    ask(`textDocument/${method}`, { ...place(doc, position), ...more }, token, into);
  const locations = (all) => all.map(location);
  return [
    languages.registerCompletionItemProvider(
      FILES,
      {
        provideCompletionItems: (doc, position, token, { triggerCharacter }) =>
          at("completion", (all) => all.map(completion), { context: { triggerCharacter } })(doc, position, token),
      },
      ..."</.:\"'= -",
    ),
    languages.registerHoverProvider(FILES, {
      provideHover: at("hover", (h) => new vscode.Hover(markdown(h.contents), range(h.range))),
    }),
    languages.registerDefinitionProvider(FILES, { provideDefinition: at("definition", locations) }),
    languages.registerReferenceProvider(FILES, {
      provideReferences: (doc, position, context, token) => at("references", locations, { context })(doc, position, token),
    }),
    languages.registerDocumentHighlightProvider(FILES, {
      provideDocumentHighlights: at("documentHighlight", (all) => all.map((h) => new vscode.DocumentHighlight(range(h.range)))),
    }),
    languages.registerRenameProvider(FILES, {
      prepareRename: at("prepareRename", range),
      provideRenameEdits: (doc, position, newName, token) => at("rename", edits, { newName })(doc, position, token),
    }),
    languages.registerSignatureHelpProvider(FILES, { provideSignatureHelp: at("signatureHelp", signature) }, "(", ","),
    languages.registerLinkedEditingRangeProvider(FILES, {
      provideLinkedEditingRanges: at(
        "linkedEditingRange",
        (l) => new vscode.LinkedEditingRanges(l.ranges.map(range), new RegExp(l.wordPattern)),
      ),
    }),
    languages.registerDocumentSymbolProvider(FILES, {
      provideDocumentSymbols: (doc, token) => ask("textDocument/documentSymbol", named(doc), token, (all) => all.map(symbol)),
    }),
    languages.registerDocumentFormattingEditProvider(FILES, {
      provideDocumentFormattingEdits: (doc, _, token) => ask("textDocument/formatting", named(doc), token, (all) => all.map(edit)),
    }),
    languages.registerCodeActionsProvider(
      FILES,
      {
        provideCodeActions: (doc, { start, end }, context, token) =>
          ask("textDocument/codeAction", { ...named(doc), range: { start, end } }, token, (all) => all.map(action)),
      },
      { providedCodeActionKinds: [vscode.CodeActionKind.QuickFix] },
    ),
  ];
}
