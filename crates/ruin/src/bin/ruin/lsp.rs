//! `ruin lsp`: answers an editor about `.rnx` files with `ruin::rnx::editor`, in the Language Server Protocol, over its input
//! and output.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use ruin::dom::json::{Value, parse, string};
use ruin::rnx::editor::{Action, Call, Completion, Edit, Editor, Level, Place, Sort, Symbol, Trouble};

use crate::rnx::is_one;
use place::{Lines, path, units, uri};

mod place;
#[cfg(test)]
mod tests;

/// How long nothing has to be typed before the mistakes are looked for.
const PAUSE: Duration = Duration::from_millis(150);

/// Something the protocol has a number for, and what to say of it.
type Refused = (i32, String);

const NO_SUCH_METHOD: i32 = -32601;
const BROKEN: i32 = -32603;
const FAILED: i32 = -32803;
const CANCELLED: i32 = -32800;

pub(crate) fn run() -> Result<ExitCode, String> {
    let (send, messages) = channel();
    // This thread ends with the program: what it waits for may never come.
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        while let Some(message) = read(&mut input) {
            if send.send(message).is_err() {
                return;
            }
        }
    });
    let mut server = Server::default();
    let told = server.serve(&messages, &mut std::io::stdout().lock());
    told.map_err(|e| format!("can't write to the editor: {e}"))?;
    Ok(if server.is_done {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

/// The next message: a few headers, an empty line, and as many bytes as `Content-Length` says.
fn read(input: &mut impl BufRead) -> Option<Value> {
    loop {
        let mut length = None;
        loop {
            let mut line = String::new();
            if input.read_line(&mut line).ok()? == 0 {
                return None;
            }
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            let (name, value) = line.split_once(':').unwrap_or_default();
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse::<u64>().ok();
            }
        }
        let Some(length) = length else { continue };
        let mut body = vec![];
        input.take(length).read_to_end(&mut body).ok()?;
        match parse(&String::from_utf8_lossy(&body)) {
            Ok(message) => return Some(message),
            Err(e) => eprintln!("ruin lsp: a message that isn't JSON: {e}"),
        }
    }
}

/// What it knows of the editor, and what's to be sent to it.
#[derive(Default)]
struct Server {
    editor: Editor,
    /// The files that are open, as the editor names them.
    open: HashMap<PathBuf, String>,
    /// The mistakes each file had, as they were sent.
    told: HashMap<PathBuf, String>,
    /// Something changed since the mistakes were looked for.
    is_old: bool,
    takes_snippets: bool,
    /// A completion can have the list come up again, as VS Code's command does.
    lists_again: bool,
    watches: bool,
    is_done: bool,
    out: Vec<String>,
}

impl Server {
    fn serve(&mut self, messages: &Receiver<Value>, output: &mut impl Write) -> std::io::Result<()> {
        loop {
            let first = if self.is_old {
                messages.recv_timeout(PAUSE)
            } else {
                messages.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            match first {
                Ok(message) => {
                    // What came with it may take it back.
                    let batch: Vec<Value> = [message].into_iter().chain(messages.try_iter()).collect();
                    let is_cancel = |m: &&Value| m.at("method").as_str() == Some("$/cancelRequest");
                    let cancelled: HashSet<String> = batch
                        .iter()
                        .filter(is_cancel)
                        .filter_map(|m| id(m.at("params")))
                        .collect();
                    for message in &batch {
                        if message.at("method").as_str() == Some("exit") {
                            return Ok(());
                        }
                        match id(message).filter(|id| cancelled.contains(id) && message.get("method").is_some()) {
                            Some(id) => self.refuse(&id, &(CANCELLED, "cancelled".into())),
                            None => self.message(message),
                        }
                        self.send(output)?;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.is_old = false;
                    self.guarded(Server::look);
                    self.send(output)?;
                }
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
    }

    fn send(&mut self, output: &mut impl Write) -> std::io::Result<()> {
        for body in self.out.drain(..) {
            write!(output, "Content-Length: {}\r\n\r\n{body}", body.len())?;
        }
        output.flush()
    }

    /// Runs `ask`. A mistake of ours in it is one answer missing, and not the end of all of them.
    fn guarded<T>(&mut self, ask: impl FnOnce(&mut Server) -> T) -> Option<T> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ask(self))).ok()
    }

    fn message(&mut self, message: &Value) {
        let (Some(method), params) = (message.at("method").as_str(), message.at("params")) else {
            return;
        };
        let Some(id) = id(message) else {
            self.guarded(|server| server.told(method, params));
            return;
        };
        let broke = || Err((BROKEN, format!("Ruin's own mistake, in `{method}`")));
        match self
            .guarded(|server| server.asked(method, params))
            .unwrap_or_else(broke)
        {
            Ok(result) => self
                .out
                .push(format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)),
            Err(refused) => self.refuse(&id, &refused),
        }
    }

    fn refuse(&mut self, id: &str, (code, why): &Refused) {
        let why = string(why);
        self.out.push(format!(
            r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":{code},"message":{why}}}}}"#
        ));
    }

    /// Something happened, which needs no answer.
    fn told(&mut self, method: &str, params: &Value) {
        let document = params.at("textDocument");
        let named = document.at("uri").as_str().unwrap_or_default();
        match method {
            "initialized" if self.watches => {
                let watched = r#"{"watchers":[{"globPattern":"**/*.{rnx,css,html}"}]}"#;
                let registered = format!(
                    r#"[{{"id":"files","method":"workspace/didChangeWatchedFiles","registerOptions":{watched}}}]"#
                );
                self.out.push(format!(
                    r#"{{"jsonrpc":"2.0","id":"watch","method":"client/registerCapability","params":{{"registrations":{registered}}}}}"#
                ));
            }
            "textDocument/didOpen" | "textDocument/didChange" => {
                let change = params.at("contentChanges").items().last();
                let text = change.unwrap_or(document).at("text").as_str();
                let (Some(path), Some(text)) = (path(named), text) else {
                    return;
                };
                self.editor.set(&path, text.to_owned());
                self.open.insert(path, named.to_owned());
                self.is_old = true;
            }
            "textDocument/didClose" => {
                let Some(path) = path(named) else { return };
                self.editor.close(&path);
                self.open.remove(&path);
                self.is_old = true;
            }
            "workspace/didChangeWatchedFiles" | "textDocument/didSave" => self.is_old = true,
            _ => {}
        }
    }

    /// Looks for the mistakes in the files that are open and those beside them, and sends what's different from before.
    fn look(&mut self) {
        let mut found: HashMap<PathBuf, Vec<Trouble>> = HashMap::new();
        let mut open: Vec<&PathBuf> = self.open.keys().filter(|p| is_one(p)).collect();
        open.sort();
        for path in open {
            if !found.contains_key(path) {
                found.extend(self.editor.problems(path));
            }
        }
        let gone: Vec<_> = self.told.keys().filter(|p| !found.contains_key(*p)).cloned().collect();
        found.extend(gone.into_iter().map(|p| (p, vec![])));
        let mut found: Vec<_> = found.into_iter().collect();
        found.sort_by(|(a, _), (b, _)| a.cmp(b));
        for (path, all) in found {
            let text = self.editor.text(&path).unwrap_or_default();
            let lines = Lines::new(&text);
            let all = list(&all, |t| trouble(t, &lines));
            let before = self.told.get(&path).map_or("[]", String::as_str);
            if all != before {
                let named = string(&self.named(&path));
                self.out.push(format!(
                    r#"{{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{{"uri":{named},"diagnostics":{all}}}}}"#
                ));
            }
            if all == "[]" {
                self.told.remove(&path);
            } else {
                self.told.insert(path, all);
            }
        }
    }

    fn named(&self, path: &Path) -> String {
        self.open.get(path).cloned().unwrap_or_else(|| uri(path))
    }

    /// The answer to `method`, as JSON.
    fn asked(&mut self, method: &str, params: &Value) -> Result<String, Refused> {
        match method {
            "initialize" => return Ok(self.hello(params)),
            "shutdown" => {
                self.is_done = true;
                return Ok("null".into());
            }
            _ => {}
        }
        let file = path(params.at("textDocument").at("uri").as_str().unwrap_or_default());
        let text = file.as_ref().filter(|p| is_one(p)).and_then(|p| self.editor.text(p));
        let (Some(file), Some(text)) = (file, text) else {
            let is_ours = method.starts_with("textDocument/") || method == "ruin/closeTag";
            let why = (NO_SUCH_METHOD, format!("`ruin lsp` has no `{method}`"));
            return if is_ours { Ok("null".into()) } else { Err(why) };
        };
        let (file, lines) = (&*file, Lines::new(&text));
        let at = lines.byte(params.at("position"));
        let editor = &self.editor;
        let or_null = |found: Option<String>| found.unwrap_or_else(|| "null".into());
        Ok(match method {
            "textDocument/completion" => {
                let typed = params.at("context").at("triggerCharacter").as_str();
                self.completions(&editor.complete(file, at), &lines, typed)
            }
            "textDocument/hover" => or_null(editor.hover(file, at).map(|hover| {
                let (text, range) = (markdown(&hover.text), lines.range(&hover.span));
                format!(r#"{{"contents":{text},"range":{range}}}"#)
            })),
            "textDocument/definition" => self.places(&editor.declared(file, at)),
            "textDocument/references" => {
                let mut all = editor.uses(file, at);
                if params.at("context").at("includeDeclaration").as_bool() == Some(false) {
                    let declared = editor.declared(file, at);
                    all.retain(|place| !declared.contains(place));
                }
                self.places(&all)
            }
            "textDocument/documentHighlight" => {
                let all = editor.uses(file, at).into_iter().filter(|p| p.path == file);
                list(&all.collect::<Vec<_>>(), |p| {
                    format!(r#"{{"range":{}}}"#, lines.range(&p.span))
                })
            }
            "textDocument/prepareRename" => lines.range(&editor.can_rename(file, at).map_err(|why| (FAILED, why))?),
            "textDocument/rename" => {
                let name = params.at("newName").as_str().unwrap_or_default();
                self.edits(&editor.rename(file, at, name).map_err(|why| (FAILED, why))?)
            }
            "textDocument/documentSymbol" => list(&editor.symbols(file), |s| symbol(s, &lines)),
            "textDocument/signatureHelp" => or_null(editor.call(file, at).as_ref().map(signature)),
            "textDocument/linkedEditingRange" => or_null(editor.tag_pair(file, at).map(|(open, close)| {
                let ranges = list(&[open, close], |span| lines.range(span));
                // What a tag's name has, so that it ends where another character comes.
                format!(r#"{{"ranges":{ranges},"wordPattern":"[\\w:-]*"}}"#)
            })),
            "textDocument/codeAction" => {
                let all = editor.actions(file, &lines.bytes(params.at("range")));
                list(&all, |a| self.action(a, &lines))
            }
            "textDocument/formatting" => {
                let name = file.to_string_lossy();
                // One that can't be read has its mistake shown already.
                let new = ruin::rnx::format(&name, &text, ruin::rnx::WIDTH).ok();
                or_null(new.map(|new| list(&changed(&text, &new), |e| edit(e, &lines))))
            }
            "ruin/closeTag" => or_null(editor.close_tag(file, at).map(|tag| string(&tag))),
            _ => return Err((NO_SUCH_METHOD, format!("`ruin lsp` has no `{method}`"))),
        })
    }

    fn hello(&mut self, params: &Value) -> String {
        let can = params.at("capabilities");
        let item = can.at("textDocument").at("completion").at("completionItem");
        let is = |value: &Value| value.as_bool() == Some(true);
        self.takes_snippets = is(item.at("snippetSupport"));
        self.lists_again = is(params.at("initializationOptions").at("listsAgain"));
        self.watches = is(can
            .at("workspace")
            .at("didChangeWatchedFiles")
            .at("dynamicRegistration"));
        let version = string(env!("CARGO_PKG_VERSION"));
        let can = r#"{
            "textDocumentSync": {"openClose": true, "change": 1, "save": true},
            "completionProvider": {"triggerCharacters": ["<", "/", ".", ":", "\"", "'", "=", " ", "-"]},
            "hoverProvider": true,
            "definitionProvider": true,
            "referencesProvider": true,
            "documentHighlightProvider": true,
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
            "renameProvider": {"prepareProvider": true},
            "signatureHelpProvider": {"triggerCharacters": ["(", ","]},
            "linkedEditingRangeProvider": true,
            "codeActionProvider": {"codeActionKinds": ["quickfix"]}
        }"#;
        // One message is one line, for who reads a log of them.
        let can: String = can.lines().map(str::trim).collect();
        format!(r#"{{"capabilities":{can},"serverInfo":{{"name":"ruin lsp","version":{version}}}}}"#)
    }

    fn completions(&self, all: &[Completion], lines: &Lines<'_>, typed: Option<&str>) -> String {
        // In code, a list after every space and `-` is in the way of who types. In tags and CSS that's where something comes next.
        let is_code = |c: &Completion| matches!(c.sort, Sort::Keyword | Sort::Variable | Sort::Function);
        if typed.is_some_and(|c| !matches!(c, "." | ":" | "<")) && all.iter().any(is_code) {
            return "[]".into();
        }
        let mut number = 0;
        list(all, |c| {
            number += 1;
            self.completion(c, number, lines)
        })
    }

    fn completion(&self, c: &Completion, number: usize, lines: &Lines<'_>) -> String {
        let kind = match c.sort {
            Sort::Component => 7,
            Sort::Element | Sort::Property => 10,
            Sort::Event => 23,
            Sort::Function => 3,
            Sort::Method => 2,
            Sort::Field => 5,
            Sort::Variable => 6,
            Sort::Constant => 21,
            Sort::Type => 8,
            Sort::Module => 9,
            Sort::Keyword => 14,
            Sort::Value | Sort::Class => 12,
            Sort::Color => 16,
        };
        let insert = if self.takes_snippets {
            c.insert.clone()
        } else {
            plain(&c.insert)
        };
        let new = Edit {
            span: c.replace.clone(),
            text: insert,
        };
        let (label, order) = (string(&c.label), format!("{}{number:05}", c.order));
        let format = if self.takes_snippets { 2 } else { 1 };
        let mut out = format!(
            r#"{{"label":{label},"kind":{kind},"sortText":"{order}","insertTextFormat":{format},"textEdit":{}"#,
            edit(&new, lines)
        );
        if !c.detail.is_empty() {
            out += &format!(r#","detail":{}"#, string(&c.detail));
        }
        if !c.about.is_empty() {
            out += &format!(r#","documentation":{}"#, markdown(&c.about));
        }
        if let Some(also) = &c.also {
            out += &format!(r#","additionalTextEdits":[{}]"#, edit(also, lines));
        }
        if c.again && self.lists_again {
            out += r#","command":{"title":"","command":"editor.action.triggerSuggest"}"#;
        }
        out + "}"
    }

    fn places(&self, all: &[Place]) -> String {
        list(all, |place| {
            let text = self.editor.text(&place.path).unwrap_or_default();
            let (named, range) = (string(&self.named(&place.path)), Lines::new(&text).range(&place.span));
            format!(r#"{{"uri":{named},"range":{range}}}"#)
        })
    }

    /// A `WorkspaceEdit`.
    fn edits(&self, all: &[(PathBuf, Edit)]) -> String {
        let mut files: Vec<&PathBuf> = all.iter().map(|(path, _)| path).collect();
        files.sort();
        files.dedup();
        let changes = files.into_iter().map(|file| {
            let text = self.editor.text(file).unwrap_or_default();
            let lines = Lines::new(&text);
            let of: Vec<&Edit> = all.iter().filter(|(path, _)| path == file).map(|(_, e)| e).collect();
            format!("{}:{}", string(&self.named(file)), list(&of, |e| edit(e, &lines)))
        });
        format!(r#"{{"changes":{{{}}}}}"#, changes.collect::<Vec<_>>().join(","))
    }

    fn action(&self, action: &Action, lines: &Lines<'_>) -> String {
        let (title, mends, edits) = (
            string(&action.title),
            trouble(&action.mends, lines),
            self.edits(&action.edits),
        );
        format!(r#"{{"title":{title},"kind":"quickfix","diagnostics":[{mends}],"isPreferred":true,"edit":{edits}}}"#)
    }
}

/// The `id` of a message, as it's written: a number or a text.
fn id(message: &Value) -> Option<String> {
    match message.at("id") {
        Value::Number(n) => Some(format!("{n}")),
        Value::String(s) => Some(string(s)),
        _ => None,
    }
}

fn list<T>(all: &[T], write: impl FnMut(&T) -> String) -> String {
    format!("[{}]", all.iter().map(write).collect::<Vec<_>>().join(","))
}

fn markdown(text: &str) -> String {
    format!(r#"{{"kind":"markdown","value":{}}}"#, string(text))
}

fn edit(edit: &Edit, lines: &Lines<'_>) -> String {
    format!(
        r#"{{"range":{},"newText":{}}}"#,
        lines.range(&edit.span),
        string(&edit.text)
    )
}

fn trouble(trouble: &Trouble, lines: &Lines<'_>) -> String {
    // What nothing uses is shown faint, and isn't in the list of mistakes.
    let (severity, tags) = match trouble.level {
        Level::Error => (1, ""),
        Level::Warning => (2, ""),
        Level::Unused => (4, r#","tags":[1]"#),
    };
    let message = match &trouble.help {
        Some(help) => format!("{}\n{help}", trouble.message),
        None => trouble.message.clone(),
    };
    let (range, code, message) = (lines.range(&trouble.span), string(trouble.code), string(&message));
    format!(r#"{{"range":{range},"severity":{severity},"code":{code},"source":"ruin","message":{message}{tags}}}"#)
}

fn symbol(symbol: &Symbol, lines: &Lines<'_>) -> String {
    let kind = match symbol.sort {
        Sort::Component => 5,
        Sort::Module => 2,
        Sort::Type => 11,
        Sort::Constant => 14,
        _ => 12,
    };
    let (name, range, at) = (string(&symbol.name), lines.range(&symbol.all), lines.range(&symbol.at));
    format!(r#"{{"name":{name},"kind":{kind},"range":{range},"selectionRange":{at}}}"#)
}

/// A `SignatureHelp`.
fn signature(call: &Call) -> String {
    let arguments = list(&call.arguments, |a| {
        format!(
            r#"{{"label":[{},{}]}}"#,
            units(&call.label[..a.start]),
            units(&call.label[..a.end])
        )
    });
    let (label, about, active) = (string(&call.label), markdown(&call.about), call.active);
    let signature = format!(r#"{{"label":{label},"documentation":{about},"parameters":{arguments}}}"#);
    format!(r#"{{"signatures":[{signature}],"activeSignature":0,"activeParameter":{active}}}"#)
}

/// A snippet for an editor that has none: the names in `${1:name}`, and nothing for `$1`.
fn plain(snippet: &str) -> String {
    let mut text = String::new();
    let mut rest = snippet;
    while let Some(i) = rest.find('$') {
        text += &rest[..i];
        rest = &rest[i + 1..];
        if let Some((inside, after)) = rest.strip_prefix('{').and_then(|r| r.split_once('}')) {
            text += inside.split_once(':').map_or("", |(_, name)| name);
            rest = after;
        } else {
            rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        }
    }
    text + rest
}

/// What makes `new` of `old`: the lines between those at the start and the end that stay, so that the cursor does too.
fn changed(old: &str, new: &str) -> Vec<Edit> {
    if old == new {
        return vec![];
    }
    let same = |a: &str, b: &str| -> usize {
        let lines = a.split_inclusive('\n').zip(b.split_inclusive('\n'));
        lines
            .take_while(|(a, b)| a == b && a.ends_with('\n'))
            .map(|(a, _)| a.len())
            .sum()
    };
    let start = same(old, new);
    let (rest, other) = (&old[start..], &new[start..]);
    let after = rest.split_inclusive('\n').rev().zip(other.split_inclusive('\n').rev());
    let end: usize = after.take_while(|(a, b)| a == b).map(|(a, _)| a.len()).sum();
    vec![Edit {
        span: start..old.len() - end,
        text: other[..other.len() - end].to_owned(),
    }]
}
