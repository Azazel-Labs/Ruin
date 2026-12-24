//! Parsing how an element shows its images: `object-fit`, `object-position`, `image-rendering` and
//! `image-orientation`.

use super::*;

/// Parses image property `name` into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    out.push(match name {
        "object-fit" => Decl::ObjectFit(object_fit(i).ok_or(None)?),
        "object-position" => Decl::ObjectPosition(position(i).ok_or(None)?),
        "image-rendering" => Decl::ImageRendering(match i.ident().map(lowercase).as_deref() {
            Some("auto") | Some("smooth") | Some("high-quality") | Some("optimizequality") => ImageRendering::Auto,
            Some("crisp-edges") | Some("optimizespeed") => ImageRendering::CrispEdges,
            Some("pixelated") => ImageRendering::Pixelated,
            _ => return Err(None),
        }),
        _ => {
            if i.eat_ident("from-image") {
                Decl::ImageOrientation(ImageOrientation::FromImage)
            } else if i.eat_ident("none") {
                Decl::ImageOrientation(ImageOrientation::None)
            } else if i.angle().is_some() || i.eat_ident("flip") {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "turning an image by an angle or flipping it is deprecated in CSS; use `transform`",
                }));
            } else {
                return Err(None);
            }
        }
    });
    Ok(())
}

/// `object-fit`: `fill | none | [contain | cover] || scale-down`.
fn object_fit(i: &mut Input<'_, '_>) -> Option<ObjectFit> {
    let first = i.ident().map(lowercase)?;
    match first.as_ref() {
        "fill" => return Some(ObjectFit::Fill),
        "none" => return Some(ObjectFit::None),
        _ => {}
    }
    let second = i.ident().map(lowercase);
    let (mut size, mut down) = (None, false);
    for word in std::iter::once(first.as_ref()).chain(second.as_deref()) {
        match word {
            "contain" | "cover" if size.is_none() => size = Some(word == "cover"),
            "scale-down" if !down => down = true,
            _ => return None,
        }
    }
    Some(match (size, down) {
        (Some(false), false) => ObjectFit::Contain,
        (Some(true), false) => ObjectFit::Cover,
        (Some(true), true) => ObjectFit::CoverScaleDown,
        _ => ObjectFit::ScaleDown,
    })
}
