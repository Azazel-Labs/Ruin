//! Turning computed styles into sprig-flow's box styles.

use super::*;

/// Whether a style converted with `rel` is the same for any element with the computed style: no length in it
/// is kept for its element, nor in viewport units.
pub(crate) fn absolute(rel: &Relative) -> bool {
    rel.calcs.is_empty() && !rel.viewport
}

/// What converting an element's style to sprig-flow's finds that layout must keep (see [`Lengths`]).
#[derive(Default)]
pub(crate) struct Relative {
    /// The math functions sprig-flow refers to by [`boxes::kept`] handle, for [`Boxes::set_calcs`].
    pub(crate) calcs: Vec<Calc>,
    /// Whether a length is in viewport units, so a resize must convert it again.
    pub(crate) viewport: bool,
}

/// Turns a computed style's lengths into sprig-flow's: relative units into pixels, and a math function with a
/// percentage in it into a handle that sprig-flow gives back to [`Boxes::resolve_calc`] with the basis. A linear one
/// (pixels plus a fraction of the basis) is packed into its handle; any other is kept in the element `owner`'s
/// list in `out`.
pub(crate) struct Lengths<'a> {
    pub(crate) ctx: &'a LengthCtx,
    pub(crate) owner: NodeId,
    pub(crate) out: &'a mut Relative,
}

