//! Many of these are VS Code's own tests of its snippets, under the MIT license: Copyright (c) Microsoft Corporation.

use super::Putting;
use crate::code::{Command, Editor, Extensions, Place, Selection, Tabs};

const FOO: &str = "function foo() {\n    console.log(a);\n}";

fn select(editor: &mut Editor, all: &[[usize; 4]]) {
    let place = |line: usize, column: usize| Place::new(line - 1, column - 1);
    let selections = all.iter().map(|&[a, b, c, d]| Selection::new(place(a, b), place(c, d)));
    editor.set_selections(selections.collect::<Vec<_>>());
}

fn open(text: &str, all: &[[usize; 4]]) -> Editor {
    let mut editor = Editor::new(text);
    select(&mut editor, all);
    editor
}

/// VS Code's test of two cursors.
fn two() -> Editor {
    open(FOO, &[[1, 1, 1, 1], [2, 5, 2, 5]])
}

fn empty() -> Editor {
    open("", &[[1, 1, 1, 1]])
}

fn tabbed(text: &str, all: &[[usize; 4]]) -> Editor {
    let mut editor = open(text, all);
    editor.set_tabs(Tabs {
        spaces: false,
        ..editor.tabs()
    });
    editor
}

#[track_caller]
fn at(editor: &Editor, expected: &[[usize; 4]]) {
    let selection = |s: &Selection| [s.anchor.line + 1, s.anchor.at + 1, s.caret.line + 1, s.caret.at + 1];
    let found: Vec<[usize; 4]> = editor.selections().iter().map(selection).collect();
    assert_eq!(found, expected, "in {:?}", editor.text().to_string());
}

#[track_caller]
fn has(editor: &Editor, expected: &str) {
    assert_eq!(editor.text().to_string(), expected);
}

fn next(editor: &mut Editor) {
    editor.run(Command::NextSnippetPlaceholder);
}

fn back(editor: &mut Editor) {
    editor.run(Command::PreviousSnippetPlaceholder);
}

fn unindented(editor: &mut Editor, snippet: &str) {
    let putting = Putting {
        indents: false,
        ..Putting::default()
    };
    editor.put_snippet(snippet, putting);
    editor.settle();
}

#[test]
fn a_snippet_goes_in_at_each_cursor() {
    let mut e = two();
    e.insert_snippet("foo${1:bar}foo$0");
    has(&e, "foobarfoofunction foo() {\n    foobarfooconsole.log(a);\n}");
    at(&e, &[[1, 4, 1, 7], [2, 8, 2, 11]]);
    assert_eq!((e.is_in_snippet(), e.snippet_goes()), (true, (true, false)));
    next(&mut e);
    at(&e, &[[1, 10, 1, 10], [2, 14, 2, 14]]);
    assert_eq!((e.is_in_snippet(), e.snippet_goes()), (false, (false, false)));

    let mut e = open(FOO, &[[2, 5, 2, 5], [1, 1, 1, 1]]);
    e.insert_snippet("${1:bar}$0");
    has(&e, "barfunction foo() {\n    barconsole.log(a);\n}");
    at(&e, &[[2, 5, 2, 8], [1, 1, 1, 4]]);

    let mut e = two();
    e.insert_snippet("${1:abc}foo${1:abc}$0");
    at(&e, &[[1, 1, 1, 4], [1, 7, 1, 10], [2, 5, 2, 8], [2, 11, 2, 14]]);
    next(&mut e);
    at(&e, &[[1, 10, 1, 10], [2, 14, 2, 14]]);

    let mut e = two();
    e.insert_snippet("foobar");
    has(&e, "foobarfunction foo() {\n    foobarconsole.log(a);\n}");
    at(&e, &[[1, 7, 1, 7], [2, 11, 2, 11]]);
    assert!(!e.is_in_snippet());
}

#[test]
fn what_is_selected_gives_way() {
    for (snippet, text, first, second) in [
        ("x$0", "x_bar_x", [1, 2, 1, 2], [1, 8, 1, 8]),
        ("LONGER$0", "LONGER_bar_LONGER", [1, 7, 1, 7], [1, 18, 1, 18]),
    ] {
        let mut e = open("foo_bar_foo", &[[1, 1, 1, 4], [1, 9, 1, 12]]);
        e.insert_snippet(snippet);
        has(&e, text);
        at(&e, &[first, second]);
    }
}

