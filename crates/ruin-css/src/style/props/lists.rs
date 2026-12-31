use super::*;
pub(super) fn kind(i: &mut Input<'_, '_>) -> Result<crate::style::lists::Type, Option<DeclError>> {
    if let Some(Tok::Str(s)) = i.peek() {
        i.pos += 1;
        return Ok(crate::style::lists::Type::String(unescape(s).into()));
    }
    counters::style(i).map(crate::style::lists::Type::Counter)
}
/// The `display` that CSS text `s` is.
pub(crate) fn display_named(s: &str) -> Option<Display> {
    display(&mut Input::new(&crate::style::token::tokenize(s))).ok()
}
pub(super) fn display(i: &mut Input<'_, '_>) -> Result<Display, Option<DeclError>> {
    let first = i.ident().ok_or(None)?;
    let first = lowercase(first);
    if i.at_end() {
        let simple = match first.as_ref() {
            "none" => Some(Display::None),
            "contents" => Some(Display::Contents),
            "block" => Some(Display::Block),
            "flow-root" => Some(Display::FlowRoot),
            "flex" => Some(Display::Flex),
            "grid" => Some(Display::Grid),
            "inline" => Some(Display::Inline),
            "inline-block" => Some(Display::InlineBlock),
            "inline-flex" => Some(Display::InlineFlex),
            "inline-grid" => Some(Display::InlineGrid),
            "grid-lanes" => Some(Display::GridLanes),
            "inline-grid-lanes" => Some(Display::InlineGridLanes),
            "list-item" => Some(Display::ListItem),
            "ruby" => Some(Display::Ruby),
            "ruby-text" => Some(Display::RubyText),
            "table" => Some(Display::Table),
            "inline-table" => Some(Display::InlineTable),
            "table-row" => Some(Display::TableRow),
            "table-cell" => Some(Display::TableCell),
            "table-row-group" => Some(Display::TableRowGroup),
            "table-header-group" => Some(Display::TableHeaderGroup),
            "table-footer-group" => Some(Display::TableFooterGroup),
            "table-column" => Some(Display::TableColumn),
            "table-column-group" => Some(Display::TableColumnGroup),
            "table-caption" => Some(Display::TableCaption),
            // As `inline math`.
            "math" => Some(Display::InlineMath),
            _ => None,
        };
        if let Some(d) = simple {
            return Ok(d);
        }
    }
    if matches!(
        first.as_ref(),
        "ruby-base" | "ruby-base-container" | "ruby-text-container"
    ) {
        return Err(Some(DeclError::UnsupportedValue {
            reason: "a ruby's bases are the text between its annotations, and its annotations its `ruby-text` \
                     children: Ruin has no base or container boxes of their own",
        }));
    }
    // `inline grid` is `inline-grid`, and `block grid` is `grid`, in either order.
    let at = i.pos;
    if let Some(second) = i.ident().map(lowercase)
        && i.at_end()
    {
        let (outer, inner) = match first.as_ref() {
            "block" | "inline" => (first.as_ref(), second.as_ref()),
            _ => (second.as_ref(), first.as_ref()),
        };
        let both = match inner {
            "flex" => Some([Display::Flex, Display::InlineFlex]),
            "grid" => Some([Display::Grid, Display::InlineGrid]),
            "grid-lanes" => Some([Display::GridLanes, Display::InlineGridLanes]),
            _ => None,
        };
        match (outer, both) {
            ("block", Some([d, _])) | ("inline", Some([_, d])) => return Ok(d),
            _ => {}
        }
    }
    i.pos = at;
    let mut outer = None;
    let mut inner = None;
    let (mut list, mut math, mut table) = (false, false, false);
    let mut next = Some(first);
    while let Some(word) = next {
        match word.as_ref() {
            "inline" | "block" if outer.is_none() => outer = Some(word == "inline"),
            "math" if !math && !list && !table && inner.is_none() => math = true,
            "flow" | "flow-root" if !math && !table && inner.is_none() => inner = Some(word == "flow-root"),
            "list-item" if !math && !table && !list => list = true,
            "table" if !math && !list && !table && inner.is_none() => table = true,
            // Words `display` takes, alone or with others.
            "inline" | "block" | "math" | "flow" | "flow-root" | "list-item" | "none" | "flex" | "grid" | "ruby"
            | "ruby-text" | "inline-block" | "inline-flex" | "inline-grid" | "contents" | "run-in" | "grid-lanes"
            | "inline-grid-lanes" | "table" | "inline-table" | "table-row" | "table-cell" | "table-row-group"
            | "table-header-group" | "table-footer-group" | "table-column" | "table-column-group" | "table-caption" => {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "this display combination is not implemented",
                }));
            }
            w if w.starts_with('-') => {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "a browser's own display value; use display: flex or grid",
                }));
            }
            _ => return Err(None),
        }
        next = if i.at_end() {
            None
        } else {
            Some(lowercase(i.ident().ok_or(None)?))
        };
    }
    if math {
        return Ok(if outer == Some(false) {
            Display::Math
        } else {
            Display::InlineMath
        });
    }
    if table {
        return Ok(if outer == Some(true) {
            Display::InlineTable
        } else {
            Display::Table
        });
    }
    Ok(match (outer.unwrap_or(false), inner.unwrap_or(false), list) {
        (false, false, false) => Display::Block,
        (false, true, false) => Display::FlowRoot,
        (true, false, false) => Display::Inline,
        (true, true, false) => Display::InlineBlock,
        (false, false, true) => Display::ListItem,
        (false, true, true) => Display::ListItemFlowRoot,
        (true, false, true) => Display::InlineListItem,
        (true, true, true) => Display::InlineListItemFlowRoot,
    })
}