impl Lengths<'_> {
    pub(crate) fn of(&mut self, l: Length) -> Lp {
        self.out.viewport |= l.uses_viewport();
        match l {
            Length::Percent(p) => Lp::Fraction(p / 100.0),
            Length::Calc(c) if c.has_percent() || c.has_anchor() => {
                if c.is_linear() {
                    let k = c.resolve(0.0, self.ctx);
                    let a = (c.resolve(100.0, self.ctx) - k) / 100.0;
                    return match (k, a) {
                        (_, 0.0) => Lp::Px(k),
                        (0.0, _) => Lp::Fraction(a),
                        _ => boxes::linear(k, a).map_or(Lp::Px(k), Lp::Calc),
                    };
                }
                let calcs = &mut self.out.calcs;
                let slot = match calcs.iter().position(|&k| k == c) {
                    Some(i) => i,
                    None => {
                        calcs.push(c);
                        calcs.len() - 1
                    }
                };
                Lp::Calc(boxes::kept(self.owner.index(), slot))
            }
            l => Lp::Px(l.to_px(self.ctx).unwrap_or(0.0)),
        }
    }

    pub(crate) fn lp(&mut self, l: Length) -> sprig_flow::LengthPercentage {
        match self.of(l) {
            Lp::Px(v) => sprig_flow::LengthPercentage::length(v),
            Lp::Fraction(f) => sprig_flow::LengthPercentage::percent(f),
            Lp::Calc(h) => sprig_flow::LengthPercentage::calc(h),
        }
    }

    pub(crate) fn lpa(&mut self, l: LengthAuto) -> sprig_flow::LengthPercentageAuto {
        let LengthAuto::Length(l) = l else {
            return sprig_flow::LengthPercentageAuto::auto();
        };
        match self.of(l) {
            Lp::Px(v) => sprig_flow::LengthPercentageAuto::length(v),
            Lp::Fraction(f) => sprig_flow::LengthPercentageAuto::percent(f),
            Lp::Calc(h) => sprig_flow::LengthPercentageAuto::calc(h),
        }
    }

    pub(crate) fn dimension(&mut self, s: Size) -> sprig_flow::Dimension {
        match s {
            Size::Auto | Size::None => sprig_flow::Dimension::auto(),
            Size::Length(l) => match self.of(l) {
                Lp::Px(v) => sprig_flow::Dimension::length(v),
                Lp::Fraction(f) => sprig_flow::Dimension::percent(f),
                Lp::Calc(h) => sprig_flow::Dimension::calc(h),
            },
            Size::MinContent => sprig_flow::Dimension::min_content(),
            Size::MaxContent => sprig_flow::Dimension::max_content(),
            Size::FitContent => sprig_flow::Dimension::fit_content(),
            Size::Stretch => sprig_flow::Dimension::stretch(),
            Size::Content => sprig_flow::Dimension::content(),
        }
    }

    /// Min and max sizes take only lengths in sprig-flow; the content keywords act as `auto` there.
    pub(crate) fn limit(&mut self, s: Size) -> sprig_flow::LengthPercentageAuto {
        match s {
            Size::Length(l) => self.lpa(LengthAuto::Length(l)),
            _ => sprig_flow::LengthPercentageAuto::auto(),
        }
    }

    /// A sampled length's: pixels, a fraction of the basis, or the linear math function of both.
    fn sampled(&self, px: f32, fraction: f32) -> Lp {
        match (px, fraction) {
            (_, 0.0) => Lp::Px(px),
            (0.0, _) => Lp::Fraction(fraction),
            _ => boxes::linear(px, fraction).map_or(Lp::Px(px), Lp::Calc),
        }
    }

    /// A sampled layout value as a size ([`Lengths::dimension`]).
    fn animated_dimension(&mut self, v: LayoutValue) -> sprig_flow::Dimension {
        match v {
            LayoutValue::Length { px, fraction } => match self.sampled(px, fraction) {
                Lp::Px(v) => sprig_flow::Dimension::length(v),
                Lp::Fraction(f) => sprig_flow::Dimension::percent(f),
                Lp::Calc(h) => sprig_flow::Dimension::calc(h),
            },
            LayoutValue::Size(s) => self.dimension(s),
            LayoutValue::Number(_) => sprig_flow::Dimension::auto(),
        }
    }

    /// A sampled layout value as a margin or inset ([`Lengths::lpa`]), or a min or max size ([`Lengths::limit`]).
    fn animated_lpa(&mut self, v: LayoutValue, limit: bool) -> sprig_flow::LengthPercentageAuto {
        match v {
            LayoutValue::Length { px, fraction } => match self.sampled(px, fraction) {
                Lp::Px(v) => sprig_flow::LengthPercentageAuto::length(v),
                Lp::Fraction(f) => sprig_flow::LengthPercentageAuto::percent(f),
                Lp::Calc(h) => sprig_flow::LengthPercentageAuto::calc(h),
            },
            LayoutValue::Size(s) if limit => self.limit(s),
            LayoutValue::Size(Size::Length(l)) => self.lpa(LengthAuto::Length(l)),
            _ => sprig_flow::LengthPercentageAuto::auto(),
        }
    }

    /// A sampled layout value as a padding or gap ([`Lengths::lp`]).
    fn animated_lp(&mut self, v: LayoutValue) -> sprig_flow::LengthPercentage {
        match v {
            LayoutValue::Length { px, fraction } => match self.sampled(px, fraction) {
                Lp::Px(v) => sprig_flow::LengthPercentage::length(v),
                Lp::Fraction(f) => sprig_flow::LengthPercentage::percent(f),
                Lp::Calc(h) => sprig_flow::LengthPercentage::calc(h),
            },
            LayoutValue::Size(Size::Length(l)) => self.lp(l),
            _ => sprig_flow::LengthPercentage::length(0.0),
        }
    }

    /// Puts the sampled values of the element's running layout transitions and animations (see
    /// [`sprig_style::transition::LayoutSamples`]) in place of its style's.
    fn animate(&mut self, t: &mut sprig_flow::Style, samples: &[LayoutSample]) {
        use Animatable as A;
        for &(_, p, v) in samples {
            let v = if non_negative(p) { v.at_least_zero() } else { v };
            let number = |v: LayoutValue, style: f32| match v {
                LayoutValue::Number(n) => n,
                _ => style,
            };
            match p {
                A::Width => t.size.width = self.animated_dimension(v),
                A::Height => t.size.height = self.animated_dimension(v),
                A::MinWidth => t.min_size.width = self.animated_lpa(v, true),
                A::MinHeight => t.min_size.height = self.animated_lpa(v, true),
                A::MaxWidth => t.max_size.width = self.animated_lpa(v, true),
                A::MaxHeight => t.max_size.height = self.animated_lpa(v, true),
                A::Top => t.inset.top = self.animated_lpa(v, false),
                A::Right => t.inset.right = self.animated_lpa(v, false),
                A::Bottom => t.inset.bottom = self.animated_lpa(v, false),
                A::Left => t.inset.left = self.animated_lpa(v, false),
                A::MarginTop => t.margin.top = self.animated_lpa(v, false),
                A::MarginRight => t.margin.right = self.animated_lpa(v, false),
                A::MarginBottom => t.margin.bottom = self.animated_lpa(v, false),
                A::MarginLeft => t.margin.left = self.animated_lpa(v, false),
                A::PaddingTop => t.padding.top = self.animated_lp(v),
                A::PaddingRight => t.padding.right = self.animated_lp(v),
                A::PaddingBottom => t.padding.bottom = self.animated_lp(v),
                A::PaddingLeft => t.padding.left = self.animated_lp(v),
                A::RowGap => t.gap.height = self.animated_lp(v),
                A::ColumnGap => t.gap.width = self.animated_lp(v),
                A::FlexBasis => t.flex_basis = self.animated_dimension(v),
                A::FlexGrow => t.flex_grow = number(v, t.flex_grow),
                A::FlexShrink => t.flex_shrink = number(v, t.flex_shrink),
                _ => {}
            }
        }
    }

    pub(crate) fn min_breadth(&mut self, b: Breadth) -> sprig_flow::MinTrackSizingFunction {
        use sprig_flow::MinTrackSizingFunction as M;
        match b {
            Breadth::Length(l) => match self.of(l) {
                Lp::Px(v) => M::length(v),
                Lp::Fraction(f) => M::percent(f),
                Lp::Calc(h) => M::calc(h),
            },
            Breadth::Fr(_) | Breadth::Auto => M::auto(),
            Breadth::MinContent => M::min_content(),
            Breadth::MaxContent => M::max_content(),
        }
    }

    pub(crate) fn max_breadth(&mut self, b: Breadth) -> sprig_flow::MaxTrackSizingFunction {
        use sprig_flow::MaxTrackSizingFunction as M;
        match b {
            Breadth::Length(l) => match self.of(l) {
                Lp::Px(v) => M::length(v),
                Lp::Fraction(f) => M::percent(f),
                Lp::Calc(h) => M::calc(h),
            },
            Breadth::Fr(f) => M::fr(f),
            Breadth::Auto => M::auto(),
            Breadth::MinContent => M::min_content(),
            Breadth::MaxContent => M::max_content(),
        }
    }

    pub(crate) fn track_size(&mut self, t: TrackSize) -> sprig_flow::TrackSizingFunction {
        use sprig_flow::MaxTrackSizingFunction as M;
        match t {
            TrackSize::MinMax(a, b) => sprig_flow::MinMax {
                min: self.min_breadth(a),
                max: self.max_breadth(b),
            },
            TrackSize::FitContent(l) => sprig_flow::MinMax {
                min: sprig_flow::MinTrackSizingFunction::auto(),
                max: match self.of(l) {
                    Lp::Px(v) => M::fit_content_px(v),
                    Lp::Fraction(f) => M::fit_content_percent(f),
                    Lp::Calc(h) => M::fit_content_calc(h),
                },
            },
        }
    }

    /// A track list's tracks, and the names of its lines: one set before each track (or `repeat()`) and one
    /// after the last, or none when no line is named.
    pub(crate) fn tracks(
        &mut self,
        list: &[Track],
    ) -> (Vec<sprig_flow::GridTemplateComponent<String>>, Vec<Vec<String>>) {
        let mut tracks = Vec::new();
        let names = line_name_sets(list, |t| {
            tracks.push(match t {
                Track::Single(s) => sprig_flow::GridTemplateComponent::Single(self.track_size(*s)),
                Track::Repeat(r, inner) => {
                    let mut sizes = Vec::new();
                    let line_names = line_name_sets(inner, |t| {
                        if let Track::Single(s) = t {
                            sizes.push(self.track_size(*s));
                        }
                    });
                    sprig_flow::GridTemplateComponent::Repeat(sprig_flow::GridTemplateRepetition {
                        count: match *r {
                            Repeat::Count(n) => sprig_flow::RepetitionCount::Count(n),
                            Repeat::AutoFill => sprig_flow::RepetitionCount::AutoFill,
                            Repeat::AutoFit => sprig_flow::RepetitionCount::AutoFit,
                        },
                        tracks: sizes,
                        line_names,
                    })
                }
                Track::Names(_) => unreachable!("names aren't tracks"),
            })
        });
        (tracks, names)
    }
}