#[test]
fn what_is_before_the_caret_goes_where_it_is_the_same() {
    let of = |text: &str, all: &[[usize; 4]], before: usize, after: usize| {
        let mut e = open(text, all);
        let putting = Putting {
            before,
            after,
            ..Putting::default()
        };
        e.put_snippet("far", putting);
        e.text().to_string()
    };
    assert_eq!(of("console.log", &[[1, 9, 1, 12]], 3, 0), "console.far");
    assert_eq!(of("console.log", &[[1, 12, 1, 12]], 99, 0), "far");
    assert_eq!(of("console.log", &[[1, 9, 1, 9]], 0, 3), "console.far");
    // The second cursor has other text before it, and the same text after it.
    assert_eq!(of("fo(a)\nba(a)", &[[1, 3, 1, 3], [2, 3, 2, 3]], 2, 3), "far\nbafar");
    assert_eq!(of("fo(a)\nfo(b)", &[[1, 3, 1, 3], [2, 3, 2, 3]], 2, 3), "far\nfar(b)");
}

#[test]
fn its_lines_are_indented_as_the_one_it_is_on() {
    let mut e = two();
    e.insert_snippet("foo\n\t${1:bar}\n$0");
    has(
        &e,
        "foo\n    bar\nfunction foo() {\n    foo\n        bar\n    console.log(a);\n}",
    );
    at(&e, &[[2, 5, 2, 8], [5, 9, 5, 12]]);
    next(&mut e);
    at(&e, &[[3, 1, 3, 1], [6, 5, 6, 5]]);

    let mut e = open(FOO, &[[2, 5, 2, 5]]);
    unindented(&mut e, "abc\n    foo\n        bar\n$0");
    has(
        &e,
        "function foo() {\n    abc\n    foo\n        bar\nconsole.log(a);\n}",
    );

    // Only whole indentation is written anew, and what's picked from stays as it is.
    let of = |column: usize, snippet: &str| {
        let mut e = open(FOO, &[[2, column, 2, column]]);
        e.insert_snippet(snippet);
        let text = e.text().to_string();
        text[17 + column - 1..].split("console").next().unwrap().to_owned()
    };
    assert_eq!(of(5, "foo\r\tbar"), "foo\n        bar");
    assert_eq!(of(3, "foo\r\tbar"), "foo\n    bar  ");
    assert_eq!(of(5, "foo\r\tbar\nfoo"), "foo\n        bar\n    foo");
    assert_eq!(of(5, "a\nb${1|foo,\nbar|}"), "a\n    bfoo");

    for (snippet, text) in [
        ("\tHello\n\tNew", "    Hello\n    New"),
        ("\tHello\n\tNew\n${1:\tmore}", "    Hello\n    New\n    more"),
    ] {
        let mut e = empty();
        e.insert_snippet(snippet);
        has(&e, text);
    }
}

#[test]
fn indentation_that_was_put_in_by_itself_counts() {
    let mut e = empty();
    e.run(Command::Tab);
    e.insert_snippet("\nfoo");
    at(&e, &[[2, 8, 2, 8]]);
    let snippet = "\naProperty: aClass<${2:boolean}> = new aClass<${2:boolean}>();\n";
    let mut e = empty();
    e.run(Command::Tab);
    unindented(&mut e, snippet);
    at(&e, &[[2, 19, 2, 26], [2, 41, 2, 48]]);
    let mut e = empty();
    e.run(Command::Tab);
    e.insert_snippet(snippet);
    at(&e, &[[2, 23, 2, 30], [2, 45, 2, 52]]);
}

