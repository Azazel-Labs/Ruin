use super::{Grammars, Highlighter, State};

fn grammars(files: &[&str]) -> Grammars {
    let mut all = Grammars::default();
    for file in files {
        all.add(file).unwrap();
    }
    all
}

/// Each line's pieces, each with its scopes after the language's own.
fn pieces(h: &mut Highlighter, text: &str) -> Vec<String> {
    let mut state: Option<State> = None;
    let mut all = Vec::new();
    for line in text.lines() {
        let (tokens, next) = h.line(line, state.as_ref());
        let mut start = 0;
        for token in tokens {
            all.push(format!(
                "{}:{}",
                &line[start..token.end],
                h.scopes(token.scopes)[1..].join(" ")
            ));
            start = token.end;
        }
        assert_eq!(start, line.len());
        state = Some(next);
    }
    all
}

#[test]
fn colors_strings_and_what_is_in_them() {
    let g = grammars(&[
        r##"{"scopeName": "source.a", "patterns": [{"include": "#text"}, {"include": "#word"}],
        "repository": {
            "text": {"begin": "\"", "end": "\"", "name": "string", "contentName": "inside",
                "beginCaptures": {"0": {"name": "open"}}, "endCaptures": {"0": {"name": "close"}},
                "patterns": [{"match": "\\\\.", "name": "escape"}]},
            "word": {"match": "(let)\\s+(\\w+)", "name": "all.$1", "captures": {"1": {"name": "keyword"},
                "2": {"patterns": [{"match": "[A-Z]", "name": "capital"}]}}}
        }}"##,
    ]);
    let mut h = g.highlighter("source.a").unwrap();
    assert!(h.problems().is_empty());
    assert_eq!(
        pieces(&mut h, "let aB \"x\\\"y\nz\" w"),
        [
            "let:all.let keyword",
            " a:all.let",
            "B:all.let capital",
            " :",
            "\":string open",
            "x:string inside",
            "\\\":string inside escape",
            "y:string inside",
            "z:string inside",
            "\":string close",
            " w:",
        ]
    );
}

#[test]
fn ends_with_what_it_began_with() {
    let g = grammars(&[r#"{"scopeName": "source.a", "patterns": [
        {"begin": "<<(\\w+|\\*)", "end": "^\\1$", "name": "here"}]}"#]);
    let mut h = g.highlighter("source.a").unwrap();
    assert_eq!(
        pieces(&mut h, "<<END\nEN\nEND\nx"),
        ["<<END:here", "EN:here", "END:here", "x:"]
    );
    assert_eq!(
        pieces(&mut h, "<<*\nEND\n*\nx"),
        ["<<*:here", "END:here", "*:here", "x:"]
    );
}

#[test]
fn goes_on_while_lines_match() {
    let g = grammars(&[r#"{"scopeName": "source.a", "patterns": [
        {"begin": "^> ", "while": "^(>) ", "name": "quote", "whileCaptures": {"1": {"name": "mark"}},
         "patterns": [{"begin": "\\*", "end": "\\*", "name": "strong"}]}]}"#]);
    let mut h = g.highlighter("source.a").unwrap();
    assert_eq!(
        pieces(&mut h, "> a *b\n> c* d\ne"),
        [
            "> a :quote",
            "*b:quote strong",
            ">:quote mark",
            " :quote",
            "c*:quote strong",
            " d:quote",
            "e:"
        ]
    );
}

#[test]
fn includes_other_grammars_and_leaves_out_missing_ones() {
    let g = grammars(&[
        r##"{"scopeName": "text.a", "patterns": [
            {"begin": "\\{b", "end": "\\}", "name": "b", "patterns": [{"include": "source.b"}]},
            {"begin": "\\{c", "end": "\\}", "name": "c", "patterns": [{"include": "source.c"}]},
            {"match": "one", "name": "a-one"}]}"##,
        r##"{"scopeName": "source.b", "patterns": [{"match": "one", "name": "b-one"}, {"include": "#base"}],
            "repository": {"base": {"begin": "\\(", "end": "\\)", "name": "base", "patterns": [{"include": "$base"}]}}}"##,
    ]);
    let mut h = g.highlighter("text.a").unwrap();
    assert_eq!(
        pieces(&mut h, "one{b one(one)}{c one}"),
        [
            "one:a-one",
            "{b :b",
            "one:b b-one",
            "(:b base",
            "one:b base a-one",
            "):b base",
            "}:b",
            "{c :",
            "one:a-one",
            "}:"
        ]
    );
}

#[test]
fn puts_rules_into_other_grammars() {
    let mut g = grammars(&[
        r##"{"scopeName": "text.a", "patterns": [{"match": "x+", "name": "x"}, {"match": "#.*", "name": "comment"}]}"##,
        r#"{"scopeName": "b.injection", "injectionSelector": "L:text.a -comment", "patterns": [{"match": "xy", "name": "xy"}]}"#,
    ]);
    g.inject("b.injection", "text");
    let mut h = g.highlighter("text.a").unwrap();
    assert_eq!(
        pieces(&mut h, "xy xxy #xy"),
        ["xy:xy", " :", "xx:x", "y :", "#xy:comment"]
    );
}

#[test]
fn an_edit_that_leaves_the_same_state_is_known() {
    let g = grammars(&[r#"{"scopeName": "source.a", "patterns": [{"begin": "\\(", "end": "\\)", "name": "p"}]}"#]);
    let mut h = g.highlighter("source.a").unwrap();
    let (_, open) = h.line("(", None);
    let (_, also) = h.line("  ( a", None);
    let (_, shut) = h.line("()", None);
    assert!(open == also);
    assert!(open != shut);
}

#[test]
fn rules_that_take_nothing_do_not_hang() {
    let g = grammars(&[r##"{"scopeName": "source.a", "patterns": [{"include": "#a"}],
        "repository": {"a": {"begin": "(?=x)", "end": "(?=x)", "name": "a", "patterns": [{"include": "#a"}]}}}"##]);
    let mut h = g.highlighter("source.a").unwrap();
    assert_eq!(pieces(&mut h, "axx"), ["a:", "xx:a"]);
}