/// Calls `track` for each track of `list` (each entry but its names), and gives the names of the lines: one set
/// before each track and one after the last, or none when no line is named.
pub(crate) fn line_name_sets(list: &[Track], mut track: impl FnMut(&Track)) -> Vec<Vec<String>> {
    let mut sets = vec![Vec::new()];
    for t in list {
        match t {
            Track::Names(n) => {
                let last = sets.len() - 1;
                sets[last].extend(n.iter().map(|n| n.to_string()));
            }
            t => {
                track(t);
                sets.push(Vec::new());
            }
        }
    }
    if sets.iter().all(Vec::is_empty) {
        sets.clear();
    }
    sets
}

/// `grid-template-areas` as sprig-flow takes it.
pub(crate) fn areas(a: &GridAreas) -> sprig_flow::GridTemplateAreas<String> {
    sprig_flow::GridTemplateAreas {
        areas: a
            .areas
            .iter()
            .map(|a| sprig_flow::GridTemplateArea {
                name: a.name.to_string(),
                row_start: a.row_start,
                row_end: a.row_end,
                column_start: a.column_start,
                column_end: a.column_end,
            })
            .collect(),
        row_count: a.rows,
        column_count: a.columns,
    }
}

pub(crate) fn sides<T: Copy, U>(s: [T; 4], mut f: impl FnMut(T) -> U) -> sprig_flow::Rect<U> {
    sprig_flow::Rect {
        top: f(s[0]),
        right: f(s[1]),
        bottom: f(s[2]),
        left: f(s[3]),
    }
}

