//! Parsing `white-space` and its longhands, `text-wrap` and its, and the text spacing, justification and
//! hyphenation properties.

use super::*;

/// A text spacing property's declared value (see [`TextSpacing`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Spacing {
    WordSpacing(Length),
    TabSize(TabSizeValue),
    /// `text-indent`: its length, and whether it's `each-line`.
    TextIndent(Length, bool),
    AlignLast(TextAlignLast),
    Justify(TextJustify),
    WrapStyle(TextWrapStyle),
    Hyphens(Hyphens),
    HyphenateCharacter(Option<char>),
    HyphenateLimitChars([Option<u16>; 3]),
    LineBreak(LineBreak),
    BlockEllipsis(BlockEllipsis),
    /// The text's language, which a `lang` attribute declares and no sheet can.
    Language(Language),
}

/// `tab-size` as declared: a number of spaces, or a length resolved where it's declared.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TabSizeValue {
    Spaces(f32),
    Length(Length),
}

impl Spacing {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Spacing::WordSpacing(_) => "word-spacing",
            Spacing::TabSize(_) => "tab-size",
            Spacing::TextIndent(..) => "text-indent",
            Spacing::AlignLast(_) => "text-align-last",
            Spacing::Justify(_) => "text-justify",
            Spacing::WrapStyle(_) => "text-wrap-style",
            Spacing::Hyphens(_) => "hyphens",
            Spacing::HyphenateCharacter(_) => "hyphenate-character",
            Spacing::HyphenateLimitChars(_) => "hyphenate-limit-chars",
            Spacing::LineBreak(_) => "line-break",
            Spacing::BlockEllipsis(_) => "block-ellipsis",
            Spacing::Language(_) => "lang",
        }
    }

    pub(super) fn uses_viewport(&self) -> bool {
        match self {
            Spacing::WordSpacing(l) | Spacing::TextIndent(l, _) | Spacing::TabSize(TabSizeValue::Length(l)) => {
                l.uses_viewport()
            }
            _ => false,
        }
    }

    /// Sets it on `s`, its lengths resolved with `ctx` (a percentage of the font size, `font_size`).
    pub(super) fn apply(&self, s: &mut ComputedStyle, font_size: f32, ctx: &LengthCtx) {
        let v = self.clone();
        s.set_text_spacing(|t| match v {
            Spacing::WordSpacing(l) => t.word_spacing = l.resolve(font_size, ctx),
            Spacing::TabSize(TabSizeValue::Spaces(n)) => t.tab_size = TabSize::Spaces(n),
            Spacing::TabSize(TabSizeValue::Length(l)) => t.tab_size = TabSize::Px(l.resolve(font_size, ctx)),
            Spacing::TextIndent(l, each) => {
                (t.indent, t.indent_each_line) = (l.resolve(0.0, ctx), each);
                t.indent_fraction = match l {
                    Length::Percent(p) => p / 100.0,
                    // Pixels and a fraction of the width: no other math with a percentage is taken.
                    Length::Calc(c) if c.has_percent() => (c.resolve(100.0, ctx) - t.indent) / 100.0,
                    _ => 0.0,
                };
            }
            Spacing::AlignLast(v) => t.align_last = v,
            Spacing::Justify(v) => t.justify = v,
            Spacing::WrapStyle(v) => t.wrap_style = v,
            Spacing::Hyphens(v) => t.hyphens = v,
            Spacing::HyphenateCharacter(v) => t.hyphenate_character = v,
            Spacing::HyphenateLimitChars(v) => t.hyphenate_limit_chars = v,
            Spacing::LineBreak(v) => t.line_break = v,
            Spacing::BlockEllipsis(v) => t.block_ellipsis = v,
            Spacing::Language(v) => t.language = v,
        });
    }
}

/// Copies text spacing property `name` from `p` into `s`, for a CSS-wide keyword; false if it isn't one.
pub(super) fn copy(name: &str, s: &mut ComputedStyle, p: &ComputedStyle) -> bool {
    let p = p.text_spacing().clone();
    let copy: fn(&mut TextSpacing, &TextSpacing) = match name {
        "word-spacing" => |t, p| t.word_spacing = p.word_spacing,
        "tab-size" => |t, p| t.tab_size = p.tab_size,
        "text-indent" => |t, p| {
            (t.indent, t.indent_each_line, t.indent_fraction) = (p.indent, p.indent_each_line, p.indent_fraction);
        },
        "text-align-last" => |t, p| t.align_last = p.align_last,
        "text-justify" => |t, p| t.justify = p.justify,
        "text-wrap-style" => |t, p| t.wrap_style = p.wrap_style,
        "hyphens" => |t, p| t.hyphens = p.hyphens,
        "hyphenate-character" => |t, p| t.hyphenate_character = p.hyphenate_character,
        "hyphenate-limit-chars" => |t, p| t.hyphenate_limit_chars = p.hyphenate_limit_chars,
        "line-break" => |t, p| t.line_break = p.line_break,
        "block-ellipsis" => |t, p| t.block_ellipsis.clone_from(&p.block_ellipsis),
        _ => return false,
    };
    s.set_text_spacing(|t| copy(t, &p));
    true
}

