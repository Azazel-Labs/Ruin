//! Many of these cases are from VS Code's own tests of its snippets.

use super::transform::{Format, Part};
use super::{Node, Snippet};

fn text(source: &str) -> String {
    Snippet::read(source).written().text
}

/// Each node's kind, as letters: text, stop, variable. What's in a stop or variable is in parentheses.
fn shape(source: &str) -> String {
    fn of(nodes: &[Node]) -> String {
        let one = |node: &Node| match node {
            Node::Text(_) => "t".to_owned(),
            Node::Choice(options) => format!("c{}", options.len()),
            Node::Stop(stop) => format!("{}({})", stop.number, of(&stop.nodes)),
            Node::Variable(variable) => format!("v({})", of(&variable.nodes)),
        };
        nodes.iter().map(one).collect()
    }
    of(&Snippet::read(source).nodes).replace("()", "")
}

fn filled(source: &str, values: &[(&str, &str)]) -> String {
    let mut snippet = Snippet::read(source);
    snippet.fill(&mut |name, _| values.iter().find(|(n, _)| *n == name).map(|(_, v)| (*v).to_owned()));
    snippet.written().text
}

#[test]
fn what_is_not_a_snippet_is_text() {
    for source in [
        "$",
        "{",
        "\\abc",
        "\\{",
        "\\",
        "\\{{",
        "{{dd",
        "}}",
        "ff}}",
        "far{{123}}boo",
        "far\\{{123}}boo",
        "far{{id:bern {{id2:basel}}}}boo",
        "far`123`boo",
        "${name:value",
        "${foo///",
        "${1///",
        "${foo/([A-Z][a-z])/format/GMI}",
        "${foo/([A-Z][a-z])/format/funky}",
        "${foo/([A-Z][a-z]/format/}",
        "${foo/regex/format/options",
        "${1/regex/format/options",
        "${1|one,two,three,|}",
        "${1|one,",
        "${1\\|one|}",
        "${1||}",
        "${0|foo,bar|}",
        "${1",
        "${",
        "${-",
        "日本$é",
    ] {
        assert_eq!((text(source), shape(source)), (source.to_owned(), "t".to_owned()));
    }
    for (source, as_text) in [
        ("\\\\$", "\\$"),
        ("\\}", "}"),
        ("I need \\\\\\$", "I need \\$"),
        ("\\$far-boo", "$far-boo"),
    ] {
        assert_eq!((text(source), shape(source)), (as_text.to_owned(), "t".to_owned()));
    }
}

#[test]
fn stops_and_variables_are_found() {
    for (source, as_text, as_shape) in [
        ("foo${f:\\}}bar", "foo}bar", "tv(t)t"),
        ("foo${1:bar}}", "foobar}", "t1(t)t"),
        ("foo${1:bar\\}${2:foo}}", "foobar}foo", "t1(t2(t))"),
        ("$far-boo", "-boo", "vt"),
        ("$far12boo", "", "v"),
        ("$123", "", "123"),
        ("FFF_${TM_SELECTED_TEXT}_FFF$0", "FFF__FFF", "tvt0"),
        ("${1:bar${2:foo}bar}", "barfoobar", "1(t2(t)t)"),
        ("${1:bar${2:foobar}", "${1:barfoobar", "t2(t)"),
        ("${1:}", "", "1"),
        ("${1:foo:bar}", "foo:bar", "1(t)"),
        ("Foo \\\\${abc}bar", "Foo \\bar", "tvt"),
        ("FOO${1:/bin/bash}", "FOO/bin/bash", "t1(t)"),
        ("${1|one,two,three|}", "one", "1(c3)"),
        ("${1|one1\\,two2|}", "one1,two2", "1(c1)"),
        ("${1|one1\\atwo2|}", "one1\\atwo2", "1(c1)"),
        ("${1|\\,,},$,\\|,\\\\|}", ",", "1(c5)"),
        ("${1|aaa$aaa|}bbb\\$bbb", "aaa$aaabbb$bbb", "1(c1)t"),
        (
            "console.log(${1|not\\, not, five, 5, 1   23|});",
            "console.log(not, not);",
            "t1(c4)t",
        ),
        ("${foo/regex/format/gmi}", "", "v"),
        ("${foo/.*/complex${1:?if:else}/i}", "", "v"),
        ("${TM_DIRECTORY/src\\//$1/}", "", "v"),
        ("${TM_SELECTED_TEXT/a/in\\/$1ner/g}", "", "v"),
        ("${TM_DIRECTORY/.*src[\\/](.*)/$1/}", "", "v"),
        ("namespace ${TM_DIRECTORY/[\\/]/\\\\/g};", "namespace ;", "tvt"),
        ("${1/(void$)|(.+)/${1:?-\treturn nil;}/}", "", "1"),
        (
            "${1:name} : ${2:type}${3/\\s:=(.*)/${1:+ :=}${1}/};\n$0",
            "name : type;\n",
            "1(t)t2(t)3t0",
        ),
    ] {
        assert_eq!(
            (text(source), shape(source)),
            (as_text.to_owned(), as_shape.to_owned()),
            "{source}"
        );
    }
}

