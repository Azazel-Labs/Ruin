//! Parsing the mask properties: `mask` and its longhands, lists with an entry for each layer, and `mask-type`.

use super::*;
use crate::style::position::background_position;

const REPEAT: [BgRepeat; 2] = [BgRepeat::Repeat; 2];

/// Parses mask property `name` into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    if name != "mask" && name != "mask-image" && name != "mask-type" && i.ends_in_comma() {
        return Err(None);
    }
    match name {
        "mask" => shorthand(i, out)?,
        "mask-image" => {
            let mut all = Vec::new();
            while !i.at_end() {
                let mut part = i.until_comma();
                all.push(image(&mut part)?.ok_or(None)?);
                if !part.at_end() {
                    return Err(None);
                }
            }
            out.push(Decl::MaskImage(layers(all).ok_or(None)?));
        }
        "mask-type" => out.push(Decl::MaskType(match i.ident().map(lowercase).as_deref() {
            Some("luminance") => MaskType::Luminance,
            Some("alpha") => MaskType::Alpha,
            _ => return Err(None),
        })),
        "mask-position" => out.push(Decl::MaskPosition(list(i, BG_ORIGIN, background_position)?)),
        "mask-size" => out.push(Decl::MaskSize(list(i, BgSize::AUTO, bg_size)?)),
        "mask-repeat" => out.push(Decl::MaskRepeat(list(i, REPEAT, bg_repeat)?)),
        "mask-origin" => out.push(Decl::MaskOrigin(list(i, MaskBox::Border, |i| mask_box(i, false))?)),
        "mask-clip" => out.push(Decl::MaskClip(list(i, MaskBox::Border, |i| mask_box(i, true))?)),
        "mask-mode" => out.push(Decl::MaskMode(list(i, MaskMode::MatchSource, mode)?)),
        "mask-composite" => out.push(Decl::MaskComposite(list(i, MaskComposite::Add, composite)?)),
        _ => return Err(None),
    }
    Ok(())
}

/// A longhand's entries, separated by commas; `None` when all are `initial`.
fn list<T: PartialEq>(
    i: &mut Input<'_, '_>,
    initial: T,
    mut read: impl FnMut(&mut Input<'_, '_>) -> Option<T>,
) -> Result<Option<Arc<[T]>>, Option<DeclError>> {
    let mut all = Vec::new();
    while !i.at_end() {
        let mut part = i.until_comma();
        all.push(read(&mut part).ok_or(None)?);
        if !part.at_end() {
            return Err(None);
        }
    }
    Ok(layer_list(all, initial))
}

/// `mask-image`'s layers: `None` in it when they're all `none`, and `None` when there are none at all.
#[allow(clippy::option_option)]
fn layers(all: Vec<MaskImage>) -> Option<Option<Arc<[MaskImage]>>> {
    let masked = all.iter().any(|l| *l != MaskImage::None);
    (!all.is_empty()).then(|| masked.then(|| all.into()))
}

/// A layer's image, if one is next: `none`, an svg `mask` by its id, a picture, a gradient or an `image-set()`.
fn image(i: &mut Input<'_, '_>) -> Result<Option<MaskImage>, Option<DeclError>> {
    if i.eat_ident("none") {
        return Ok(Some(MaskImage::None));
    }
    Ok(image_set::image(i)?.map(|image| match &image {
        BgImage::Url(src) if src.starts_with('#') => MaskImage::Element(src[1..].into()),
        _ => MaskImage::Image(image),
    }))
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

/// `mask`: layers, each an image, its position (and a size after a `/`), its repeat, its boxes (one for both, or the
/// origin then the clip), its composite and its mode, in any order; the rest set to their initial values.
fn shorthand(i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    if i.ends_in_comma() {
        return Err(None);
    }
    let (mut images, mut all) = (Vec::new(), Vec::new());
    while !i.at_end() {
        let mut part = i.until_comma();
        if part.at_end() {
            return Err(None);
        }
        let (image, layer) = shorthand_layer(&mut part)?;
        images.push(image);
        all.push(layer);
    }
    out.push(Decl::MaskImage(layers(images).ok_or(None)?));
    fn each<T: PartialEq>(all: &[MaskLayer], initial: T, of: impl Fn(&MaskLayer) -> T) -> Option<Arc<[T]>> {
        layer_list(all.iter().map(of).collect(), initial)
    }
    out.push(Decl::MaskPosition(each(&all, BG_ORIGIN, |l| l.position)));
    out.push(Decl::MaskSize(each(&all, BgSize::AUTO, |l| l.size)));
    out.push(Decl::MaskRepeat(each(&all, REPEAT, |l| l.repeat)));
    out.push(Decl::MaskOrigin(each(&all, MaskBox::Border, |l| l.origin)));
    out.push(Decl::MaskClip(each(&all, MaskBox::Border, |l| l.clip)));
    out.push(Decl::MaskMode(each(&all, MaskMode::MatchSource, |l| l.mode)));
    out.push(Decl::MaskComposite(each(&all, MaskComposite::Add, |l| l.composite)));
    Ok(())
}

/// One of the shorthand's layers, all of `i`.
fn shorthand_layer(i: &mut Input<'_, '_>) -> Result<(MaskImage, MaskLayer), Option<DeclError>> {
    let mut found = None;
    let mut layer = MaskLayers::default().layer(0);
    let (mut at, mut repeat, mut boxes, mut comp, mut how) = (false, false, Vec::new(), false, false);
    let mut no_clip = false;
    while !i.at_end() {
        if found.is_none()
            && let Some(of) = image(i)?
        {
            found = Some(of);
        } else if !at && let Some(p) = background_position(i) {
            (layer.position, at) = (p, true);
            if i.eat(Tok::Delim('/')) {
                layer.size = bg_size(i).ok_or(None)?;
            }
        } else if !repeat && let Some(r) = bg_repeat(i) {
            (layer.repeat, repeat) = (r, true);
        } else if boxes.len() + usize::from(no_clip) < 2
            && let Some(b) = mask_box(i, !no_clip)
        {
            match b {
                MaskBox::NoClip => no_clip = true,
                b => boxes.push(b),
            }
        } else if !comp && let Some(c) = composite(i) {
            (layer.composite, comp) = (c, true);
        } else if !how && let Some(m) = mode(i) {
            (layer.mode, how) = (m, true);
        } else {
            return Err(None);
        }
    }
    if let Some(&b) = boxes.first() {
        layer.origin = b;
        layer.clip = *boxes.get(1).unwrap_or(&b);
    }
    if no_clip {
        layer.clip = MaskBox::NoClip;
    }
    Ok((found.unwrap_or(MaskImage::None), layer))
}