pub(crate) fn safety(s: AlignSafety) -> sprig_flow::AlignmentSafety {
    match s {
        AlignSafety::Default => sprig_flow::AlignmentSafety::Default,
        AlignSafety::Safe => sprig_flow::AlignmentSafety::Safe,
        AlignSafety::Unsafe => sprig_flow::AlignmentSafety::Unsafe,
    }
}

pub(crate) fn content_align(a: Aligned<ContentAlign>) -> sprig_flow::AlignContent {
    use sprig_flow::AlignContent as A;
    let keyword = match a.keyword {
        ContentAlign::Start => A::START,
        ContentAlign::End => A::END,
        ContentAlign::FlexStart => A::FLEX_START,
        ContentAlign::FlexEnd => A::FLEX_END,
        ContentAlign::Center => A::CENTER,
        ContentAlign::Stretch => A::STRETCH,
        ContentAlign::SpaceBetween => A::SPACE_BETWEEN,
        ContentAlign::SpaceAround => A::SPACE_AROUND,
        ContentAlign::SpaceEvenly => A::SPACE_EVENLY,
    };
    A {
        safety: safety(a.safety),
        ..keyword
    }
}

pub(crate) fn item_align(a: Aligned<ItemAlign>) -> sprig_flow::AlignItems {
    use sprig_flow::AlignItems as A;
    let keyword = match a.keyword {
        ItemAlign::Start => A::START,
        ItemAlign::End => A::END,
        ItemAlign::SelfStart => A::SELF_START,
        ItemAlign::SelfEnd => A::SELF_END,
        ItemAlign::FlexStart => A::FLEX_START,
        ItemAlign::FlexEnd => A::FLEX_END,
        // Centered on the anchor by the area its containing block is narrowed to (see boxes/anchors.rs).
        ItemAlign::Center | ItemAlign::AnchorCenter => A::CENTER,
        ItemAlign::Baseline => A::BASELINE,
        ItemAlign::Stretch => A::STRETCH,
    };
    A {
        safety: safety(a.safety),
        ..keyword
    }
}

