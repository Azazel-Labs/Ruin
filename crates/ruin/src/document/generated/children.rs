//! Contents of generated boxes. Image markers are real inline boxes with the shared image painter.
use super::*;
use crate::style::computed::{ComputedStyle, Display};
use crate::style::values::{BgImage, BgRepeat, Length, Size};

pub(super) fn image(style: &ComputedStyle, media: &Media, old: Option<&ComputedStyle>) -> Option<ComputedStyle> {
    let image = style.marker_image.as_deref()?;
    let (w, h) = match image {
        // An image without a size of its own fits in a 1em square.
        BgImage::Url(_) | BgImage::Set(_) => {
            let (src, density) = image.picture()?;
            (media.sprite(src, style.image_orientation)?)
                .size_at(density, (style.font_size, style.font_size))
                .unwrap_or((style.font_size, style.font_size))
        }
        BgImage::Gradient(_) => (style.font_size, style.font_size),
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

pub(super) fn sync(
    tree: &mut Tree,
    atoms: &mut Atoms,
    styles: &mut Styles,
    node: NodeId,
    text: &str,
    image: Option<&ComputedStyle>,
    changed: &mut Option<Changed<'_>>,
) {
    let first = tree.node(node).first_child();
    let was_image = first.is_some_and(|n| tree.element(n).is_some());
    // Keep image identities across resource replacements; rebuild only when the content kind changes.
    if was_image != image.is_some() {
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
    let mut text_node = tree.node(node).first_child();
    if let Some(style) = image {
        let image_node = if let Some(n) = text_node {
            n
        } else {
            let n = tree.create(
                NodeKind::Element(Element::new(atoms.intern("::marker-image"))),
                Span::default(),
            );
            tree.append(node, n);
            if let Some(c) = changed.as_mut() {
                c.splices.parent(node);
            }
            n
        };
        let (differs, layout, recolor) = styles.set_own(image_node, style);
        if let Some(c) = changed.as_mut().filter(|_| differs) {
            c.changes.push(StyleChange {
                node: image_node,
                layout,
                recolor,
            });
        }
        text_node = tree.node(image_node).next_sibling();
    }
    if let Some(n) = text_node.filter(|_| text.is_empty()) {
        styles.forget(n);
        tree.remove(n);
        if let Some(c) = changed.as_mut() {
            c.splices.removed.push(n);
            c.splices.parent(node);
        }
    } else if text_node.is_none() && !text.is_empty() {
        let t = tree.create(NodeKind::Text(text.into()), Span::default());
        tree.append(node, t);
        if let Some(c) = changed.as_mut() {
            c.splices.parent(node);
        }
    } else if let Some(n) = text_node
        && let Some(NodeKind::Text(old)) = tree.get_mut(n).map(|t| &mut t.kind)
        && old.as_str() != text
    {
        *old = text.into();
        if let Some(c) = changed.as_mut() {
            c.texts.push(n);
        }
    }
}
