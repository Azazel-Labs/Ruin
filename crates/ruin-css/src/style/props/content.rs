//! `content`: what a generated box holds, and what a screen reader says for it.

use super::*;

pub(super) fn parse(i: &mut Input<'_, '_>) -> Result<Content, Option<DeclError>> {
    Ok(if i.eat_ident("normal") {
        Content::Normal
    } else if i.eat_ident("none") {
        Content::None
    } else {
        let mut parts = Vec::new();
        while let Some(t) = i.peek() {
            match t {
                Tok::Str(s) => {
                    i.pos += 1;
                    parts.push(ContentPart::Text(unescape(s).into()));
                }
                // What a screen reader says in place of what came before.
                Tok::Delim('/') if !parts.is_empty() => {
                    i.pos += 1;
                    if parts.contains(&ContentPart::Alt) || i.at_end() {
                        return Err(None);
                    }
                    parts.push(ContentPart::Alt);
                }
                Tok::Function(f) if crate::style::token::name_eq(f, "attr") => {
                    i.pos += 1;
                    let mut args = i.args().ok_or(None)?;
                    let name = args.ident().ok_or(None)?;
                    if !args.at_end() {
                        return Err(None);
                    }
                    parts.push(ContentPart::Attr(lowercase(name).as_str().into()));
                }
                Tok::Ident(q) if !parts.contains(&ContentPart::Alt) => {
                    use crate::style::quotes::Quote;
                    let q = match lowercase(q).as_str() {
                        "open-quote" => Quote::Open,
                        "close-quote" => Quote::Close,
                        "no-open-quote" => Quote::NoOpen,
                        "no-close-quote" => Quote::NoClose,
                        _ => return Err(None),
                    };
                    i.pos += 1;
                    parts.push(ContentPart::Quote(q));
                }
                Tok::Function(f)
                    if crate::style::token::name_eq(f, "counter") || crate::style::token::name_eq(f, "counters") =>
                {
                    i.pos += 1;
                    let mut args = i.args().ok_or(None)?;
                    parts.push(ContentPart::Counter(counters::reference(
                        &mut args,
                        crate::style::token::name_eq(f, "counters"),
                    )?));
                }
                // A screen reader has no use for one.
                _ if !parts.contains(&ContentPart::Alt) => {
                    parts.push(ContentPart::Image(image_set::image(i)?.ok_or(None)?.into()));
                }
                _ => return Err(None),
            }
        }
        if parts.is_empty() {
            return Err(None);
        }
        Content::Parts(parts.into())
    })
}

/// `content` as an element computes it: its images as a screen of `density` shows them, their lengths in pixels.
pub(super) fn computed(content: &Content, density: f32, ctx: &LengthCtx) -> Content {
    match content {
        Content::Parts(parts) if parts.iter().any(|p| matches!(p, ContentPart::Image(_))) => Content::Parts(
            parts
                .iter()
                .map(|p| match p {
                    ContentPart::Image(image) => ContentPart::Image(Arc::new(lists::computed(image, density, ctx))),
                    p => p.clone(),
                })
                .collect(),
        ),
        c => c.clone(),
    }
}
