// What someone does in a .rnx file, done in a real VS Code. `node run.mjs` starts it.
"use strict";

const assert = require("node:assert");
const vscode = require("vscode");

const nap = () => new Promise((done) => setTimeout(done, 200));

/** What `find` gives, once it gives something. */
async function soon(what, find) {
  for (let i = 0; i < 100; i++) {
    const found = await find();
    if (found) return found;
    await nap();
  }
  throw new Error(`Never came: ${what}`);
}

exports.run = () => use().catch((e) => {
  require("node:fs").writeFileSync(process.env.RUIN_FAILED, `${e.stack}\n\n${vscode.window.activeTextEditor?.document.getText()}`);
  throw e;
});

async function use() {
  const [folder] = vscode.workspace.workspaceFolders;
  const main = vscode.Uri.joinPath(folder.uri, "main.rnx");
  const doc = await vscode.workspace.openTextDocument(main);
  const editor = await vscode.window.showTextDocument(doc);
  const at = (text, more = 0) => doc.positionAt(doc.getText().indexOf(text) + more);
  const run = (name, ...given) => vscode.commands.executeCommand(`vscode.execute${name}`, main, ...given);
  const told = (uri = main) => vscode.languages.getDiagnostics(uri);
  const put = (text) => editor.edit((e) => e.replace(new vscode.Range(0, 0, doc.lineCount, 0), text));
  const type = async (text, position) => {
    if (position) editor.selection = new vscode.Selection(position, position);
    for (const c of text) await vscode.commands.executeCommand("type", { text: c });
  };

  // Mistakes, and mending one
  const [wrong] = await soon("a mistake", () => told().length && told());
  assert.match(wrong.message, /`titel`[^]*did you mean `title`/);
  const fix = await soon("a fix", async () => {
    // VS Code gives up on its own question when more mistakes come.
    const fixes = await run("CodeActionProvider", wrong.range).then(undefined, () => []);
    return fixes.find((f) => f.kind?.value === "quickfix");
  });
  assert.equal(fix.title, "Change it to `title`");
  await vscode.workspace.applyEdit(fix.edit);
  await soon("no mistake", () => !told().length);

  // A component of another file, by its name alone
  const { items } = await run("CompletionItemProvider", at("<p>", 1), "<");
  const panel = items.find((i) => i.label === "Panel");
  assert.equal(panel.additionalTextEdits[0].newText.trim(), "use parts::Panel;");

  // Where it's from, and its new name in both files
  const tag = at("<parts::Panel", 9);
  const [hover] = await run("HoverProvider", tag);
  assert.match(hover.contents[0].value, /fn Panel\(\{ title: String, children \}\)[^]*A box/);
  const [place] = await run("DefinitionProvider", tag);
  assert.match(String(place.uri), /parts\.rnx$/);
  assert.equal((await run("ReferenceProvider", tag)).length, 3);
  const renamed = await run("DocumentRenameProvider", tag, "Frame");
  assert.equal(renamed.entries().length, 2);

  // The tag's end is written, and the cursor is before it
  await type("<b>", at("</p>"));
  await soon("</b>", () => doc.getText().includes("<p>Hi<b></b></p>"));

  // `'` is a letter of the text, and `{` has its end. VS Code tells extensions of a cursor after the `</b>`, which is before it.
  await type("it's {");
  await soon("}", () => doc.getText().includes("<b>it's {}</b>"));

  // Enter between two tags, once VS Code has read the new text
  await soon("lines", async () => {
    await put("pub fn App() {\n    <div></div>\n}\n");
    await nap();
    await type("\n", at("</div>"));
    return doc.getText() === "pub fn App() {\n    <div>\n        \n    </div>\n}\n";
  });

  // One layout
  await put("pub fn App(){\n<div   class='a'><p>Hi</p></div>}\n");
  await soon("the layout", async () => {
    await vscode.commands.executeCommand("editor.action.formatDocument");
    return doc.getText() === 'pub fn App() {\n    <div class="a"><p>Hi</p></div>\n}\n';
  });

  // Comments are the language's they're in
  const comment = async (text, expected) => {
    await soon(expected, async () => {
      await put("pub fn App() {\n    <div\n        id=\"a\"\n    >\n        <p>Hi</p>\n    </div>\n}\n<style>\n    b { color: red }\n</style>\n");
      await nap();
      editor.selection = new vscode.Selection(at(text), at(text));
      await vscode.commands.executeCommand("editor.action.commentLine");
      return doc.lineAt(at(text).line).text.trim() === expected;
    });
  };
  await comment("<p>", "<!-- <p>Hi</p> -->");
  await comment("id=", '// id="a"');
  await comment("b {", "/* b { color: red } */");
  await comment("pub fn", "// pub fn App() {");
}