#[test]
fn tab_goes_through_its_places_and_back() {
    let mut e = two();
    e.insert_snippet("f$1oo${2:bar}foo$0");
    at(&e, &[[1, 2, 1, 2], [2, 6, 2, 6]]);
    next(&mut e);
    at(&e, &[[1, 4, 1, 7], [2, 8, 2, 11]]);
    assert_eq!(e.snippet_goes(), (true, true));
    back(&mut e);
    at(&e, &[[1, 2, 1, 2], [2, 6, 2, 6]]);
    back(&mut e);
    at(&e, &[[1, 2, 1, 2], [2, 6, 2, 6]]);
    next(&mut e);
    next(&mut e);
    at(&e, &[[1, 10, 1, 10], [2, 14, 2, 14]]);

    let mut e = two();
    e.insert_snippet("f${1:oo}_$2_$0");
    e.type_text("X");
    next(&mut e);
    e.type_text("bar");
    back(&mut e);
    at(&e, &[[1, 2, 1, 3], [2, 6, 2, 7]]);
    next(&mut e);
    at(&e, &[[1, 4, 1, 7], [2, 8, 2, 11]]);
    next(&mut e);
    has(&e, "fX_bar_function foo() {\n    fX_bar_console.log(a);\n}");
    at(&e, &[[1, 8, 1, 8], [2, 12, 2, 12]]);

    let mut e = two();
    e.insert_snippet("f$1oo${2:bar}foo$0");
    e.run(Command::AcceptSnippet);
    at(&e, &[[1, 10, 1, 10], [2, 14, 2, 14]]);
    assert!(!e.is_in_snippet());
}

#[test]
fn places_that_touch_stay_apart() {
    let mut e = two();
    e.insert_snippet("_$1$2$3$0");
    at(&e, &[[1, 2, 1, 2], [2, 6, 2, 6]]);
    next(&mut e);
    next(&mut e);
    at(&e, &[[1, 2, 1, 2], [2, 6, 2, 6]]);
    back(&mut e);
    back(&mut e);
    e.type_text("111");
    next(&mut e);
    at(&e, &[[1, 5, 1, 5], [2, 9, 2, 9]]);
    e.type_text("222");
    next(&mut e);
    e.type_text("333");
    back(&mut e);
    at(&e, &[[1, 5, 1, 8], [2, 9, 2, 12]]);
    back(&mut e);
    at(&e, &[[1, 2, 1, 5], [2, 6, 2, 9]]);
    next(&mut e);
    next(&mut e);
    at(&e, &[[1, 8, 1, 11], [2, 12, 2, 15]]);
    next(&mut e);
    has(&e, "_111222333function foo() {\n    _111222333console.log(a);\n}");
    at(&e, &[[1, 11, 1, 11], [2, 15, 2, 15]]);

    let mut e = open("foo_zzz_foo", &[[1, 5, 1, 8]]);
    e.insert_snippet("$1bar$0");
    at(&e, &[[1, 5, 1, 5]]);
    e.type_text("foo-");
    next(&mut e);
    has(&e, "foo_foo-bar_foo");
    at(&e, &[[1, 12, 1, 12]]);
}

#[test]
fn a_place_in_another_goes_with_it() {
    let mut e = two();
    e.insert_snippet("log(${1:\"$2\"});$0");
    at(&e, &[[1, 5, 1, 7], [2, 9, 2, 11]]);
    e.type_text("XXX");
    has(&e, "log(XXX);function foo() {\n    log(XXX);console.log(a);\n}");
    next(&mut e);
    assert!(e.is_in_snippet());
    next(&mut e);
    at(&e, &[[1, 10, 1, 10], [2, 14, 2, 14]]);

    let mut e = empty();
    e.insert_snippet("This ${1:is ${2:nested}}.$0");
    at(&e, &[[1, 6, 1, 15]]);
    next(&mut e);
    at(&e, &[[1, 9, 1, 15]]);
    e.cut();
    at(&e, &[[1, 9, 1, 9]]);
    e.type_text("XXX");
    back(&mut e);
    at(&e, &[[1, 6, 1, 12]]);

    // Those whose text went with the one they're in are gone over.
    let mut e = empty();
    e.insert_snippet("foo${1:a${2:bar}baz}end$0");
    at(&e, &[[1, 4, 1, 11]]);
    e.cut();
    next(&mut e);
    at(&e, &[[1, 7, 1, 7]]);
    let mut e = empty();
    e.insert_snippet("${1:prop: {$2\\},}\nmore$0");
    at(&e, &[[1, 1, 1, 10]]);
    e.cut();
    next(&mut e);
    at(&e, &[[2, 5, 2, 5]]);
}