#[test]
fn stops_of_one_number_begin_with_the_same() {
    for (source, as_text) in [
        ("${1:foo}-abc-$1", "foo-abc-foo"),
        ("${1:foo}-abc-${1:bar}", "foo-abc-foo"),
        ("${1}-abc-${1:foo}", "foo-abc-foo"),
        ("${1:prog}: ${2:$1.cc} - $2", "prog: prog.cc - prog.cc"),
        (
            "${1:prog}: ${3:${2:$1.cc}.33} - $2 $3",
            "prog: prog.cc.33 - prog.cc prog.cc.33",
        ),
        ("${1:$2.one} <> ${2:$1.two}", ".two.one.two.one <> .one.two.one.two"),
        (
            "${3:nest1 ${1:nest2 ${2:nest3}}} $3",
            "nest1 nest2 nest3 nest1 nest2 nest3",
        ),
        ("${1:${foo:${1}}}", ""),
        // The first of a number counts though the stop that it's in takes what another has.
        ("${1:a}${1:${2:in}}${2:bar}", "aain"),
        ("${0:end} $0", "end "),
    ] {
        assert_eq!(text(source), as_text, "{source}");
    }
    assert_eq!(shape("${1|a,b|} $1"), "1(c2)t1(c2)");
}

#[test]
fn one_made_to_grow_or_nest_without_end_does_not() {
    let doubling: String = (1..60).map(|n| format!("${{{n}:${0}x${0}}}", n + 1)).collect();
    Snippet::read(&doubling).written();
    let deep = "${1:".repeat(100_000);
    assert_eq!(text(&deep), deep);
    let deep = format!("{}{}", "${a:".repeat(100_000), "}".repeat(100_000));
    Snippet::read(&deep).written();
}