/// Parses `white-space`, `white-space-collapse`, `text-wrap`, `text-wrap-mode` or a text spacing property `name`
/// into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    fn keyword(i: &mut Input<'_, '_>) -> Option<String> {
        i.ident().map(|k| lowercase(k).to_string())
    }
    let spacing = |out: &mut Vec<Decl>, v| out.push(Decl::Spacing(v));
    match name {
        "white-space" => {
            let named = match i.peek() {
                Some(Tok::Ident(v)) => match lowercase(v).as_ref() {
                    "normal" => Some(WhiteSpace::NORMAL),
                    "pre" => Some(WhiteSpace::PRE),
                    "pre-wrap" => Some(WhiteSpace::PRE_WRAP),
                    "pre-line" => Some(WhiteSpace::PRE_LINE),
                    _ => None,
                },
                _ => None,
            };
            let ws = match named {
                Some(ws) => {
                    i.ident();
                    ws
                }
                // `<'white-space-collapse'> || <'text-wrap-mode'>`, each initial where it's left out.
                None => {
                    let (mut collapse, mut wrap) = (None, None);
                    while !i.at_end() {
                        let k = keyword(i).ok_or(None)?;
                        match (wrap_mode(&k), collapse_keyword(&k)) {
                            (Some(w), _) if wrap.is_none() => wrap = Some(w),
                            (None, Some(c)) if collapse.is_none() => collapse = Some(c),
                            _ => return Err(None),
                        }
                    }
                    WhiteSpace {
                        collapse: collapse.unwrap_or(WhiteSpaceCollapse::Collapse),
                        wrap: wrap.unwrap_or(true),
                    }
                }
            };
            out.push(Decl::WhiteSpaceCollapse(ws.collapse));
            out.push(Decl::TextWrapMode(ws.wrap));
        }
        "white-space-collapse" => {
            let c = collapse_keyword(&keyword(i).ok_or(None)?).ok_or(None)?;
            out.push(Decl::WhiteSpaceCollapse(c));
        }
        "text-wrap-mode" => out.push(Decl::TextWrapMode(wrap_mode(&keyword(i).ok_or(None)?).ok_or(None)?)),
        "text-wrap-style" => spacing(
            out,
            Spacing::WrapStyle(wrap_style(&keyword(i).ok_or(None)?).ok_or(None)?),
        ),
        "text-wrap" => {
            let (mut mode, mut style) = (None, None);
            while !i.at_end() {
                let k = keyword(i).ok_or(None)?;
                match (wrap_mode(&k), wrap_style(&k)) {
                    (Some(m), _) if mode.is_none() => mode = Some(m),
                    (None, Some(s)) if style.is_none() => style = Some(s),
                    _ => return Err(None),
                }
            }
            if mode.is_none() && style.is_none() {
                return Err(None);
            }
            out.push(Decl::TextWrapMode(mode.unwrap_or(true)));
            spacing(out, Spacing::WrapStyle(style.unwrap_or_default()));
        }
        "word-spacing" => {
            let l = if i.eat_ident("normal") {
                Length::ZERO
            } else {
                i.length_no_percent().ok_or(None)?
            };
            spacing(out, Spacing::WordSpacing(l));
        }
        "tab-size" => {
            let v = match i.peek() {
                Some(Tok::Number(n)) if n >= 0.0 => {
                    i.next();
                    TabSizeValue::Spaces(n)
                }
                _ => TabSizeValue::Length(non_negative(i).filter(|l| !l.has_percent()).ok_or(None)?),
            };
            spacing(out, Spacing::TabSize(v));
        }
        "text-indent" => {
            let (mut length, mut each, mut hanging) = (None, false, false);
            while !i.at_end() {
                if !each && i.eat_ident("each-line") {
                    each = true;
                } else if !hanging && i.eat_ident("hanging") {
                    hanging = true;
                } else if length.is_none() {
                    length = Some(i.length().ok_or(None)?);
                } else {
                    return Err(None);
                }
            }
            let length = length.ok_or(None)?;
            if hanging {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "hanging indents aren't supported",
                }));
            }
            if matches!(length, Length::Calc(c) if c.has_percent() && !c.is_linear()) {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "an indent is a length, a percentage or a sum of them, not a comparison of them",
                }));
            }
            spacing(out, Spacing::TextIndent(length, each));
        }
        "text-align-last" => {
            let v = match keyword(i).ok_or(None)?.as_ref() {
                "auto" => TextAlignLast::Auto,
                "start" => TextAlignLast::Start,
                "end" => TextAlignLast::End,
                "left" => TextAlignLast::Left,
                "right" => TextAlignLast::Right,
                "center" => TextAlignLast::Center,
                "justify" => TextAlignLast::Justify,
                "match-parent" => {
                    return Err(Some(DeclError::UnsupportedValue {
                        reason: "match-parent isn't supported: use inherit",
                    }));
                }
                _ => return Err(None),
            };
            spacing(out, Spacing::AlignLast(v));
        }
        "text-justify" => {
            let v = match keyword(i).ok_or(None)?.as_ref() {
                "auto" => TextJustify::Auto,
                "none" => TextJustify::None,
                "inter-word" => TextJustify::InterWord,
                "inter-character" | "distribute" => TextJustify::InterCharacter,
                _ => return Err(None),
            };
            spacing(out, Spacing::Justify(v));
        }
        "hyphens" => {
            let v = match keyword(i).ok_or(None)?.as_ref() {
                "none" => Hyphens::None,
                "manual" => Hyphens::Manual,
                "auto" => Hyphens::Auto,
                _ => return Err(None),
            };
            spacing(out, Spacing::Hyphens(v));
        }
        "hyphenate-character" => {
            let v = if i.eat_ident("auto") {
                None
            } else {
                let Some(Tok::Str(s)) = i.next() else {
                    return Err(None);
                };
                let s = unescape(s);
                let mut chars = s.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => Some(c),
                    _ => {
                        return Err(Some(DeclError::UnsupportedValue {
                            reason: "a hyphenate-character of more or less than one character isn't supported",
                        }));
                    }
                }
            };
            spacing(out, Spacing::HyphenateCharacter(v));
        }
        "hyphenate-limit-chars" => {
            let mut limits = [None; 3];
            let mut n = 0;
            while !i.at_end() && n < 3 {
                limits[n] = if i.eat_ident("auto") {
                    None
                } else {
                    let v = i.integer().filter(|v| *v >= 1).ok_or(None)?;
                    Some(v.min(i32::from(u16::MAX)) as u16)
                };
                n += 1;
            }
            if n == 0 {
                return Err(None);
            }
            // One value: the word's; the parts' are auto. Two: the part after is as the part before.
            if n == 2 {
                limits[2] = limits[1];
            }
            spacing(out, Spacing::HyphenateLimitChars(limits));
        }
        "line-break" => {
            let v = match keyword(i).ok_or(None)?.as_ref() {
                "auto" => LineBreak::Auto,
                "loose" => LineBreak::Loose,
                "normal" => LineBreak::Normal,
                "strict" => LineBreak::Strict,
                "anywhere" => LineBreak::Anywhere,
                _ => return Err(None),
            };
            spacing(out, Spacing::LineBreak(v));
        }
        _ => return Err(None),
    }
    Ok(())
}

fn wrap_mode(k: &str) -> Option<bool> {
    match k {
        "wrap" => Some(true),
        "nowrap" => Some(false),
        _ => None,
    }
}

fn wrap_style(k: &str) -> Option<TextWrapStyle> {
    match k {
        "auto" => Some(TextWrapStyle::Auto),
        "balance" => Some(TextWrapStyle::Balance),
        "pretty" => Some(TextWrapStyle::Pretty),
        "stable" => Some(TextWrapStyle::Stable),
        _ => None,
    }
}

fn collapse_keyword(k: &str) -> Option<WhiteSpaceCollapse> {
    match k {
        "collapse" => Some(WhiteSpaceCollapse::Collapse),
        "discard" => Some(WhiteSpaceCollapse::Discard),
        "preserve" => Some(WhiteSpaceCollapse::Preserve),
        "preserve-breaks" => Some(WhiteSpaceCollapse::PreserveBreaks),
        "preserve-spaces" => Some(WhiteSpaceCollapse::PreserveSpaces),
        "break-spaces" => Some(WhiteSpaceCollapse::BreakSpaces),
        _ => None,
    }
}