#[test]
fn it_ends_when_the_cursors_leave() {
    let elsewhere: [&[[usize; 4]]; 7] = [
        &[[1, 12, 1, 12], [2, 16, 2, 16]],
        &[[2, 4, 2, 7], [3, 1, 3, 1]],
        &[[1, 4, 1, 7]],
        &[[1, 1, 1, 1]],
        &[[1, 9, 1, 9], [2, 12, 2, 12]],
        &[[1, 5, 1, 5], [2, 9, 2, 9], [1, 1, 1, 1]],
        &[[1, 5, 1, 5], [2, 9, 2, 9], [2, 20, 2, 21]],
    ];
    for all in elsewhere {
        let mut e = two();
        e.insert_snippet("foo${1:bar}foo$0");
        select(&mut e, all);
        assert!(!e.is_in_snippet(), "{all:?}");
        at(&e, all);
    }
    let mut e = two();
    e.insert_snippet("foo${1:bar}foo$0");
    select(&mut e, &[[1, 7, 1, 7], [2, 9, 2, 10]]);
    assert!(e.is_in_snippet());
    e.run(Command::LeaveSnippet);
    at(&e, &[[1, 7, 1, 7]]);
    assert!(!e.is_in_snippet());

    let mut e = two();
    e.insert_snippet("${1:foobar}$0");
    e.cut();
    at(&e, &[[1, 1, 1, 1], [2, 5, 2, 5]]);
    e.type_text("abc");
    assert!(e.is_in_snippet());
    e.set_text("another");
    assert!(!e.is_in_snippet());
}

#[test]
fn one_that_puts_nothing_in_does_nothing() {
    let mut e = two();
    e.insert_snippet("$1$0");
    assert!(!e.is_in_snippet() && !e.can_undo());
    at(&e, &[[1, 1, 1, 1], [2, 5, 2, 5]]);
}

#[test]
fn undoing_it_ends_it() {
    let mut e = two();
    e.type_text("x");
    e.insert_snippet("foo${1:bar}$0");
    e.type_text("zz");
    e.run(Command::Undo);
    assert!(e.is_in_snippet());
    at(&e, &[[1, 5, 1, 8], [2, 9, 2, 12]]);
    e.run(Command::Undo);
    has(&e, "xfunction foo() {\n    xconsole.log(a);\n}");
    assert!(!e.is_in_snippet());
    e.run(Command::Redo);
    has(&e, "xfoobarfunction foo() {\n    xfoobarconsole.log(a);\n}");
    assert!(!e.is_in_snippet());

    // Its places are where they were after undoing and redoing what was typed in them.
    let mut e = empty();
    e.insert_snippet("${1:one} ${2:two} $0");
    e.type_text("longer");
    e.run(Command::Undo);
    next(&mut e);
    at(&e, &[[1, 5, 1, 8]]);
    back(&mut e);
    at(&e, &[[1, 1, 1, 4]]);
}

#[test]
fn a_transform_runs_once_its_place_is_left() {
    for (snippet, typed, text, end) in [
        ("x${1/foo/bar/}$0", &["foo"][..], "xbar", [1, 5, 1, 5]),
        ("$1 baz ${1/foo/bar/}$0", &["foo"], "foo baz bar", [1, 12, 1, 12]),
        (
            "${1:name} : ${2:type}${3/\\s:=(.*)/${1:+ :=}${1}/};\n$0",
            &["clk", "std_logic", ""],
            "clk : std_logic;\n",
            [2, 1, 2, 1],
        ),
        (
            "${1:name} : ${2:type}${3/\\s:=(.*)/${1:+ :=}${1}/};\n$0",
            &["clk", "std_logic", " := 1"],
            "clk : std_logic := 1;\n",
            [2, 1, 2, 1],
        ),
        ("${1:{}${2:fff}${1/{/}/}", &["", "ggg"], "{ggg}", [1, 6, 1, 6]),
        (
            "$1\n\n${1/([A-Za-z0-9]+): ([A-Za-z]+).*/$1: '$2',/gm}",
            &["foo: number;"],
            "foo: number;\n\nfoo: 'number',",
            [3, 15, 3, 15],
        ),
    ] {
        let mut e = empty();
        e.insert_snippet(snippet);
        for text in typed {
            e.type_text(text);
            next(&mut e);
        }
        has(&e, text);
        at(&e, &[end]);
    }

    let mut e = tabbed("{\n\t\n}", &[[2, 2, 2, 2]]);
    e.insert_snippet(
        "private readonly ${1} = new Emitter<$2>();\nreadonly ${1/^_(.*)/$1/}: Event<$2> = this.$1.event;\n$0",
    );
    at(&e, &[[2, 19, 2, 19], [3, 11, 3, 11], [3, 28, 3, 28]]);
    e.type_text("_prop");
    next(&mut e);
    at(&e, &[[2, 39, 2, 39], [3, 23, 3, 23]]);
    e.type_text("string");
    next(&mut e);
    has(
        &e,
        "{\n\tprivate readonly _prop = new Emitter<string>();\n\treadonly prop: Event<string> = this._prop.event;\n\t\n}",
    );
    at(&e, &[[4, 2, 4, 2]]);
}

