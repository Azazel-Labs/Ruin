use super::*;
use crate::rnx::with_room;

const MAIN: &str = "nowhere/ui/main.rnx";
const PARTS: &str = "nowhere/ui/parts.rnx";

/// A server with these files open, by an editor that can do what VS Code can.
fn open(files: &[(&str, &str)]) -> Server {
    let mut server = Server::default();
    let can = r#"{"capabilities":{"textDocument":{"completion":{"completionItem":{"snippetSupport":true}}},
        "workspace":{"didChangeWatchedFiles":{"dynamicRegistration":true}}},"initializationOptions":{"listsAgain":true}}"#;
    let hello = ask(&mut server, "initialize", can);
    assert_eq!(
        hello.at("result").at("serverInfo").at("name").as_str(),
        Some("ruin lsp")
    );
    tell(&mut server, "initialized", "{}");
    let watch = parse(&server.out.pop().unwrap()).unwrap();
    assert_eq!(watch.at("method").as_str(), Some("client/registerCapability"));
    for (file, text) in files {
        let params = format!(
            r#"{{"textDocument":{{"uri":{},"text":{}}}}}"#,
            string(&at(file)),
            string(text)
        );
        tell(&mut server, "textDocument/didOpen", &params);
    }
    server
}

fn at(file: &str) -> String {
    uri(&std::env::temp_dir().join(file))
}

