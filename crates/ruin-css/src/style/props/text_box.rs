//! `text-box`, `text-box-trim` and `text-box-edge`.

use super::*;

pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let mut words = Vec::new();
    while !i.at_end() {
        words.push(lowercase(i.ident().ok_or(None)?));
    }
    let words: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    match name {
        "text-box-trim" => match words[..] {
            [w] => out.push(Decl::TextBoxTrim(trim(w).ok_or(None)?)),
            _ => return Err(None),
        },
        "text-box-edge" => out.push(Decl::TextBoxEdge(match words[..] {
            ["auto"] => TextBoxEdge::default(),
            _ => edges(&words).ok_or(None)?,
        })),
        _ => {
            // `normal`, or a trim and edges in either order: a trim left out is `trim-both`, edges left out `auto`.
            let (t, e) = match words[..] {
                ["normal"] => (TextBoxTrim::None, TextBoxEdge::default()),
                [] => return Err(None),
                [first, ref rest @ ..] if trim(first).is_some() => (trim(first).ok_or(None)?, rest_edges(rest)?),
                [ref rest @ .., last] if trim(last).is_some() => (trim(last).ok_or(None)?, rest_edges(rest)?),
                _ => (TextBoxTrim::TrimBoth, rest_edges(&words)?),
            };
            out.push(Decl::TextBoxTrim(t));
            out.push(Decl::TextBoxEdge(e));
        }
    }
    Ok(())
}

/// The shorthand's edges: `auto` for none.
fn rest_edges(words: &[&str]) -> Result<TextBoxEdge, Option<DeclError>> {
    match words {
        [] | ["auto"] => Ok(TextBoxEdge::default()),
        _ => edges(words).ok_or(None),
    }
}

fn trim(w: &str) -> Option<TextBoxTrim> {
    Some(match w {
        "none" => TextBoxTrim::None,
        "trim-start" => TextBoxTrim::TrimStart,
        "trim-end" => TextBoxTrim::TrimEnd,
        "trim-both" => TextBoxTrim::TrimBoth,
        _ => return None,
    })
}

/// `<text-edge>`: an over edge and an under edge, or one keyword that is both (`text`, `ideographic`,
/// `ideographic-ink` and Ruin's `ink`; `cap`, `ex` and `alphabetic` are one side's only).
fn edges(words: &[&str]) -> Option<TextBoxEdge> {
    let either = |w: &str| match w {
        "text" => Some(TextEdge::Text),
        "ideographic" => Some(TextEdge::Ideographic),
        "ideographic-ink" => Some(TextEdge::IdeographicInk),
        "ink" => Some(TextEdge::Ink),
        _ => None,
    };
    let over = |w: &str| {
        either(w).or(match w {
            "cap" => Some(TextEdge::Cap),
            "ex" => Some(TextEdge::Ex),
            _ => None,
        })
    };
    let under = |w: &str| either(w).or((w == "alphabetic").then_some(TextEdge::Alphabetic));
    match *words {
        [w] => either(w).map(|e| TextBoxEdge { over: e, under: e }),
        [o, u] => Some(TextBoxEdge {
            over: over(o)?,
            under: under(u)?,
        }),
        _ => None,
    }
}
