
use super::*;

fn toks(s: &str) -> Vec<Tok<'_>> {
    tokenize(s).into_iter().map(|t| t.tok).collect()
}

#[test]
fn functions_nest_so_deep_and_no_deeper() {
    let deep = |n: usize| format!("{}1px{}", "calc(".repeat(n), ")".repeat(n));
    assert_eq!(toks(&deep(64)).len(), 129);
    // The 65th has nothing in it, and isn't there itself.
    assert_eq!(toks(&deep(65)).len(), 128);
    assert_eq!(toks(&deep(100_000)).len(), 128);
    let parens = |n: usize| format!("calc({}1px{})", "(".repeat(n), ")".repeat(n));
    assert_eq!(toks(&parens(1000)).len(), 128);
    // A query's parentheses aren't limited, and what follows a block that left some open is read.
    assert_eq!(toks(&"(".repeat(1000)).len(), 1000);
    let after = toks(&format!("{}}}a", "calc(".repeat(1000))).len();
    assert_eq!(after, 66);
}

#[test]
fn tokenizes_a_rule() {
    assert_eq!(
        toks("a.b > #c{margin:-1.5em 10%/*x*/;--x:rgb(1 2 3)}"),
        [
            Tok::Ident("a"),
            Tok::Delim('.'),
            Tok::Ident("b"),
            Tok::Whitespace,
            Tok::Delim('>'),
            Tok::Whitespace,
            Tok::Hash("c"),
            Tok::LBrace,
            Tok::Ident("margin"),
            Tok::Colon,
            Tok::Dimension(-1.5, "em"),
            Tok::Whitespace,
            Tok::Percentage(10.0),
            Tok::Semicolon,
            Tok::Ident("--x"),
            Tok::Colon,
            Tok::Function("rgb"),
            Tok::Number(1.0),
            Tok::Whitespace,
            Tok::Number(2.0),
            Tok::Whitespace,
            Tok::Number(3.0),
            Tok::RParen,
            Tok::RBrace,
        ]
    );
}

#[test]
fn short_integers_read_as_the_float_parser_reads_them() {
    for raw in [
        "0",
        "-0",
        "+0",
        "7",
        "-12",
        "007",
        "1234567",
        "-1234567",
        "9999999",
        "12345678",
        "16777217",
        "99999999999",
        "-2147483649",
    ] {
        let (value, integer) = number(raw);
        assert_eq!(value.to_bits(), raw.parse::<f32>().unwrap().to_bits(), "{raw}");
        let clamped = raw.parse::<i64>().unwrap().clamp(i32::MIN.into(), i32::MAX.into());
        assert_eq!(integer, Some(clamped as i32), "{raw}");
    }
    assert_eq!(number("1.5"), (1.5, None));
    assert_eq!(number("-2e3"), (-2000.0, None));
    assert_eq!(
        tokenize("3 3px 3%").iter().map(|t| t.integer).collect::<Vec<_>>(),
        [Some(3), None, None, None, None]
    );
}

#[test]
fn numbers_and_strings() {
    assert_eq!(
        toks(".5px 1e2 +3"),
        [
            Tok::Dimension(0.5, "px"),
            Tok::Whitespace,
            Tok::Number(100.0),
            Tok::Whitespace,
            Tok::Number(3.0)
        ]
    );
    assert_eq!(
        toks("'a b' \"c\n"),
        [Tok::Str("a b"), Tok::Whitespace, Tok::BadString, Tok::Whitespace]
    );
    assert_eq!(toks("'a b' \"c"), [Tok::Str("a b"), Tok::Whitespace, Tok::Str("c")]);
    assert_eq!(toks("url( a/b.png )"), [Tok::Url("a/b.png")]);
    assert_eq!(
        toks("URL(#x) red"),
        [Tok::Url("#x"), Tok::Whitespace, Tok::Ident("red")]
    );
    assert_eq!(
        toks("url(\"a b.png\")"),
        [Tok::Function("url"), Tok::Str("a b.png"), Tok::RParen]
    );
    assert_eq!(
        toks("url(a b) red"),
        [Tok::BadString, Tok::Whitespace, Tok::Ident("red")]
    );
    assert_eq!(
        toks("url(a b\\) c) red"),
        [Tok::BadString, Tok::Whitespace, Tok::Ident("red")]
    );
    assert_eq!(toks("url(a"), [Tok::Url("a")]);
    assert_eq!(toks("url( a "), [Tok::Url("a")]);
    assert_eq!(toks("<!---->"), [COMMENT_MARK, COMMENT_MARK]);
    assert_eq!(
        toks("<!--a--> <!-"),
        [
            COMMENT_MARK,
            Tok::Ident("a--"),
            Tok::Delim('>'),
            Tok::Whitespace,
            Tok::Delim('<'),
            Tok::Delim('!'),
            Tok::Delim('-')
        ]
    );
    assert_eq!(toks("url()"), [Tok::Url("")]);
    assert_eq!(
        toks("-x @media"),
        [Tok::Ident("-x"), Tok::Whitespace, Tok::AtKeyword("media")]
    );
}