/// `-ruin-layout(<name>)`, or `layout(<name>)` as it was before, a layout the app defines (see [`ComputedStyle::layout_name`]): `None` when the value is another
/// display, which [`display`] reads.
pub(super) fn layout(i: &mut Input<'_, '_>) -> Result<Option<Arc<str>>, Option<DeclError>> {
    if !matches!(i.peek(), Some(Tok::Function(f)) if ["-ruin-layout", "layout"].iter().any(|n| crate::style::token::name_eq(f, n)))
    {
        return Ok(None);
    }
    i.pos += 1;
    let mut args = i.args().ok_or(None)?;
    let name = match args.ident() {
        Some(s) if !is_wide_keyword(s) && !crate::style::token::name_eq(s, "none") => {
            Arc::from(crate::style::token::name_value(s))
        }
        _ => {
            return Err(Some(DeclError::UnsupportedValue {
                reason: "`-ruin-layout()` takes the name a layout is defined with, such as `-ruin-layout(radial)`",
            }));
        }
    };
    if !args.at_end() || !i.at_end() {
        return Err(None);
    }
    Ok(Some(name))
}

/// All three longhands reset; `none` fills whichever type/image slots are absent.
pub(super) fn shorthand(i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let (mut ty, mut position, mut image) = (None, None, None);
    let mut nones = 0;
    if i.at_end() {
        return Err(None);
    }
    while !i.at_end() {
        if i.eat_ident("none") {
            nones += 1;
        } else if i.eat_ident("inside") {
            if position.replace(crate::style::lists::Position::Inside).is_some() {
                return Err(None);
            }
        } else if i.eat_ident("outside") {
            if position.replace(crate::style::lists::Position::Outside).is_some() {
                return Err(None);
            }
        } else if let Some(v) = take_image(i)? {
            if image.replace(v).is_some() {
                return Err(None);
            }
        } else {
            if ty.is_some() {
                return Err(None);
            }
            ty = Some(kind(i)?);
        }
    }
    if nones > usize::from(ty.is_none()) + usize::from(image.is_none()) {
        return Err(None);
    }
    if nones > 0 && ty.is_none() {
        ty = Some(crate::style::lists::Type::Counter(crate::style::counters::Style::None));
    }
    out.push(Decl::ListStyleType(ty.unwrap_or_default()));
    out.push(Decl::ListStylePosition(position.unwrap_or_default()));
    out.push(Decl::ListStyleImage(image.unwrap_or(None).map(Box::new)));
    Ok(())
}

/// Inherited images carry computed lengths; currentColor still resolves where the image is painted.
pub(super) fn computed_image(image: Option<&BgImage>, density: f32, ctx: &LengthCtx) -> Option<Arc<BgImage>> {
    Some(Arc::new(computed(image.as_ref()?, density, ctx)))
}
/// An image as a screen of `density` shows it, its lengths in pixels.
pub(super) fn computed(image: &BgImage, density: f32, ctx: &LengthCtx) -> BgImage {
    let mut image = image.picked(density);
    if let BgImage::Gradient(g) = &mut image {
        let px = |l: Length| match l {
            Length::Calc(c) => c.computed(ctx),
            l => l.to_px(ctx).map_or(l, Length::Px),
        };
        if let GradientKind::Radial { center, .. } | GradientKind::Conic { center, .. } = &mut g.kind {
            *center = (px(center.0), px(center.1));
        }
        if let GradientKind::Radial {
            size: RadialSize::Radii(x, y),
            ..
        } = &mut g.kind
        {
            (*x, *y) = (px(*x), px(*y));
        }
        for stop in &mut g.stops {
            stop.position = stop.position.map(px);
        }
    }
    image
}
pub(super) fn image_uses_viewport(image: &BgImage) -> bool {
    let g = match image {
        BgImage::Gradient(g) => g,
        BgImage::Url(_) => return false,
        BgImage::Set(options) => return options.iter().any(|o| image_uses_viewport(&o.image)),
    };
    g.stops.iter().filter_map(|s| s.position).any(|l| l.uses_viewport())
        || match g.kind {
            GradientKind::Radial {
                center,
                size: RadialSize::Radii(x, y),
                ..
            } => center.0.uses_viewport() || center.1.uses_viewport() || x.uses_viewport() || y.uses_viewport(),
            GradientKind::Radial { center, .. } | GradientKind::Conic { center, .. } => {
                center.0.uses_viewport() || center.1.uses_viewport()
            }
            GradientKind::Linear { .. } => false,
        }
}
