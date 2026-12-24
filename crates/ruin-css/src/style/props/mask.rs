//! Parsing the mask properties: `mask` and its longhands, and `mask-type`. Sprig masks with one layer.

use super::*;
use crate::style::position::background_position;

/// Parses mask property `name` into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    if name != "mask" && name != "mask-image" && name != "mask-type" && i.ends_in_comma() {
        return Err(None);
    }
    match name {
        "mask" => shorthand(i, out)?,
        "mask-image" => out.push(Decl::Mask(mask(i)?)),
        "mask-type" => out.push(Decl::MaskType(match i.ident().map(lowercase).as_deref() {
            Some("luminance") => MaskType::Luminance,
            Some("alpha") => MaskType::Alpha,
            _ => return Err(None),
        })),
        "mask-position" => out.push(Decl::MaskPosition(one(i, background_position)?)),
        "mask-size" => out.push(Decl::MaskSize(one(i, bg_size)?)),
        "mask-repeat" => out.push(Decl::MaskRepeat(one(i, bg_repeat)?)),
        "mask-origin" => out.push(Decl::MaskOrigin(one(i, |i| mask_box(i, false))?)),
        "mask-clip" => out.push(Decl::MaskClip(one(i, |i| mask_box(i, true))?)),
        "mask-mode" => out.push(Decl::MaskMode(one(i, mode)?)),
        "mask-composite" => out.push(Decl::MaskComposite(one(i, composite)?)),
        _ => return Err(None),
    }
    Ok(())
}

/// The one value of a longhand, which must be all there is: more layers are an error saying Sprig masks with one.
fn one<T>(i: &mut Input<'_, '_>, read: impl FnOnce(&mut Input<'_, '_>) -> Option<T>) -> Result<T, Option<DeclError>> {
    let v = read(i).ok_or(None)?;
    if i.eat(Tok::Comma) {
        return Err(Some(DeclError::UnsupportedValue {
            reason: "Sprig masks with one layer",
        }));
    }
    if !i.at_end() {
        return Err(None);
    }
    Ok(v)
}

/// A `<geometry-box>`, or with `clip`, `no-clip` too.
fn mask_box(i: &mut Input<'_, '_>, clip: bool) -> Option<MaskBox> {
    let at = i.clone();
    let b = match lowercase(i.ident()?).as_ref() {
        "border-box" => MaskBox::Border,
        "padding-box" => MaskBox::Padding,
        "content-box" => MaskBox::Content,
        "fill-box" => MaskBox::Fill,
        "stroke-box" => MaskBox::Stroke,
        "view-box" => MaskBox::View,
        "no-clip" if clip => MaskBox::NoClip,
        _ => {
            *i = at;
            return None;
        }
    };
    Some(b)
}

fn mode(i: &mut Input<'_, '_>) -> Option<MaskMode> {
    let at = i.clone();
    let m = match lowercase(i.ident()?).as_ref() {
        "match-source" => MaskMode::MatchSource,
        "alpha" => MaskMode::Alpha,
        "luminance" => MaskMode::Luminance,
        _ => {
            *i = at;
            return None;
        }
    };
    Some(m)
}

fn composite(i: &mut Input<'_, '_>) -> Option<MaskComposite> {
    let at = i.clone();
    let c = match lowercase(i.ident()?).as_ref() {
        "add" => MaskComposite::Add,
        "subtract" => MaskComposite::Subtract,
        "intersect" => MaskComposite::Intersect,
        "exclude" => MaskComposite::Exclude,
        _ => {
            *i = at;
            return None;
        }
    };
    Some(c)
}

/// `mask`: an image, its position (and a size after a `/`), its repeat, its boxes (one for both, or the origin
/// then the clip), its composite and its mode, in any order; the rest set to their initial values.
fn shorthand(i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let mut image = None;
    let mut layer = MaskLayer::default();
    let (mut at, mut repeat, mut boxes, mut comp, mut how) = (false, false, Vec::new(), false, false);
    while !i.at_end() {
        if i.eat(Tok::Comma) {
            return Err(Some(DeclError::UnsupportedValue {
                reason: "Sprig masks with one layer",
            }));
        }
        if image.is_none() && starts_image(i) {
            image = Some(mask(i)?);
        } else if !at && let Some(p) = background_position(i) {
            (layer.position, at) = (p, true);
            if i.eat(Tok::Delim('/')) {
                layer.size = bg_size(i).ok_or(None)?;
            }
        } else if !repeat && let Some(r) = bg_repeat(i) {
            (layer.repeat, repeat) = (r, true);
        } else if boxes.len() < 2
            && let Some(b) = mask_box(i, !boxes.is_empty())
        {
            boxes.push(b);
        } else if !comp && let Some(c) = composite(i) {
            (layer.composite, comp) = (c, true);
        } else if !how && let Some(m) = mode(i) {
            (layer.mode, how) = (m, true);
        } else if boxes.len() == 1 && i.eat_ident("no-clip") {
            boxes.push(MaskBox::NoClip);
        } else {
            return Err(None);
        }
    }
    if let Some(&b) = boxes.first() {
        layer.origin = b;
        layer.clip = *boxes.get(1).unwrap_or(&b);
    }
    out.push(Decl::Mask(image.unwrap_or(MaskValue::None)));
    out.push(Decl::MaskPosition(layer.position));
    out.push(Decl::MaskSize(layer.size));
    out.push(Decl::MaskRepeat(layer.repeat));
    out.push(Decl::MaskOrigin(layer.origin));
    out.push(Decl::MaskClip(layer.clip));
    out.push(Decl::MaskMode(layer.mode));
    out.push(Decl::MaskComposite(layer.composite));
    Ok(())
}

/// Whether a mask image (`none`, a `url()` or a gradient) is next.
fn starts_image(i: &mut Input<'_, '_>) -> bool {
    match i.peek() {
        Some(Tok::Ident(s)) => crate::style::token::name_eq(s, "none"),
        Some(Tok::Url(_)) => true,
        Some(Tok::Function(f)) => crate::style::token::name_eq(f, "url") || lowercase(f).ends_with("gradient"),
        _ => false,
    }
}