#[test]
fn a_transforms_lines_are_indented_too() {
    let mut e = open("\n{\n  \n}", &[[1, 1, 1, 1], [3, 3, 3, 3]]);
    e.set_tabs(Tabs {
        width: 2,
        indent: 2,
        spaces: true,
    });
    e.insert_snippet("function animate () {\n\tvar ${1:a} = 12;\n\tconsole.log(${1/(.*)/\n\t\t$1\n\t/})\n}");
    e.type_text("bbb");
    next(&mut e);
    has(
        &e,
        "function animate () {\n  var bbb = 12;\n  console.log(\n    bbb\n  )\n}\n{\n  function animate () {\n    \
         var bbb = 12;\n    console.log(\n      bbb\n    )\n  }\n}",
    );
}

#[test]
fn one_inside_another_is_gone_through_first() {
    let mut e = two();
    e.insert_snippet("1_calize(${1:nl}, '${2:value}')$0");
    e.insert_snippet("2_calize(${1:nl}, '${2:value}')$0");
    for (columns, forward) in [
        ([19, 21], true),
        ([24, 29], true),
        ([31, 31], true),
        ([34, 39], false),
        ([31, 31], false),
    ] {
        let [a, b] = columns;
        at(&e, &[[1, a, 1, b], [2, a + 4, 2, b + 4]]);
        if forward { next(&mut e) } else { back(&mut e) }
    }

    let mut e = empty();
    e.insert_snippet("This ${1:is ${2:nested}}.$0");
    next(&mut e);
    e.insert_snippet("really ${1:nested}$0");
    at(&e, &[[1, 16, 1, 22]]);
    next(&mut e);
    at(&e, &[[1, 22, 1, 22]]);
    e.type_text("AAA");
    back(&mut e);
    at(&e, &[[1, 16, 1, 22]]);
    back(&mut e);
    at(&e, &[[1, 6, 1, 25]]);

    let mut e = empty();
    e.insert_snippet("\\pth{$1}$0");
    e.insert_snippet("\\itv{${1:left}}{${2:right}}{${3:left_value}}{${4:right_value}}$0");
    for [a, b] in [[11, 15], [17, 22], [24, 34], [36, 47], [48, 48], [49, 49]] {
        at(&e, &[[1, a, 1, b]]);
        next(&mut e);
    }

    let mut e = empty();
    e.insert_snippet("<Element1 Attr1=\"foo\" $1>\n  <Element2 Attr1=\"$2\"/>\n$0\"\n</Element1>");
    e.insert_snippet("Qualifier=\"$0\"");
    has(
        &e,
        "<Element1 Attr1=\"foo\" Qualifier=\"\">\n  <Element2 Attr1=\"\"/>\n\"\n</Element1>",
    );
    at(&e, &[[1, 34, 1, 34]]);
}

