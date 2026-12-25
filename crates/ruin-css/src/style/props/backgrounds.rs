//! Parsing the background properties a layer takes besides its image, position, size and repeat
//! (`background-clip`, `-origin`, `-attachment`, `-blend-mode`), and `background-position`'s two axes.

use super::*;
use crate::style::position::background_position_axis;

/// Parses `background` or `background-image` (`name`) into `out`.
pub(super) fn shorthand(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let push = |out: &mut Vec<Decl>, d: Decl| out.push(d);
    let shorthand = name == "background";
    // Layers split by commas, the first on top, each a gradient, an image's url() or `none`; `background`'s can also
    // have a position, a size after it and a repeat, and its last a color, or be only one.
    if i.ends_in_comma() {
        return Err(None);
    }
    let mut layers = Vec::new();
    let (mut positions, mut sizes, mut repeats) = (Vec::new(), Vec::new(), Vec::new());
    // Each layer's boxes and attachment, those with images and all of them.
    let (mut words, mut every_words) = (Vec::new(), Vec::new());
    let mut color = None;
    let mut last_image = false;
    while !i.at_end() {
        if color.is_some() {
            // Only the last layer has a color.
            return Err(None);
        }
        let mut part = i.until_comma();
        if part.at_end() {
            return Err(None);
        }
        let (mut image, mut at, mut size, mut repeat) = (None, None, None, None);
        let mut none = false;
        let mut layer_words = LayerWords::default();
        while !part.at_end() {
            if image.is_none() && !none && part.eat_ident("none") {
                none = true;
                continue;
            }
            if image.is_none()
                && !none
                && let Some(url) = take_url(&mut part)
            {
                let url = url?;
                if url.is_empty() {
                    return Err(None);
                }
                image = Some(BgImage::Url(url.into()));
                continue;
            }
            if let Some(Tok::Function(f)) = part.peek()
                && lowercase(f).ends_with("gradient")
                && image.is_none()
                && !none
            {
                part.next();
                let g = gradient(f, &mut part.args().ok_or(None)?).ok_or(None)?;
                image = Some(BgImage::Gradient(g));
                continue;
            }
            if !shorthand {
                return Err(None);
            }
            if at.is_none()
                && let Some(p) = background_position(&mut part)
            {
                at = Some(p);
                if part.eat(Tok::Delim('/')) {
                    size = Some(bg_size(&mut part).ok_or(None)?);
                }
            } else if repeat.is_none()
                && let Some(r) = bg_repeat(&mut part)
            {
                repeat = Some(r);
            } else if let Some(word) = layer_word(&mut part) {
                layer_words.take(word).ok_or(None)?;
            } else if color.is_none()
                && let Some(c) = part.color()
            {
                color = Some(c);
            } else {
                return Err(None);
            }
        }
        every_words.push(layer_words);
        last_image = image.is_some();
        // A layer with no image draws nothing, so it isn't kept. But the longhand's other lists still count it, and
        // an image given later (`background: repeat-x; background-image: url(a.png)`) takes the last one's place.
        if image.is_none() && !shorthand && !(i.at_end() && layers.is_empty()) {
            return Err(None);
        }
        if image.is_none() && layers.is_empty() && i.at_end() {
            positions.push(at.unwrap_or(BG_ORIGIN));
            sizes.push(size.unwrap_or(BgSize::AUTO));
            repeats.push(repeat.unwrap_or_default());
        }
        if let Some(g) = image {
            words.push(layer_words);
            layers.push(g);
            positions.push(at.unwrap_or(BG_ORIGIN));
            sizes.push(size.unwrap_or(BgSize::AUTO));
            repeats.push(repeat.unwrap_or_default());
        }
    }
    let none = layers.is_empty();
    push(out, Decl::BackgroundImage((!none).then(|| layers.into())));
    if shorthand {
        push(
            out,
            Decl::BackgroundColor(color.unwrap_or(ColorValue::Color(Color::TRANSPARENT))),
        );
        push(out, Decl::BackgroundPosition(layer_list(positions, BG_ORIGIN)));
        push(out, Decl::BackgroundSize(layer_list(sizes, BgSize::AUTO)));
        push(out, Decl::BackgroundRepeat(layer_list(repeats, [BgRepeat::Repeat; 2])));
        // The color is clipped as the last layer says: with no image there, one more entry, after the images'
        // (see `BgPlan::color_clip`).
        if !last_image {
            words.extend(every_words.last().copied());
        }
        push_layer_words(&words, out);
    }
    Ok(())
}

