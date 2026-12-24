use super::*;
use crate::style::computed::{TextBoxEdge, TextBoxTrim, TextEdge};

fn edge(over: TextEdge, under: TextEdge) -> TextBoxEdge {
    TextBoxEdge { over, under }
}

#[test]
fn text_box_trim_takes_a_side() {
    for (v, want) in [
        ("none", TextBoxTrim::None),
        ("trim-start", TextBoxTrim::TrimStart),
        ("Trim-End", TextBoxTrim::TrimEnd),
        ("trim-both", TextBoxTrim::TrimBoth),
    ] {
        assert_eq!(parse_str("text-box-trim", v).unwrap(), [Decl::TextBoxTrim(want)], "{v}");
    }
    for invalid in ["trim-start trim-end", "both", "1px", ""] {
        assert!(parse_str("text-box-trim", invalid).is_err(), "{invalid}");
    }
}

#[test]
fn text_box_edge_takes_one_edge_for_both_sides_or_an_over_and_an_under() {
    use TextEdge::*;
    for (v, want) in [
        ("auto", edge(Text, Text)),
        ("text", edge(Text, Text)),
        ("ideographic", edge(Ideographic, Ideographic)),
        ("ideographic-ink", edge(IdeographicInk, IdeographicInk)),
        ("ink", edge(Ink, Ink)),
        ("cap alphabetic", edge(Cap, Alphabetic)),
        ("ex text", edge(Ex, Text)),
        ("text alphabetic", edge(Text, Alphabetic)),
        ("ink alphabetic", edge(Ink, Alphabetic)),
        ("cap ink", edge(Cap, Ink)),
    ] {
        assert_eq!(parse_str("text-box-edge", v).unwrap(), [Decl::TextBoxEdge(want)], "{v}");
    }
    // `cap` and `ex` are over edges, `alphabetic` an under edge, and none of them stands for both.
    for invalid in [
        "cap",
        "ex",
        "alphabetic",
        "alphabetic cap",
        "text cap",
        "auto text",
        "text text text",
    ] {
        assert!(parse_str("text-box-edge", invalid).is_err(), "{invalid}");
    }
}

#[test]
fn the_text_box_shorthand_trims_both_sides_unless_told() {
    use TextEdge::*;
    for (v, trim, e) in [
        ("normal", TextBoxTrim::None, edge(Text, Text)),
        ("none", TextBoxTrim::None, edge(Text, Text)),
        ("trim-start", TextBoxTrim::TrimStart, edge(Text, Text)),
        ("cap alphabetic", TextBoxTrim::TrimBoth, edge(Cap, Alphabetic)),
        ("trim-end cap alphabetic", TextBoxTrim::TrimEnd, edge(Cap, Alphabetic)),
        ("cap alphabetic trim-end", TextBoxTrim::TrimEnd, edge(Cap, Alphabetic)),
        ("ink", TextBoxTrim::TrimBoth, edge(Ink, Ink)),
        ("auto", TextBoxTrim::TrimBoth, edge(Text, Text)),
    ] {
        assert_eq!(
            parse_str("text-box", v).unwrap(),
            [Decl::TextBoxTrim(trim), Decl::TextBoxEdge(e)],
            "{v}"
        );
    }
    for invalid in [
        "normal trim-both",
        "cap",
        "trim-start cap alphabetic trim-end",
        "cap trim-start alphabetic",
    ] {
        assert!(parse_str("text-box", invalid).is_err(), "{invalid}");
    }
}