#[test]
fn one_inside_another_that_has_no_places_is_text() {
    let mut e = two();
    e.insert_snippet("${1:foo}bar$0");
    e.insert_snippet("FOO$0");
    at(&e, &[[1, 4, 1, 4], [2, 8, 2, 8]]);
    assert!(e.is_in_snippet());
    next(&mut e);
    at(&e, &[[1, 7, 1, 7], [2, 11, 2, 11]]);

    let mut e = two();
    e.insert_snippet("for(const ${1:element} of ${2:array}) {$0}");
    next(&mut e);
    at(&e, &[[1, 22, 1, 27], [2, 26, 2, 31]]);
    e.insert_snippet("document");
    at(&e, &[[1, 30, 1, 30], [2, 34, 2, 34]]);
    assert_eq!(e.snippet_goes(), (true, true));

    let mut e = empty();
    e.insert_snippet("import ${2:${1:module}} from '${1:module}'$0");
    at(&e, &[[1, 8, 1, 14], [1, 21, 1, 27]]);
    e.insert_snippet("foo");
    at(&e, &[[1, 11, 1, 11], [1, 21, 1, 21]]);
    next(&mut e);
    at(&e, &[[1, 8, 1, 11]]);
}

#[test]
fn many_inside_each_other_keep_one_cursor() {
    let mut e = empty();
    for count in 0..25 {
        e.insert_snippet("\\sin\\left(${1:x}\\right) ");
        assert_eq!(e.selections().len(), 1, "{count}");
    }
    let mut e = empty();
    e.insert_snippet("(${1:x})");
    e.insert_snippet("${1:y}-${1}");
    has(&e, "(y-y)");
    assert_eq!(e.selections().len(), 2);
    let mut e = empty();
    e.insert_snippet("$1$1$0");
    e.insert_snippet("${1:nested}$0");
    has(&e, "nested");
}

#[test]
fn its_variables_are_of_each_cursor() {
    let mut e = two();
    e.insert_snippet("@line=$TM_LINE_NUMBER$0");
    has(&e, "@line=1function foo() {\n    @line=2console.log(a);\n}");
    at(&e, &[[1, 8, 1, 8], [2, 12, 2, 12]]);

    for (text, expected) in [
        (
            "start\n\t\t-one\n\t\t-two\nend",
            "start\n\t<div>\n\t\t\t-one\n\t\t\t-two\n\t</div>\nend",
        ),
        (
            "start\n\t\t-one\n\t-two\nend",
            "start\n\t<div>\n\t\t\t-one\n\t\t-two\n\t</div>\nend",
        ),
    ] {
        let last = if text.contains("\t\t-two") { 7 } else { 6 };
        let mut e = tabbed(text, &[[2, 2, 3, last]]);
        e.insert_snippet("<div>\n\t$TM_SELECTED_TEXT\n</div>$0");
        has(&e, expected);
    }

    let mut e = open("one\ntwo", &[[1, 1, 1, 1], [2, 4, 2, 4]]);
    e.set_snippet_variable("CLIPBOARD", Some("a\n\n b"));
    e.set_snippet_variable("MINE", Some("m"));
    e.insert_snippet("[$CURSOR_NUMBER$CLIPBOARD$MINE$TM_CURRENT_WORD${OTHER:none}]");
    has(&e, "[1amonenone]one\ntwo[2 bmtwonone]");
    assert!(!e.set_snippet_variable("MINE", Some("m")).changed());
    assert!(e.set_snippet_variable("MINE", None).changed());
}

#[test]
fn typing_goes_over_a_bracket_it_ends_with() {
    let mut extensions = Extensions::new();
    extensions.add_rules("c", "{\"brackets\": [[\"(\", \")\"]]}").unwrap();
    let mut e = Editor::new("");
    e.set_language(&extensions, "c");
    e.insert_snippet("call($1)$0");
    e.type_text("a)");
    has(&e, "call(a)");
}

#[test]
fn one_with_no_places_is_in_the_place_it_goes_in() {
    let mut e = open("a b", &[[1, 1, 1, 1]]);
    e.insert_snippet("x${1:}y");
    e.insert_snippet("$CURSOR_INDEX!");
    has(&e, "x0!ya b");
    assert_eq!(e.snippet_places()[0].range, Place::new(0, 1)..Place::new(0, 3));
}

#[test]
fn a_line_pasted_above_a_place_is_not_in_it() {
    let mut e = open("a b", &[[1, 1, 1, 1]]);
    e.insert_snippet("${1:x}y");
    e.run(Command::CursorLeft);
    let line = crate::code::Copied {
        text: "line\n".into(),
        line: true,
        ..Default::default()
    };
    e.paste(&line);
    has(&e, "line\nxya b");
    assert_eq!(e.snippet_places()[0].range, Place::new(1, 0)..Place::new(1, 1));
}