pub(crate) fn overflow(o: Overflow) -> sprig_flow::Overflow {
    match o {
        Overflow::Visible => sprig_flow::Overflow::Visible,
        Overflow::Hidden => sprig_flow::Overflow::Hidden,
        Overflow::Scroll => sprig_flow::Overflow::Scroll,
        // A scroll container like `scroll`, but its bar takes no room (it would only once the content overflows).
        Overflow::Auto => sprig_flow::Overflow::Hidden,
    }
}

pub(crate) fn placement(l: &GridLine) -> sprig_flow::GridPlacement<String> {
    match l {
        GridLine::Auto => sprig_flow::GridPlacement::Auto,
        GridLine::Line(n) => sprig_flow::GridPlacement::Line((*n).into()),
        GridLine::Span(n) => sprig_flow::GridPlacement::Span(*n),
        GridLine::Named(n) if n.span => sprig_flow::GridPlacement::NamedSpan(n.name.to_string(), n.index.max(1) as u16),
        GridLine::Named(n) => sprig_flow::GridPlacement::NamedLine(n.name.to_string(), n.index),
    }
}

/// Converts element `owner`'s computed style to sprig-flow's, resolving relative lengths through `ctx`, and noting in
/// `out` what layout must keep (see [`Lengths`]), with `samples` (its running layout tracks' values) in place of the
/// style's. An inline element that gets a box of its own (at the root, or as a flex or grid item) is block-level.
pub(crate) fn to_flow(
    s: &ComputedStyle,
    ctx: &LengthCtx,
    owner: NodeId,
    out: &mut Relative,
    samples: &[LayoutSample],
) -> sprig_flow::Style {
    let mut t = style_to_flow(s, ctx, owner, out);
    if !samples.is_empty() {
        let mut l = Lengths { ctx, owner, out };
        l.animate(&mut t, samples);
        // CSS ignores the ratio when both sizes are given, as they are now.
        t.aspect_ratio = s
            .aspect_ratio
            .filter(|_| !(definite(t.size.width) && definite(t.size.height)));
    }
    t
}

/// A style's insets, margins and sizes (width, height, then the min and max of each) as layout takes them: with each
/// anchor function in them settled into its physical form, or its fallback where it means nothing (see
/// [`sprig_style::anchor::settle`]).
struct Placement {
    inset: [LengthAuto; 4],
    margin: [LengthAuto; 4],
    sizes: [Size; 6],
}

impl Placement {
    fn of(s: &ComputedStyle) -> Placement {
        let mut p = Placement {
            inset: s.inset,
            margin: s.margin,
            sizes: [s.width, s.height, s.min_width, s.min_height, s.max_width, s.max_height],
        };
        let anchored = |l: Length| matches!(l, Length::Calc(c) if c.has_anchor());
        let auto = |v: LengthAuto| matches!(v, LengthAuto::Length(l) if anchored(l));
        let size = |v: Size| matches!(v, Size::Length(l) if anchored(l));
        if !(p.inset.iter().any(|&v| auto(v)) || p.margin.iter().any(|&v| auto(v)) || p.sizes.iter().any(|&v| size(v)))
        {
            return p;
        }
        use sprig_style::anchor::{AnchorProp, settle};
        let positioned = matches!(s.position, Position::Absolute | Position::Fixed);
        let rtl = s.direction == TextDirection::Rtl;
        let settled = |l: LengthAuto, prop, initial| match l {
            LengthAuto::Length(l) => settle(l, prop, positioned, rtl).map_or(initial, LengthAuto::Length),
            auto => auto,
        };
        for side in 0..4 {
            p.inset[side] = settled(p.inset[side], AnchorProp::Inset(side), LengthAuto::Auto);
            p.margin[side] = settled(
                p.margin[side],
                AnchorProp::Margin(side),
                LengthAuto::Length(Length::ZERO),
            );
        }
        for (i, v) in p.sizes.iter_mut().enumerate() {
            if let Size::Length(l) = *v {
                let initial = if i < 4 { Size::Auto } else { Size::None };
                *v =
                    settle(l, AnchorProp::Size { vertical: i % 2 == 1 }, positioned, rtl).map_or(initial, Size::Length);
            }
        }
        p
    }
}