fn tell(server: &mut Server, method: &str, params: &str) {
    server.message(&parse(&format!(r#"{{"method":"{method}","params":{params}}}"#)).unwrap());
}

/// The answer to a request.
fn ask(server: &mut Server, method: &str, params: &str) -> Value {
    with_room(|| server.message(&parse(&format!(r#"{{"id":7,"method":"{method}","params":{params}}}"#)).unwrap()));
    let answer = parse(&server.out.pop().unwrap()).unwrap();
    assert_eq!(answer.at("id").as_f64(), Some(7.0));
    answer
}

/// The same, at a place in the main file, with `more` in what it's asked.
fn ask_at(server: &mut Server, method: &str, (line, character): (u32, u32), more: &str) -> Value {
    let position = format!(r#"{{"line":{line},"character":{character}}}"#);
    let params = format!(
        r#"{{"textDocument":{{"uri":{}}},"position":{position},"range":{{"start":{position},"end":{position}}}{more}}}"#,
        string(&at(MAIN))
    );
    ask(server, &format!("textDocument/{method}"), &params)
        .at("result")
        .clone()
}

/// What's wrong with each file whose mistakes are sent now.
fn looked(server: &mut Server) -> Vec<(String, Vec<String>)> {
    with_room(|| server.look());
    let sent = server.out.drain(..).map(|m| parse(&m).unwrap());
    let told = sent.map(|m| {
        let params = m.at("params");
        let all = params.at("diagnostics").items().iter().map(|d| {
            let start = d.at("range").at("start");
            let number = |key: &str| start.at(key).as_f64().unwrap();
            format!(
                "{}:{} {}",
                number("line"),
                number("character"),
                d.at("message").as_str().unwrap()
            )
        });
        let uri = params.at("uri").as_str().unwrap();
        (uri.rsplit('/').next().unwrap().to_owned(), all.collect())
    });
    told.collect()
}

#[test]
fn mistakes_are_sent_when_they_change_and_taken_back() {
    let good = "pub fn Panel() { <p/> }";
    let mut server = open(&[(MAIN, "mod parts;\npub fn App() { <parts::Panel/> }"), (PARTS, good)]);
    assert_eq!(looked(&mut server), []);
    let change = |server: &mut Server, text: &str| {
        let params = format!(
            r#"{{"textDocument":{{"uri":{}}},"contentChanges":[{{"text":{}}}]}}"#,
            string(&at(PARTS)),
            string(text)
        );
        tell(server, "textDocument/didChange", &params);
    };
    change(&mut server, "pub fn Panel() {\n  <p clas=\"\u{1f6a2}\" titel=\"a\"/> }");
    let wrong = [
        "1:5 `clas` isn't an attribute Ruin knows on `<p>`\ndid you mean `class`?",
        "1:15 `titel` isn't an attribute Ruin knows on `<p>`\ndid you mean `title`?",
    ];
    assert_eq!(
        looked(&mut server),
        [("parts.rnx".into(), wrong.map(str::to_owned).to_vec())]
    );
    // Nothing new
    assert_eq!(looked(&mut server), []);
    change(&mut server, good);
    assert_eq!(looked(&mut server), [("parts.rnx".into(), vec![])]);
}

#[test]
fn a_closed_file_has_no_mistakes() {
    let mut server = open(&[(MAIN, "pub fn App() { <dvi/> }")]);
    assert_eq!(looked(&mut server).len(), 1);
    tell(
        &mut server,
        "textDocument/didClose",
        &format!(r#"{{"textDocument":{{"uri":{}}}}}"#, string(&at(MAIN))),
    );
    assert_eq!(looked(&mut server), [("main.rnx".into(), vec![])]);
}

#[test]
fn an_editor_gets_what_it_asks_for() {
    let main = "mod parts;\npub fn App() {\n  <div><Pan></div>\n}";
    let mut server = open(&[
        (MAIN, main),
        (PARTS, "/// A panel.\npub fn Panel({ title }) { <p>{title}</p> }"),
    ]);
    let s = &mut server;
    let all = ask_at(s, "completion", (2, 11), "");
    let item = all
        .items()
        .iter()
        .find(|i| i.at("label").as_str() == Some("Panel"))
        .unwrap();
    assert_eq!(
        item.at("additionalTextEdits").items()[0].at("newText").as_str(),
        Some("\n\nuse parts::Panel;")
    );
    assert_eq!(item.at("documentation").at("value").as_str(), Some("A panel."));
    // A space in code brings up nothing.
    let space = r#","context":{"triggerCharacter":" "}"#;
    assert_eq!(ask_at(s, "completion", (1, 14), space), Value::Array(vec![]));

    let main = "mod parts;\nuse parts::Panel;\npub fn App() {\n    <Panel title=\"🚢\"/>\n}\n";
    tell(
        s,
        "textDocument/didOpen",
        &format!(
            r#"{{"textDocument":{{"uri":{},"text":{}}}}}"#,
            string(&at(MAIN)),
            string(main)
        ),
    );
    let hover = ask_at(s, "hover", (3, 7), "");
    assert_eq!(
        hover.at("contents").at("value").as_str(),
        Some("```rnx\nfn Panel({ title })\n```\n\nA panel.")
    );
    let places = ask_at(s, "definition", (3, 7), "");
    assert_eq!(places.items()[0].at("uri").as_str(), Some(&*at(PARTS)));
    assert_eq!(places.items()[0].at("range").at("start").at("line").as_f64(), Some(1.0));
    let count = |v: Value| v.items().len();
    assert_eq!(
        count(ask_at(
            s,
            "references",
            (3, 7),
            r#","context":{"includeDeclaration":true}"#
        )),
        3
    );
    assert_eq!(
        count(ask_at(
            s,
            "references",
            (3, 7),
            r#","context":{"includeDeclaration":false}"#
        )),
        2
    );
    assert_eq!(count(ask_at(s, "documentHighlight", (3, 7), "")), 2);
    assert_eq!(count(ask_at(s, "documentSymbol", (0, 0), "")), 2);
    // Only the line that changes, so the cursor elsewhere stays.
    let laid = ask_at(s, "formatting", (0, 0), "");
    assert_eq!(laid.items().len(), 1);
    assert_eq!(laid.items()[0].at("range").at("start").at("line").as_f64(), Some(3.0));
    assert_eq!(
        laid.items()[0].at("newText").as_str(),
        Some("    <Panel title=\"🚢\" />\n")
    );
    let renamed = ask_at(s, "rename", (3, 7), r#","newName":"Box""#);
    assert_eq!(renamed.at("changes").at(&at(MAIN)).items().len(), 2);
    assert_eq!(renamed.at("changes").at(&at(PARTS)).items().len(), 1);
    assert!(ask_at(s, "signatureHelp", (3, 7), "").is_null());
}

#[test]
fn what_it_cannot_do_it_says() {
    let mut server = open(&[(MAIN, "pub fn App() { <p/> }")]);
    let code = |answer: Value| answer.at("error").at("code").as_f64().map(|n| n as i32);
    assert_eq!(code(ask(&mut server, "workspace/symbol", "{}")), Some(NO_SUCH_METHOD));
    let params = format!(
        r#"{{"textDocument":{{"uri":{}}},"position":{{"line":0,"character":17}},"newName":"b"}}"#,
        string(&at(MAIN))
    );
    let refused = ask(&mut server, "textDocument/rename", &params);
    assert_eq!(
        refused.at("error").at("message").as_str(),
        Some("`p` is a name that HTML or CSS has")
    );
    assert_eq!(code(refused), Some(FAILED));
    let unsaved = ask(
        &mut server,
        "textDocument/hover",
        r#"{"textDocument":{"uri":"untitled:Untitled-1"}}"#,
    );
    assert_eq!(unsaved.get("result"), Some(&Value::Null));
}

#[test]
fn a_run_reads_messages_and_answers_until_it_is_told_to_end() {
    let message = |body: &str| format!("Content-Length: {}\r\n\r\n{body}", body.len());
    let input = [
        message(r#"{"id":1,"method":"initialize","params":{}}"#),
        message(r#"{"id":"b","method":"textDocument/hover","params":{}}"#),
        message(r#"{"method":"$/cancelRequest","params":{"id":"b"}}"#),
        message(r#"{"id":3,"method":"shutdown"}"#),
        message(r#"{"method":"exit"}"#),
        message(r#"{"id":4,"method":"shutdown"}"#),
    ]
    .concat();
    let (send, messages) = channel();
    let mut input = input.as_bytes();
    while let Some(message) = read(&mut input) {
        send.send(message).unwrap();
    }
    let (mut server, mut output) = (Server::default(), vec![]);
    server.serve(&messages, &mut output).unwrap();
    let mut output = &output[..];
    let answers: Vec<Value> = std::iter::from_fn(|| read(&mut output)).collect();
    assert_eq!(answers.len(), 3);
    assert_eq!(answers[1].at("error").at("code").as_f64(), Some(f64::from(CANCELLED)));
    assert_eq!(answers[2].get("result"), Some(&Value::Null));
    assert!(server.is_done);
}

#[test]
fn an_editor_without_snippets_gets_text() {
    assert_eq!(plain("onclick={|${1:e}| $2}$0"), "onclick={|e| }");
    assert_eq!(plain("a"), "a");
}

#[test]
fn a_new_layout_changes_only_the_lines_that_are_different() {
    for (old, new, expected) in [
        ("a\nb\nc\n", "a\nB\nc\n", Some((2..4, "B\n"))),
        ("a\nb", "a\nb\n", Some((2..3, "b\n"))),
        ("a\na\n", "a\na\na\n", Some((4..4, "a\n"))),
        ("a\n", "a\n", None),
    ] {
        let found = changed(old, new);
        assert_eq!(found.first().map(|e| (e.span.clone(), &*e.text)), expected, "{old:?}");
    }
}
