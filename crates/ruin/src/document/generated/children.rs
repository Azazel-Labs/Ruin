//! Contents of generated boxes: runs of text, and images on the same lines, which are real inline boxes with the shared
//! image painter.
use super::*;
use crate::style::computed::{ComputedStyle, Display};
use crate::style::values::{BgImage, BgRepeat, Length, Size};

/// What an image is among, which says how big one is that has no size of its own.
#[derive(Clone, Copy)]
pub(super) enum Among {
    /// List markers: it fits in a square of 1em.
    Markers,
    /// The parts of `content`: it's as big as any replaced element, 300 by 150.
    Parts,
}

/// The style of the box that shows `image` in a generated box styled `style`; `None` for a file that isn't loaded.
/// `old` is what it had.
pub(super) fn image(
    style: &ComputedStyle,
    image: &BgImage,
    among: Among,
    media: &Media,
    old: Option<&ComputedStyle>,
) -> Option<ComputedStyle> {
    let room = match among {
        Among::Markers => (style.font_size, style.font_size),
        Among::Parts => (300.0, 150.0),
    };
    let (w, h) = match image {
        BgImage::Url(_) | BgImage::Set(_) => {
            let (src, density) = image.picture()?;
            (media.sprite(src, style.image_orientation)?)
                .size_at(density, room)
                .unwrap_or(room)
        }
        BgImage::Gradient(_) => room,
    };
    let mut s = ComputedStyle::inherit(style);
    s.display = Display::InlineBlock;
    s.width = Size::Length(Length::Px(w));
    s.height = Size::Length(Length::Px(h));
    s.background_image = old
        .and_then(|s| s.background_image.as_ref())
        .filter(|layers| layers.first() == Some(image))
        .cloned()
        .or_else(|| Some(vec![image.clone()].into()));
    s.background_repeat = old
        .and_then(|s| s.background_repeat.clone())
        .or_else(|| Some(vec![[BgRepeat::NoRepeat; 2]].into()));
    Some(s)
}

/// The style of the image at `at`, from 0, among those that generated box `have` shows.
pub(super) fn old<'s>(tree: &Tree, styles: &'s Styles, have: Option<NodeId>, at: usize) -> Option<&'s ComputedStyle> {
    let mut images = tree.children(have?).filter(|&n| tree.element(n).is_some());
    styles.get(images.nth(at)?)
}

/// `text`, which generated box `have` styled `style` is to show, without the images that aren't loaded: the styles of
/// the others go in `images`.
pub(super) fn with_images(
    tree: &Tree,
    styles: &Styles,
    (have, style): (Option<NodeId>, &ComputedStyle),
    text: String,
    media: &Media,
    images: &mut Vec<ComputedStyle>,
) -> String {
    let mut all = style.content.images().peekable();
    if all.peek().is_none() {
        return text;
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == IMAGE
            && let Some(which) = all.next()
        {
            let old = old(tree, styles, have, images.len());
            match image(style, which, Among::Parts, media, old) {
                Some(s) => images.push(s),
                None => continue,
            }
        }
        out.push(c);
    }
    out
}

/// A run of text in a generated box, or one of its images.
enum Piece<'a> {
    Text(&'a str),
    Image,
}

/// The pieces of `text`, in order.
fn pieces(text: &str) -> impl Iterator<Item = Piece<'_>> {
    text.split_inclusive(IMAGE).flat_map(|run| {
        let (text, image) = match run.strip_suffix(IMAGE) {
            Some(text) => (text, Some(Piece::Image)),
            None => (run, None),
        };
        (!text.is_empty()).then_some(Piece::Text(text)).into_iter().chain(image)
    })
}

/// Makes what generated box `node` holds `text`, with a box styled as each of `images` where it has an [`IMAGE`].
pub(super) fn sync(
    tree: &mut Tree,
    atoms: &mut Atoms,
    styles: &mut Styles,
    node: NodeId,
    text: &str,
    images: &[ComputedStyle],
    changed: &mut Option<Changed<'_>>,
) {
    // What it holds keeps its identity, so an image that's replaced or a text that changes is no more than that: it's
    // made anew only when it's other pieces.
    let same = {
        let mut have = tree.children(node).map(|n| tree.element(n).is_some());
        pieces(text).all(|p| have.next() == Some(matches!(p, Piece::Image))) && have.next().is_none()
    };
    if !same {
        while let Some(n) = tree.node(node).first_child() {
            for d in tree.descendants(n) {
                styles.forget(d);
                if let Some(c) = changed.as_mut() {
                    c.splices.removed.push(d);
                }
            }
            tree.remove(n);
        }
        if let Some(c) = changed.as_mut() {
            c.splices.parent(node);
        }
    }
    let mut next = tree.node(node).first_child();
    let mut images = images.iter();
    for piece in pieces(text) {
        let n = match (next, &piece) {
            (Some(n), _) => n,
            (None, _) => {
                let kind = match piece {
                    Piece::Text(text) => NodeKind::Text(text.into()),
                    Piece::Image => NodeKind::Element(Element::new(atoms.intern("::image"))),
                };
                let n = tree.create(kind, Span::default());
                tree.append(node, n);
                n
            }
        };
        next = tree.node(n).next_sibling();
        match piece {
            Piece::Image => {
                let Some(style) = images.next() else { continue };
                let (differs, layout, recolor) = styles.set_own(n, style);
                if let Some(c) = changed.as_mut().filter(|_| differs) {
                    c.changes.push(StyleChange {
                        node: n,
                        layout,
                        recolor,
                    });
                }
            }
            Piece::Text(text) => {
                if let Some(NodeKind::Text(old)) = tree.get_mut(n).map(|t| &mut t.kind)
                    && old.as_str() != text
                {
                    *old = text.into();
                    if let Some(c) = changed.as_mut() {
                        c.texts.push(n);
                    }
                }
            }
        }
    }
}