#[test]
fn it_ends_after_its_text_unless_it_says_where() {
    let ended = |source: &str, must| {
        let mut snippet = Snippet::read(source);
        snippet.end(must);
        let spots = snippet.written().places;
        spots
            .iter()
            .map(|spot| (spot.number, spot.range.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ended("src=\"$1\"", false), [(1, 5..5), (0, 6..6)]);
    assert_eq!(ended("a$0b$1", true), [(0, 1..1), (1, 2..2)]);
    assert_eq!(ended("text", false), []);
    assert_eq!(ended("text", true), [(0, 4..4)]);
    assert!(Snippet::read("text$0").is_plain() && Snippet::read("text").is_plain() && Snippet::plain("$1").is_plain());
    assert!(!Snippet::read("$0text").is_plain() && !Snippet::read("${0:a}").is_plain());
}

#[test]
fn stops_say_what_they_are_in() {
    let written = Snippet::read("This ${1:is ${2:nested}} ${x:${3|a,b|}}$0").written();
    let of = |i: usize| (written.places[i].range.clone(), written.places[i].parent);
    assert_eq!([of(0), of(1)], [(5..14, None), (8..14, Some(0))]);
    assert_eq!([of(2), of(3)], [(15..16, None), (16..16, None)]);
    assert_eq!(written.places[2].options, ["a", "b"]);
}

#[test]
fn groups_take_their_shapes() {
    let source = "${v/(.*)/${1:+import { hello \\} from world}${1:-none}${2}/}";
    let Node::Variable(variable) = &Snippet::read(source).nodes[0] else {
        panic!("it's a variable")
    };
    let of = |then: Option<&str>, otherwise: Option<&str>| {
        Part::Group(1, Format::If(then.map(str::to_owned), otherwise.map(str::to_owned)))
    };
    let parts = [
        of(Some("import { hello } from world"), None),
        of(None, Some("none")),
        Part::Group(2, Format::AsItIs),
    ];
    assert_eq!(variable.transform.as_ref().unwrap().parts(), parts);

    for (format, from, to) in [
        ("upcase", "foo", "FOO"),
        ("downcase", "FOO", "foo"),
        ("capitalize", "bar no repeat", "Bar no repeat"),
        ("pascalcase", "bar-42-foo", "Bar42Foo"),
        ("pascalcase", "snake_AndPascalCase", "SnakeAndPascalCase"),
        ("pascalcase", "_justPascalCase", "JustPascalCase"),
        ("camelcase", "bar-42-foo", "bar42Foo"),
        ("camelcase", "_JustCamelCase", "justCamelCase"),
        ("kebabcase", "barFoo", "bar-foo"),
        ("kebabcase", "ABarFoo", "a-bar-foo"),
        ("kebabcase", "bar42Foo", "bar42-foo"),
        ("kebabcase", "snake_AndPascalCase", "snake-and-pascal-case"),
        ("kebabcase", "__UPCASE__", "upcase"),
        ("kebabcase", "__BAR_FOO__", "bar-foo"),
        ("snakecase", "bar-42-foo", "bar_42_foo"),
        ("snakecase", "kebab-AndPascalCase", "kebab_and_pascal_case"),
        ("snakecase", "_justPascalCase", "_just_pascal_case"),
        ("notKnown", "input", "input"),
        ("kebabcase", "одинДва", "один-два"),
        ("snakecase", "έναςΔύο", "ένας_δύο"),
        ("pascalcase", "έναςΔύο", "ΈναςΔύο"),
        ("camelcase", "одинДва", "одинДва"),
        ("kebabcase", "istanbulLı", "istanbul-lı"),
        ("kebabcase", "こんにちは", "こんにちは"),
        ("upcase", "こんにちは", "こんにちは"),
    ] {
        let source = format!("${{v/(.*)/${{1:/{format}}}/}}");
        assert_eq!(filled(&source, &[("v", from)]), to, "{format} of {from}");
    }
    for (source, from, to) in [
        ("${v/(a)|b/${1:+yes}/}", "a", "yes"),
        ("${v/(a)|b/${1:+yes}/}", "b", ""),
        ("${v/(a)|b/${1:?yes:no}/}", "b", "no"),
        ("${v/(a)|b/${1:no}/}", "a", "a"),
        ("${v/x/${1:no}/}", "b", "no"),
        ("${v/x/${1}/}", "b", "b"),
        (
            "${v/^(.)|-(.)/${1:/upcase}${2:/upcase}/g}",
            "my-file-name",
            "MyFileName",
        ),
        ("${v/a*/-/g}", "aab", "--b-"),
        ("${v/x*/-/}", "abc", "-abc"),
        ("${v/b/-/y}", "abc", "abc"),
        ("${v/(.*)\\..+$/$1/}", "main.test.rs", "main.test"),
    ] {
        assert_eq!(filled(source, &[("v", from)]), to, "{source} of {from}");
    }
}

#[test]
fn variables_have_their_values_or_what_they_are_without() {
    let values = [("name", "ruin"), ("empty", "")];
    for (source, to) in [
        ("$name ${name:x} ${other:x} $other.", "ruin ruin x ."),
        ("${other:${name}s} ${empty:x}", "ruins "),
        ("${1:$name} $1", "ruin ruin"),
        ("${other/^$/none/}", "none"),
    ] {
        assert_eq!(filled(source, &values), to, "{source}");
    }
    let mut before = Vec::new();
    Snippet::read("$a\n\t${1:$b}c$d").fill(&mut |name, text| {
        before.push((name.to_owned(), text.map(str::to_owned)));
        None
    });
    let saw = |name: &str, text: Option<&str>| (name.to_owned(), text.map(str::to_owned));
    assert_eq!(before, [saw("a", None), saw("b", Some("\n\t")), saw("d", Some("c"))]);
}

#[test]
fn a_files_unknown_variables_are_places() {
    let mut snippet = Snippet::read("${2:x} $foo ${bar} ${foo} $known ${else:y}");
    snippet.mend(&|name| name == "known");
    let written = snippet.written();
    assert_eq!(written.text, "x foo bar foo  y");
    let numbers: Vec<_> = written.places.iter().map(|p| p.number).collect();
    assert_eq!(numbers, [2, 3, 4, 3]);
}