/// Parses background property `name` into `out`: a comma-separated list, one entry for each layer.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    if i.ends_in_comma() {
        return Err(None);
    }
    fn list<T: Copy + Default + PartialEq>(
        i: &mut Input<'_, '_>,
        mut one: impl FnMut(&mut Input<'_, '_>) -> Option<T>,
    ) -> Result<Option<Arc<[T]>>, Option<DeclError>> {
        let mut all = Vec::new();
        while !i.at_end() {
            let mut part = i.until_comma();
            all.push(one(&mut part).ok_or(None)?);
            if !part.at_end() {
                return Err(None);
            }
        }
        Ok(layer_list(all, T::default()))
    }
    fn keyword<T>(i: &mut Input<'_, '_>, of: impl Fn(&str) -> Option<T>) -> Option<T> {
        of(&lowercase(i.ident()?))
    }
    let decl = match name {
        "background-clip" => Decl::BackgroundClip(list(i, |i| keyword(i, BgClip::from_name))?),
        "background-origin" => Decl::BackgroundOrigin(list(i, |i| keyword(i, BgBox::from_name))?),
        "background-attachment" => Decl::BackgroundAttachment(list(i, |i| keyword(i, BgAttachment::from_name))?),
        "background-blend-mode" => Decl::BackgroundBlendMode(list(i, |i| {
            keyword(i, |name| {
                BlendMode::from_name(name).filter(|&m| m != BlendMode::PlusLighter)
            })
        })?),
        "background-position-x" | "background-position-y" => {
            let axis = usize::from(name.ends_with('y'));
            let mut all = Vec::new();
            while !i.at_end() {
                let mut part = i.until_comma();
                all.push(background_position_axis(&mut part, axis).ok_or(None)?);
                if !part.at_end() {
                    return Err(None);
                }
            }
            let list = layer_list(all, Length::Percent(0.0));
            if axis == 0 {
                Decl::BackgroundPositionX(list)
            } else {
                Decl::BackgroundPositionY(list)
            }
        }
        _ => return Err(None),
    };
    out.push(decl);
    Ok(())
}

/// Each layer's position `pairs` (`None` for the initial one) with axis `axis` of each replaced by `axis_list`'s
/// (`None` for the initial one), each list repeated as the layers take it: the result is as long as both lists'
/// least common multiple, so every layer finds both its values.
pub(super) fn with_axis(
    pairs: &Option<Arc<[(Length, Length)]>>,
    axis: usize,
    axis_list: &Option<Arc<[Length]>>,
) -> Option<Arc<[(Length, Length)]>> {
    let initial = [BG_ORIGIN];
    let pairs: &[(Length, Length)] = pairs.as_deref().unwrap_or(&initial);
    let zero = [Length::Percent(0.0)];
    let values: &[Length] = axis_list.as_deref().unwrap_or(&zero);
    let gcd = |mut a: usize, mut b: usize| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let n = pairs.len() / gcd(pairs.len(), values.len()) * values.len();
    let all = (0..n)
        .map(|k| {
            let (mut x, mut y) = pairs[k % pairs.len()];
            let v = values[k % values.len()];
            if axis == 0 {
                x = v;
            } else {
                y = v;
            }
            (x, y)
        })
        .collect();
    layer_list(all, BG_ORIGIN)
}

/// A keyword of a `background` shorthand's layer besides its image, position, size, repeat and color.
#[derive(Clone, Copy)]
pub(super) enum LayerWord {
    Box(BgClip),
    Attachment(BgAttachment),
}

/// Takes a `background` layer's box or attachment keyword, if `part` is at one.
pub(super) fn layer_word(part: &mut Input<'_, '_>) -> Option<LayerWord> {
    let Some(Tok::Ident(name)) = part.peek() else {
        return None;
    };
    let name = lowercase(name);
    let word = if let Some(clip) = BgClip::from_name(&name) {
        LayerWord::Box(clip)
    } else {
        LayerWord::Attachment(BgAttachment::from_name(&name)?)
    };
    part.next();
    Some(word)
}

/// One `background` layer's boxes and attachment, as its keywords give them.
#[derive(Clone, Copy, Default)]
pub(super) struct LayerWords {
    boxes: [Option<BgClip>; 2],
    attachment: Option<BgAttachment>,
}

impl LayerWords {
    /// Takes `word`, or `None` when the layer has one of its kind already.
    pub(super) fn take(&mut self, word: LayerWord) -> Option<()> {
        match word {
            LayerWord::Attachment(a) => self.attachment.replace(a).is_none().then_some(()),
            // `text` is only a clip: it comes last.
            LayerWord::Box(b) => match self.boxes {
                [None, _] => {
                    self.boxes[0] = Some(b);
                    Some(())
                }
                [Some(BgClip::Text), _] | [_, Some(_)] => None,
                [Some(_), None] => {
                    self.boxes[1] = Some(b);
                    Some(())
                }
            },
        }
    }

    /// Its `background-origin` and `background-clip`: one box is both, two are the origin then the clip.
    fn boxes(self) -> (BgBox, BgClip) {
        let as_box = |c: BgClip| match c {
            BgClip::BorderBox => BgBox::BorderBox,
            BgClip::ContentBox => BgBox::ContentBox,
            BgClip::PaddingBox | BgClip::Text => BgBox::PaddingBox,
        };
        match self.boxes {
            [None, _] => (BgBox::PaddingBox, BgClip::BorderBox),
            [Some(BgClip::Text), _] => (BgBox::PaddingBox, BgClip::Text),
            [Some(one), None] => (as_box(one), one),
            [Some(origin), Some(clip)] => (as_box(origin), clip),
        }
    }
}

/// Pushes the `background` shorthand's `background-origin`, `-clip` and `-attachment`, one entry for each of
/// `layers`.
pub(super) fn push_layer_words(layers: &[LayerWords], out: &mut Vec<Decl>) {
    let (origins, clips): (Vec<_>, Vec<_>) = layers.iter().map(|w| w.boxes()).unzip();
    let attachments = layers.iter().map(|w| w.attachment.unwrap_or_default()).collect();
    out.push(Decl::BackgroundOrigin(layer_list(origins, BgBox::PaddingBox)));
    out.push(Decl::BackgroundClip(layer_list(clips, BgClip::BorderBox)));
    out.push(Decl::BackgroundAttachment(layer_list(
        attachments,
        BgAttachment::Scroll,
    )));
}
