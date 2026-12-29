//! `@keyframes` rules.
use super::*;
use crate::style::animation::{Keyframe, Keyframes, pending_easing};
use crate::style::transition::AnimatedFont;

/// A `@keyframes` rule from the tokens after its at-keyword: its name, then a block of keyframes, each a list of
/// offsets (`from`, `to`, percentages) and declarations. A declaration of a property Ruin doesn't animate is
/// reported and left out.
pub(super) fn parse(
    text: &str,
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<Keyframes> {
    let at = |s: Span| s.offset(base);
    let mut k = 0;
    while toks.get(k).is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
        k += 1;
    }
    let name = match toks.get(k).map(|t| t.tok) {
        Some(Tok::Ident(n))
            if !matches!(
                lowercase(n).as_str(),
                "none" | "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule" | "default"
            ) =>
        {
            crate::style::token::name_value(n)
        }
        Some(Tok::Str(n)) => crate::style::token::unescape(n).into(),
        _ => {
            diags.push(
                Diagnostic::error("expected-keyframes-name", source, at(span), "`@keyframes` needs a name")
                    .with_help("write `@keyframes name { from { ... } to { ... } }`"),
            );
            return None;
        }
    };
    let open = (k..toks.len()).find(|&j| matches!(toks[j].tok, Tok::LBrace))?;
    let close = matching_brace(toks, open);
    let body = &toks[open + 1..close.min(toks.len())];
    let mut frames = Vec::new();
    let mut j = 0;
    while j < body.len() {
        if matches!(body[j].tok, Tok::Whitespace | Tok::Semicolon) {
            j += 1;
            continue;
        }
        let Some(lb) = (j..body.len()).find(|&q| matches!(body[q].tok, Tok::LBrace)) else {
            diags.push(Diagnostic::error(
                "expected-block",
                source,
                at(body[j].span),
                "keyframe without a `{ ... }` block",
            ));
            break;
        };
        let rb = matching_brace(body, lb);
        let selector_span = Span {
            start: body[j].span.start,
            end: body[lb].span.start,
        };
        let mut offsets = Vec::new();
        let mut bad = false;
        for t in &body[j..lb] {
            match t.tok {
                Tok::Whitespace | Tok::Comma => {}
                Tok::Ident(s) if crate::style::token::name_eq(s, "from") => offsets.push(0.0),
                Tok::Ident(s) if crate::style::token::name_eq(s, "to") => offsets.push(1.0),
                Tok::Percentage(p) if (0.0..=100.0).contains(&p) => offsets.push(p / 100.0),
                _ => bad = true,
            }
        }
        let decls = parse_block(text, &body[lb + 1..rb.min(body.len())], source, base, diags);
        j = rb + 1;
        if bad || offsets.is_empty() {
            diags.push(
                Diagnostic::error(
                    "bad-keyframe-selector",
                    source,
                    at(selector_span),
                    "a keyframe is `from`, `to` or a percentage from 0% to 100%; this one is ignored",
                )
                .with_help("write `from`, `to` or `50%`, several separated by commas"),
            );
            continue;
        }
        let mut easing = None;
        let mut kept: Vec<Declaration> = Vec::with_capacity(decls.len());
        let mut ignored = None;
        for d in decls {
            if d.important {
                if ignored != Some(d.span) {
                    diags.push(Diagnostic::warning(
                        "important-keyframe",
                        source,
                        d.span,
                        "an !important declaration is invalid in a keyframe and is ignored",
                    ));
                    ignored = Some(d.span);
                }
                continue;
            }
            match &d.decl {
                Decl::AnimationTimingFunction(e) => {
                    easing = e.first().cloned();
                    kept.retain(|d| !pending_easing(&d.decl));
                }
                // Each element's own, from its custom properties or its parent.
                decl if pending_easing(decl) => {
                    easing = None;
                    kept.push(d);
                }
                // Custom properties animate: registered ones by their syntax, the others flipping halfway.
                Decl::Custom(..) => kept.push(d),
                // The font's animate as a custom property does, restyling the element.
                decl if AnimatedFont::of_decl(decl).is_some() => kept.push(d),
                decl if crate::style::transition::Animatable::ALL.iter().any(|p| p.set_by(decl)) => kept.push(d),
                _ => {
                    let written = &text[(d.span.start - base) as usize..(d.span.end - base) as usize];
                    let name = written.split(':').next().unwrap_or(written).trim();
                    // A shorthand's parts are said once.
                    if ignored == Some(d.span) {
                        continue;
                    }
                    ignored = Some(d.span);
                    // What a shorthand sets of it that does animate is kept.
                    let parts = match name.to_ascii_lowercase().as_str() {
                        "background" => Some("the color, images, positions and sizes"),
                        "mask" => Some("the image, its position and its size"),
                        "border-image" => Some("the source"),
                        _ => None,
                    };
                    let message = match parts {
                        Some(parts) => {
                            format!("of `{name}`, a keyframe sets only {parts}: the rest doesn't animate in Ruin")
                        }
                        None => format!("`{name}` doesn't animate in Ruin; a keyframe can't set it"),
                    };
                    diags.push(Diagnostic::warning("not-animated", source, d.span, message).with_help(animated_help()));
                }
            }
        }
        let declarations: Arc<[_]> = kept.into();
        for offset in offsets {
            frames.push(Keyframe {
                offset,
                declarations: declarations.clone(),
                easing: easing.clone(),
            });
        }
    }
    Some(Keyframes {
        media: None,
        layer: None,
        name: Arc::from(name),
        #[cfg(feature = "inspect")]
        source: crate::style::animation::KeyframeSource {
            source,
            span: at(Span {
                start: span.start,
                end: toks.last().map_or(span.end, |t| t.span.end),
            }),
            frames: frames.clone().into(),
        },
        frames,
    })
}

/// The addresses in the keyframes' values that wait for a variable, made the page's: a value a running animation works
/// out isn't known to be from the sheet at `sheet` any more.
pub(super) fn own_addresses(k: &mut Keyframes, sheet: &str) {
    for frame in &mut k.frames {
        let own = |d: &Declaration| match &d.decl {
            Decl::Pending { name, value } => match crate::style::address::rewrite(value, sheet) {
                std::borrow::Cow::Borrowed(_) => None,
                std::borrow::Cow::Owned(value) => Some(Decl::Pending {
                    name,
                    value: value.into(),
                }),
            },
            _ => None,
        };
        if frame.declarations.iter().any(|d| own(d).is_some()) {
            let decls = frame.declarations.iter().map(|d| Declaration {
                decl: own(d).unwrap_or_else(|| d.decl.clone()),
                ..d.clone()
            });
            frame.declarations = decls.collect();
        }
    }
}

/// What Ruin animates, for a diagnostic's help.
pub(super) fn animated_help() -> String {
    let names: Vec<_> = crate::style::transition::Animatable::ALL
        .iter()
        .map(|p| p.name())
        .collect();
    format!(
        "Ruin animates {}, `font-size`, `font-weight`, `font-style`, `font-width`, `font-variation-settings`, `-ruin-layout` (where its box is laid out, in a transition), `display` and `visibility` (in a transition too) and custom properties (`--name`, registered with @property to interpolate)",
        names.join(", ")
    )
}
