//! Shared inputs and independent expected characters for the synthetic feature font.

pub const FONT: &[u8] = include_bytes!("Features.ttf");
pub const ORACLE_CSS: &str = "font-feature-settings:'liga' 0,'clig' 0,'calt' 0";

/// CSS, input characters, expected glyphs selected directly through the private-use cmap.
pub const CASES: &[(&str, &str, &str)] = &[
    ("font-variant-caps:small-caps", "aA", "\u{e000}A"),
    ("font-variant-caps:all-small-caps", "aA", "\u{e000}\u{e001}"),
    ("font-variant-caps:petite-caps", "aA", "\u{e002}A"),
    ("font-variant-caps:all-petite-caps", "aA", "\u{e002}\u{e003}"),
    ("font-variant-caps:unicase", "a", "\u{e004}"),
    ("font-variant-caps:titling-caps", "A", "\u{e005}"),
    ("font-variant-position:sub", "a", "\u{e006}"),
    ("font-variant-position:super", "a", "\u{e007}"),
    ("font-variant-numeric:lining-nums", "0", "\u{e008}"),
    ("font-variant-numeric:oldstyle-nums", "0", "\u{e009}"),
    ("font-variant-numeric:proportional-nums", "0", "\u{e00a}"),
    ("font-variant-numeric:tabular-nums", "0", "\u{e00b}"),
    ("font-variant-numeric:diagonal-fractions", "0", "\u{e00c}"),
    ("font-variant-numeric:stacked-fractions", "0", "\u{e00d}"),
    ("font-variant-numeric:ordinal", "0", "\u{e00e}"),
    ("font-variant-numeric:slashed-zero", "0", "\u{e00f}"),
    ("font-variant-east-asian:jis78", "一", "\u{e010}"),
    ("font-variant-east-asian:jis83", "一", "\u{e011}"),
    ("font-variant-east-asian:jis90", "一", "\u{e012}"),
    ("font-variant-east-asian:jis04", "一", "\u{e013}"),
    ("font-variant-east-asian:simplified", "一", "\u{e014}"),
    ("font-variant-east-asian:traditional", "一", "\u{e015}"),
    ("font-variant-east-asian:full-width", "一", "\u{e016}"),
    ("font-variant-east-asian:proportional-width", "一", "\u{e017}"),
    ("font-variant-east-asian:ruby", "一", "\u{e018}"),
    ("font-variant-alternates:historical-forms", "a", "\u{e019}"),
    ("font-variant-ligatures:normal", "fi fl x", "\u{e01a} \u{e01b} \u{e01e}"),
    ("font-variant-ligatures:common-ligatures", "fi fl", "\u{e01a} \u{e01b}"),
    ("font-variant-ligatures:no-common-ligatures", "fi fl", "fi fl"),
    ("font-variant-ligatures:discretionary-ligatures", "st", "\u{e01c}"),
    ("font-variant-ligatures:no-discretionary-ligatures", "st", "st"),
    ("font-variant-ligatures:historical-ligatures", "ct", "\u{e01d}"),
    ("font-variant-ligatures:no-historical-ligatures", "ct", "ct"),
    ("font-variant-ligatures:contextual", "x", "\u{e01e}"),
    ("font-variant-ligatures:no-contextual", "x", "x"),
    ("font-variant-ligatures:none", "fi fl x", "fi fl x"),
    ("font-feature-settings:'cv01' 1", "a", "\u{e01f}"),
    ("font-feature-settings:'cv01' 2", "a", "\u{e020}"),
    ("font-feature-settings:'cv01' 2,'cv01' off", "a", "a"),
    ("font-feature-settings:'ss01' on", "a", "\u{e021}"),
    ("font-feature-settings:'zzzz' 1", "a", "a"),
    (
        "font-variant-numeric:slashed-zero;font-feature-settings:'zero' off",
        "0",
        "0",
    ),
    (
        "font-variant-ligatures:none;font-feature-settings:'liga' 1",
        "fi x",
        "\u{e01a} x",
    ),
    ("font-variant:small-caps slashed-zero", "a0", "\u{e000}\u{e00f}"),
    ("font:small-caps 40px 'Ruin Features'", "aA", "\u{e000}A"),
];

/// What the tested text is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextIn {
    Html,
    Svg,
}

pub fn html(css: &str, text: &str, within: TextIn) -> String {
    let content = if within == TextIn::Svg {
        format!(r#"<svg width="200" height="60"><text x="0" y="40">{text}</text></svg>"#)
    } else {
        format!("<span>{text}</span>")
    };
    format!(
        r#"<style>@font-face{{font-family:'Ruin Features';src:url(features.ttf)}}
        body{{margin:0;color:black;background:white;font:40px 'Ruin Features'}}
        </style><body id="subject" style="{css}">{content}</body>"#
    )
}