pub(crate) fn style_to_flow(
    s: &ComputedStyle,
    ctx: &LengthCtx,
    owner: NodeId,
    out: &mut Relative,
) -> sprig_flow::Style {
    let mut l = Lengths { ctx, owner, out };
    let p = Placement::of(s);
    let size = sprig_flow::Size {
        width: l.dimension(p.sizes[0]),
        height: l.dimension(p.sizes[1]),
    };
    let (grid_template_columns, grid_template_column_names) = l.tracks(&s.grid_template_columns);
    let (grid_template_rows, grid_template_row_names) = l.tracks(&s.grid_template_rows);
    sprig_flow::Style {
        display: match s.display.inner() {
            Display::None => sprig_flow::Display::None,
            Display::Block | Display::Inline => sprig_flow::Display::Block,
            // An inline box lays out what's in it as the block it is inside; where it sits is its text's (see
            // `View::inline_layout`), or a flex or grid container's when it's their item.
            Display::FlowRoot | Display::InlineBlock => sprig_flow::Display::FlowRoot,
            // A ruby is laid out by `View::ruby_layout`, which sprig-flow doesn't see: to it, it holds a
            // formatting context of its own.
            Display::Ruby => sprig_flow::Display::FlowRoot,
            Display::Flex | Display::InlineFlex => sprig_flow::Display::Flex,
            Display::Grid | Display::InlineGrid => sprig_flow::Display::Grid,
            Display::ListItem
            | Display::ListItemFlowRoot
            | Display::InlineListItem
            | Display::InlineListItemFlowRoot
            | Display::RubyText => unreachable!("inner display strips list-item and ruby-text"),
        },
        text_align: match s.text_align {
            TextAlign::LegacyLeft => sprig_flow::TextAlign::LegacyLeft,
            TextAlign::LegacyRight => sprig_flow::TextAlign::LegacyRight,
            TextAlign::LegacyCenter => sprig_flow::TextAlign::LegacyCenter,
            _ => sprig_flow::TextAlign::Auto,
        },
        direction: match s.direction {
            TextDirection::Ltr => sprig_flow::Direction::Ltr,
            TextDirection::Rtl => sprig_flow::Direction::Rtl,
        },
        box_sizing: match s.box_sizing {
            BoxSizing::ContentBox => sprig_flow::BoxSizing::ContentBox,
            BoxSizing::BorderBox => sprig_flow::BoxSizing::BorderBox,
        },
        overflow: sprig_flow::Point {
            x: overflow(s.overflow_x),
            y: overflow(s.overflow_y),
        },
        scrollbar_width: 0.0,
        position: match s.position {
            Position::Static => sprig_flow::Position::Static,
            Position::Relative => sprig_flow::Position::Relative,
            Position::Absolute => sprig_flow::Position::Absolute,
            Position::Fixed => sprig_flow::Position::Fixed,
        },
        inset: sides(p.inset, |v| l.lpa(v)),
        size,
        min_size: sprig_flow::Size {
            width: l.limit(p.sizes[2]),
            height: l.limit(p.sizes[3]),
        },
        max_size: sprig_flow::Size {
            width: l.limit(p.sizes[4]),
            height: l.limit(p.sizes[5]),
        },
        // CSS ignores the ratio when both sizes are given; sprig-flow would stretch the height to it.
        aspect_ratio: s
            .aspect_ratio
            .filter(|_| !(definite(size.width) && definite(size.height))),
        margin: sides(p.margin, |v| l.lpa(v)),
        padding: sides(s.padding, |v| l.lp(v)),
        border: sides([0, 1, 2, 3], |side| {
            sprig_flow::LengthPercentage::length(s.border_px(side, ctx))
        }),
        align_items: s.align_items.map_or(sprig_flow::AlignItems::NORMAL, item_align),
        align_self: s.align_self.map(item_align),
        justify_items: s.justify_items.map_or(sprig_flow::AlignItems::NORMAL, item_align),
        justify_self: s.justify_self.map(item_align),
        align_content: s.align_content.map_or(sprig_flow::AlignContent::NORMAL, content_align),
        justify_content: s
            .justify_content
            .map_or(sprig_flow::AlignContent::NORMAL, content_align),
        gap: sprig_flow::Size {
            width: l.lp(s.column_gap),
            height: l.lp(s.row_gap),
        },
        flex_direction: match s.flex_direction {
            FlexDirection::Row => sprig_flow::FlexDirection::Row,
            FlexDirection::RowReverse => sprig_flow::FlexDirection::RowReverse,
            FlexDirection::Column => sprig_flow::FlexDirection::Column,
            FlexDirection::ColumnReverse => sprig_flow::FlexDirection::ColumnReverse,
        },
        flex_wrap: match s.flex_wrap {
            FlexWrap::NoWrap => sprig_flow::FlexWrap::NoWrap,
            FlexWrap::Wrap => sprig_flow::FlexWrap::Wrap,
            FlexWrap::WrapReverse => sprig_flow::FlexWrap::WrapReverse,
            FlexWrap::Balance => sprig_flow::FlexWrap::Balance,
            FlexWrap::BalanceReverse => sprig_flow::FlexWrap::BalanceReverse,
        },
        flex_line_count: s.flex_line_count,
        flex_basis: l.dimension(s.flex_basis),
        flex_grow: s.flex_grow,
        flex_shrink: s.flex_shrink,
        order: s.order,
        grid_template_columns,
        grid_template_rows,
        grid_template_column_names,
        grid_template_row_names,
        grid_template_areas: s.grid_template_areas.as_deref().map(areas),
        grid_auto_columns: s.grid_auto_columns.iter().map(|t| l.track_size(*t)).collect(),
        grid_auto_rows: s.grid_auto_rows.iter().map(|t| l.track_size(*t)).collect(),
        grid_auto_flow: match s.grid_auto_flow {
            GridAutoFlow::Row => sprig_flow::GridAutoFlow::Row,
            GridAutoFlow::Column => sprig_flow::GridAutoFlow::Column,
            GridAutoFlow::RowDense => sprig_flow::GridAutoFlow::RowDense,
            GridAutoFlow::ColumnDense => sprig_flow::GridAutoFlow::ColumnDense,
        },
        grid_column: sprig_flow::Line {
            start: placement(&s.grid_column.0),
            end: placement(&s.grid_column.1),
        },
        grid_row: sprig_flow::Line {
            start: placement(&s.grid_row.0),
            end: placement(&s.grid_row.1),
        },
        contain: {
            let mut c = sprig_flow::Contain::NONE;
            // `container-type` applies containment with `contain`'s.
            let contain = s.containment();
            if contain.layout {
                c |= sprig_flow::Contain::LAYOUT;
            }
            if contain.paint {
                c |= sprig_flow::Contain::PAINT;
            }
            // Text is horizontal, so the inline axis is the width.
            if contain.inline_size {
                c |= sprig_flow::Contain::INLINE_SIZE;
            }
            if contain.block_size {
                c |= sprig_flow::Contain::BLOCK_SIZE;
            }
            // A transform, a filter or an effect holds out-of-flow descendants, as in CSS a transform or a filter does.
            if s.has_transform() || !s.filter.is_empty() || !s.backdrop_filter.is_empty() || s.effect.is_some() {
                c |= sprig_flow::Contain::POSITIONED;
            }
            c
        },
        // An absolutely positioned box isn't floated (CSS 2.2 9.7).
        float: match (s.float, s.position) {
            (_, Position::Absolute | Position::Fixed) | (Float::None, _) => sprig_flow::Float::None,
            (Float::Left, _) => sprig_flow::Float::Left,
            (Float::Right, _) => sprig_flow::Float::Right,
        },
        clear: match s.clear {
            Clear::None => sprig_flow::Clear::None,
            Clear::Left => sprig_flow::Clear::Left,
            Clear::Right => sprig_flow::Clear::Right,
            Clear::Both => sprig_flow::Clear::Both,
        },
        ..Default::default()
    }
}
