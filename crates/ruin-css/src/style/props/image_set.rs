//! Parsing images: `url()`s, gradients and `image-set()`s, and picking a set's image for the screen.
use super::*;
use crate::style::computed::{MaskImage, ShapeOutside};
use crate::style::token::name_eq;

type Parsed<T> = Result<T, Option<DeclError>>;

/// An image source: `none`, or an image.
pub(crate) fn take_image(i: &mut Input<'_, '_>) -> Parsed<Option<Option<BgImage>>> {
    if i.eat_ident("none") {
        return Ok(Some(None));
    }
    Ok(image(i)?.map(Some))
}

/// An image, if one is next: a file's `url()`, a gradient or an `image-set()`.
pub(super) fn image(i: &mut Input<'_, '_>) -> Parsed<Option<BgImage>> {
    if let Some(Tok::Function(f)) = i.peek()
        && (name_eq(f, "image-set") || name_eq(f, "-webkit-image-set"))
    {
        i.next();
        return Ok(Some(BgImage::Set(options(&mut i.args().ok_or(None)?)?)));
    }
    let image = single(i)?;
    if matches!(&image, Some(BgImage::Url(src)) if src.is_empty()) {
        return Err(None);
    }
    Ok(image)
}

/// A file's `url()`, which may be empty, or a gradient.
fn single(i: &mut Input<'_, '_>) -> Parsed<Option<BgImage>> {
    if let Some(url) = take_url(i) {
        return Ok(Some(BgImage::Url(url?.into())));
    }
    if let Some(Tok::Function(f)) = i.peek()
        && lowercase(f).ends_with("gradient")
    {
        i.next();
        let g = gradient(f, &mut i.args().ok_or(None)?).ok_or(None)?;
        return Ok(Some(BgImage::Gradient(g)));
    }
    Ok(None)
}

/// What's in an `image-set()`: images with commas between them, each a `url()`, its address as a string or a gradient,
/// then the density it's for (1 if it isn't said) and its `type()`, in either order.
fn options(i: &mut Input<'_, '_>) -> Parsed<Arc<[ImageOption]>> {
    if i.at_end() || i.ends_in_comma() {
        return Err(None);
    }
    let mut all = Vec::new();
    while !i.at_end() {
        let mut part = i.until_comma();
        let image = if let Some(Tok::Str(s)) = part.peek() {
            part.next();
            BgImage::Url(crate::style::address::here(unescape(s).into()).into())
        } else {
            single(&mut part)?.ok_or(None)?
        };
        let (mut density, mut readable) = (None, None);
        while !part.at_end() {
            match part.peek() {
                Some(Tok::Function(f)) if name_eq(f, "type") && readable.is_none() => {
                    part.next();
                    let mut args = part.args().ok_or(None)?;
                    let Some(Tok::Str(s)) = args.next() else {
                        return Err(None);
                    };
                    if !args.at_end() {
                        return Err(None);
                    }
                    readable = Some(reads(&unescape(s)));
                }
                // Only math can come to less than 0, and `infinite` is a screen's alone.
                Some(Tok::Dimension(v, _)) if v < 0.0 => return Err(None),
                Some(Tok::Ident(_)) => return Err(None),
                _ if density.is_none() => {
                    density = Some(crate::style::media::resolution(&mut part).ok_or(None)?);
                }
                _ => return Err(None),
            }
        }
        all.push(ImageOption::new(
            image,
            density.unwrap_or(1.0),
            readable.unwrap_or(true),
        ));
    }
    Ok(all.into())
}

/// Whether Ruin reads images of MIME type `mime`.
fn reads(mime: &str) -> bool {
    let name = mime.split(';').next().unwrap_or_default().trim();
    let jpeg = ["image/jpeg", "image/jpg"];
    if cfg!(not(feature = "jpeg")) && jpeg.iter().any(|j| name.eq_ignore_ascii_case(j)) {
        return false;
    }
    [
        "image/png",
        "image/apng",
        "image/jpeg",
        "image/jpg",
        "image/gif",
        "image/webp",
        "image/svg+xml",
        "image/ktx2",
        "image/vnd-ms.dds",
    ]
    .iter()
    .any(|known| name.eq_ignore_ascii_case(known))
}

/// Whether a declaration's computed value depends on the screen's density: it has an `image-set()`, or puts edges on whole pixels.
pub(crate) fn uses_density(d: &Decl) -> bool {
    let set = |image: &BgImage| matches!(image, BgImage::Set(_));
    match d {
        Decl::BackgroundImage(Some(layers)) => layers.iter().any(set),
        Decl::MaskImage(Some(layers)) => layers.iter().any(|l| matches!(l, MaskImage::Image(i) if set(i))),
        Decl::BorderImageSource(Some(image)) | Decl::ListStyleImage(Some(image)) => set(image),
        Decl::Content(content) => content.images().any(|i| set(i)),
        Decl::FloatShape(ShapeDecl::Outside(ShapeOutside::Image(image))) => set(image),
        Decl::BoxRendering(v) => *v == BoxRendering::CrispEdges,
        _ => false,
    }
}

/// Background layers as a screen of `density` shows them.
pub(super) fn picked_layers(layers: &Option<Arc<[BgImage]>>, density: f32) -> Option<Arc<[BgImage]>> {
    let layers = layers.as_ref()?;
    if !layers.iter().any(|l| matches!(l, BgImage::Set(_))) {
        return Some(layers.clone());
    }
    Some(layers.iter().map(|l| l.picked(density)).collect())
}

/// Mask layers as a screen of `density` shows them.
pub(super) fn picked_masks(layers: &Option<Arc<[MaskImage]>>, density: f32) -> Option<Arc<[MaskImage]>> {
    let set = |l: &MaskImage| matches!(l, MaskImage::Image(BgImage::Set(_)));
    let layers = layers.as_ref()?;
    if !layers.iter().any(set) {
        return Some(layers.clone());
    }
    let picked = layers.iter().map(|l| match l {
        MaskImage::Image(i) => MaskImage::Image(i.picked(density)),
        l => l.clone(),
    });
    Some(picked.collect())
}
