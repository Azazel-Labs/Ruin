
use super::*;
use crate::style::token::{Tok, lowercase, tokenize};

#[test]
fn names_decode_hex_unicode_null_and_eof_without_losing_source_spans() {
    for (raw, expected) in [
        (r"\31 23", "123"),
        (r"\000061b", "ab"),
        (r"a\:b", "a:b"),
        (r"\1f642", "🙂"),
        (r"\é", "é"),
        (r"\0", "�"),
        (r"\d800", "�"),
        (r"\110000", "�"),
        ("a\0b", "a�b"),
        ("a\\", "a�"),
        ("\\61\r\nb", "ab"),
    ] {
        let tokens = tokenize(raw);
        assert_eq!(tokens.len(), 1, "{raw:?}: {tokens:?}");
        let Tok::Ident(value) = tokens[0].tok else {
            panic!("{tokens:?}")
        };
        assert_eq!(name(value), expected, "{raw:?}");
        assert_eq!(tokens[0].span.start, 0);
        assert_eq!(tokens[0].span.end, raw.len() as u32);
    }
    assert!(matches!(name("ordinary"), Cow::Borrowed(_)));
    assert_eq!(lowercase(r"\52 ED").as_str(), "red");
}

#[test]
fn keywords_compare_by_what_names_spell() {
    for (raw, keyword, same) in [
        ("url", "url", true),
        ("URL", "url", true),
        ("ur", "url", false),
        ("urls", "url", false),
        (r"\75rl", "url", true),
        (r"\55 RL", "url", true),
        (r"u\rl", "url", true),
        (r"u\r", "url", false),
        (r"\0rl", "url", false),
        ("u\0l", "url", false),
        (r"\66rom", "from", true),
    ] {
        assert_eq!(eq(raw, keyword), same, "{raw:?} {keyword:?}");
        assert_eq!(eq(raw, keyword), name(raw).eq_ignore_ascii_case(keyword), "{raw:?}");
    }
}

#[test]
fn string_continuations_and_escaped_multibyte_characters_are_safe() {
    for newline in ["\n", "\r", "\r\n", "\x0c"] {
        let source = format!("'a\\{newline}b\\é\\1f642 '");
        let tokens = tokenize(&source);
        let [token] = tokens.as_slice() else {
            panic!("{tokens:?}")
        };
        let Tok::Str(raw) = token.tok else { panic!("{token:?}") };
        assert_eq!(string(raw), "abé🙂");
    }
    assert_eq!(string("trailing\\"), "trailing");
    for source in ["a\\\nb", "a\\\rb", "a\\\x0cb"] {
        assert!(!crate::style::token::is_ident(source));
    }
    assert!(!crate::style::token::is_ident("123"));
    assert!(crate::style::token::is_ident(r"\31 23"));
}

#[test]
fn escaped_delimiters_stay_inside_tokens() {
    let tokens = tokenize(r".a\,b\{c @\6c ayer 2p\78 #\31 x url(a\ b\29 .png)");
    assert!(
        tokens
            .iter()
            .any(|t| matches!(t.tok, Tok::Ident(s) if name(s) == "a,b{c"))
    );
    assert!(
        tokens
            .iter()
            .any(|t| matches!(t.tok, Tok::AtKeyword(s) if name(s) == "layer"))
    );
    assert!(
        tokens
            .iter()
            .any(|t| matches!(t.tok, Tok::Dimension(2.0,s) if name(s) == "px"))
    );
    assert!(
        tokens
            .iter()
            .any(|t| matches!(t.tok, Tok::Url(s) if name(s) == "a b).png"))
    );
    for source in ["'\\é", "url(\\é", "\\é", "@\\🙂"] {
        let _ = tokenize(source);
    }
}

#[test]
fn a_keyword_is_told_from_a_longer_name_and_spelled_with_escapes() {
    for raw in ["url", "URL", r"\75rl", r"u\72 l", r"ur\6c", r"ur\6C ", r"\55 \52 \4c"] {
        assert!(eq(raw, "url"), "{raw}");
    }
    for raw in [
        "", "ur", "urls", "xurl", r"url\73", r"x\72 l", r"ur\73", "ur\\", "url\\", "urlé",
    ] {
        assert!(!eq(raw, "url"), "{raw}");
        assert_eq!(eq(raw, "url"), name(raw).eq_ignore_ascii_case("url"), "{raw}");
    }
}
