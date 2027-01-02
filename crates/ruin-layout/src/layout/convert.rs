//! Turning computed styles into `ruin::flow`'s box styles.

use super::*;
use crate::style::computed::BaselineSource;

/// Whether a style converted with `rel` is the same for any element with the computed style: no length in it
/// is kept for its element, nor in viewport units.
pub(crate) fn absolute(rel: &Relative) -> bool {
    rel.calcs.is_empty() && !rel.viewport
}

/// What converting an element's style to `ruin::flow`'s finds that layout must keep (see [`Lengths`]).
#[derive(Default)]
pub(crate) struct Relative {
    /// The math functions `ruin::flow` refers to by [`boxes::kept`] handle, for [`Boxes::set_calcs`].
    pub(crate) calcs: Vec<Calc>,
    /// Whether a length is in viewport units, so a resize must convert it again.
    pub(crate) viewport: bool,
}

/// Turns a computed style's lengths into `ruin::flow`'s: relative units into pixels, and a math function with a
/// percentage in it into a handle that `ruin::flow` gives back to [`Boxes::resolve_calc`] with the basis. A linear one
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

    pub(crate) fn lp(&mut self, l: Length) -> crate::flow::LengthPercentage {
        match self.of(l) {
            Lp::Px(v) => crate::flow::LengthPercentage::length(v),
            Lp::Fraction(f) => crate::flow::LengthPercentage::percent(f),
            Lp::Calc(h) => crate::flow::LengthPercentage::calc(h),
        }
    }

    pub(crate) fn lpa(&mut self, l: LengthAuto) -> crate::flow::LengthPercentageAuto {
        let LengthAuto::Length(l) = l else {
            return crate::flow::LengthPercentageAuto::auto();
        };
        match self.of(l) {
            Lp::Px(v) => crate::flow::LengthPercentageAuto::length(v),
            Lp::Fraction(f) => crate::flow::LengthPercentageAuto::percent(f),
            Lp::Calc(h) => crate::flow::LengthPercentageAuto::calc(h),
        }
    }

    pub(crate) fn dimension(&mut self, s: Size) -> crate::flow::Dimension {
        match s {
            Size::Auto | Size::None => crate::flow::Dimension::auto(),
            Size::Length(l) => match self.of(l) {
                Lp::Px(v) => crate::flow::Dimension::length(v),
                Lp::Fraction(f) => crate::flow::Dimension::percent(f),
                Lp::Calc(h) => crate::flow::Dimension::calc(h),
            },
            Size::MinContent => crate::flow::Dimension::min_content(),
            Size::MaxContent => crate::flow::Dimension::max_content(),
            Size::FitContent => crate::flow::Dimension::fit_content(),
            Size::FitContentLimit(l) => match self.of(l.length()) {
                Lp::Px(v) => crate::flow::Dimension::fit_content_px(v),
                Lp::Fraction(f) => crate::flow::Dimension::fit_content_percent(f),
                Lp::Calc(h) => crate::flow::Dimension::fit_content_calc(h),
            },
            Size::Stretch => crate::flow::Dimension::stretch(),
            Size::Content => crate::flow::Dimension::content(),
            Size::TwoRows => self.dimension(Size::Length(Size::TWO_ROWS)),
        }
    }

    /// Min and max sizes take only lengths in `ruin::flow`; the content keywords act as `auto` there.
    pub(crate) fn limit(&mut self, s: Size) -> crate::flow::LengthPercentageAuto {
        match s {
            Size::Length(l) => self.lpa(LengthAuto::Length(l)),
            _ => crate::flow::LengthPercentageAuto::auto(),
        }
    }

    /// A minimum. The narrowest content of a box with proportions is as wide as they make it, so a keyword there is no
    /// minimum at all, where `auto` lets its content stretch it.
    pub(crate) fn least(&mut self, s: Size, in_proportion: bool) -> crate::flow::LengthPercentageAuto {
        match s {
            Size::Length(_) | Size::Auto => self.limit(s),
            _ if in_proportion => crate::flow::LengthPercentageAuto::length(0.0),
            _ => self.limit(s),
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
    fn animated_dimension(&mut self, v: LayoutValue) -> crate::flow::Dimension {
        match v {
            LayoutValue::Length { px, fraction } => match self.sampled(px, fraction) {
                Lp::Px(v) => crate::flow::Dimension::length(v),
                Lp::Fraction(f) => crate::flow::Dimension::percent(f),
                Lp::Calc(h) => crate::flow::Dimension::calc(h),
            },
            LayoutValue::Size(s) => self.dimension(s),
            LayoutValue::Number(_) => crate::flow::Dimension::auto(),
        }
    }

    /// A sampled layout value as a margin or inset ([`Lengths::lpa`]), or a min or max size ([`Lengths::limit`]).
    fn animated_lpa(&mut self, v: LayoutValue, limit: bool) -> crate::flow::LengthPercentageAuto {
        match v {
            LayoutValue::Length { px, fraction } => match self.sampled(px, fraction) {
                Lp::Px(v) => crate::flow::LengthPercentageAuto::length(v),
                Lp::Fraction(f) => crate::flow::LengthPercentageAuto::percent(f),
                Lp::Calc(h) => crate::flow::LengthPercentageAuto::calc(h),
            },
            LayoutValue::Size(s) if limit => self.limit(s),
            LayoutValue::Size(Size::Length(l)) => self.lpa(LengthAuto::Length(l)),
            _ => crate::flow::LengthPercentageAuto::auto(),
        }
    }

    /// A sampled layout value as a padding or gap ([`Lengths::lp`]).
    fn animated_lp(&mut self, v: LayoutValue) -> crate::flow::LengthPercentage {
        match v {
            LayoutValue::Length { px, fraction } => match self.sampled(px, fraction) {
                Lp::Px(v) => crate::flow::LengthPercentage::length(v),
                Lp::Fraction(f) => crate::flow::LengthPercentage::percent(f),
                Lp::Calc(h) => crate::flow::LengthPercentage::calc(h),
            },
            LayoutValue::Size(Size::Length(l)) => self.lp(l),
            _ => crate::flow::LengthPercentage::length(0.0),
        }
    }

    /// Puts the sampled values of the element's running layout transitions and animations (see
    /// [`crate::style::transition::LayoutSamples`]) in place of its style's.
    fn animate(&mut self, t: &mut crate::flow::Style, samples: &[LayoutSample], multicol: bool) {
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
                A::RowGap => {
                    let normal = matches!(v, LayoutValue::Size(Size::Auto));
                    inherit_gap(&mut t.grid_template_rows, normal);
                    t.gap.height = match normal {
                        true => crate::flow::LengthPercentage::length(0.0),
                        false => self.animated_lp(v),
                    };
                }
                A::ColumnGap => {
                    inherit_gap(&mut t.grid_template_columns, matches!(v, LayoutValue::Size(Size::Auto)));
                    t.gap.width = match v {
                        LayoutValue::Size(Size::Auto) => gap_normal(self.ctx, multicol),
                        v => self.animated_lp(v),
                    }
                }
                A::FlexBasis => t.flex_basis = self.animated_dimension(v),
                A::FlexGrow => t.flex_grow = number(v, t.flex_grow),
                A::FlexShrink => t.flex_shrink = number(v, t.flex_shrink),
                _ => {}
            }
        }
    }

    pub(crate) fn min_breadth(&mut self, b: Breadth) -> crate::flow::MinTrackSizingFunction {
        use crate::flow::MinTrackSizingFunction as M;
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

    pub(crate) fn max_breadth(&mut self, b: Breadth) -> crate::flow::MaxTrackSizingFunction {
        use crate::flow::MaxTrackSizingFunction as M;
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

    pub(crate) fn track_size(&mut self, t: TrackSize) -> crate::flow::TrackSizingFunction {
        use crate::flow::MaxTrackSizingFunction as M;
        match t {
            TrackSize::MinMax(a, b) => crate::flow::MinMax {
                min: self.min_breadth(a),
                max: self.max_breadth(b),
            },
            TrackSize::FitContent(l) => crate::flow::MinMax {
                min: crate::flow::MinTrackSizingFunction::auto(),
                max: match self.of(l) {
                    Lp::Px(v) => M::fit_content_px(v),
                    Lp::Fraction(f) => M::fit_content_percent(f),
                    Lp::Calc(h) => M::fit_content_calc(h),
                },
            },
        }
    }

    /// A track list's tracks, and the names of its lines: one set before each track (or `repeat()`) and one
    /// after the last, or none when no line is named. `normal_gap` is whether the gap between them is `normal`.
    pub(crate) fn tracks(
        &mut self,
        list: &[Track],
        normal_gap: bool,
    ) -> (Vec<crate::flow::GridTemplateComponent<String>>, Vec<Vec<String>>) {
        if let Some((Track::Subgrid, names)) = list.split_first() {
            let lines = crate::flow::SubgridLines {
                names: subgrid_names(names),
                inherits_gap: normal_gap,
            };
            return (vec![crate::flow::GridTemplateComponent::Subgrid(lines)], Vec::new());
        }
        let mut tracks = Vec::new();
        let mut names = line_name_sets(list, |t| {
            tracks.push(match t {
                Track::Single(s) => crate::flow::GridTemplateComponent::Single(self.track_size(*s)),
                Track::Repeat(r, inner) => {
                    let mut sizes = Vec::new();
                    let line_names = line_name_sets(inner, |t| {
                        if let Track::Single(s) = t {
                            sizes.push(self.track_size(*s));
                        }
                    });
                    crate::flow::GridTemplateComponent::Repeat(crate::flow::GridTemplateRepetition {
                        count: repetitions(*r),
                        tracks: sizes,
                        line_names,
                    })
                }
                Track::Names(_) | Track::Subgrid => unreachable!("names aren't tracks, and `subgrid` stands alone"),
            })
        });
        // Where only lines inside a `repeat()` have names, those outside still take their places.
        let names_lines =
            |t: &_| matches!(t, crate::flow::GridTemplateComponent::Repeat(r) if !r.line_names.is_empty());
        if names.is_empty() && tracks.iter().any(names_lines) {
            names.resize(tracks.len() + 1, Vec::new());
        }
        (tracks, names)
    }
}

/// How often a `repeat()` repeats.
fn repetitions(r: Repeat) -> crate::flow::RepetitionCount {
    match r {
        Repeat::Count(n) => crate::flow::RepetitionCount::Count(n),
        Repeat::AutoFill => crate::flow::RepetitionCount::AutoFill,
        Repeat::AutoFit => crate::flow::RepetitionCount::AutoFit,
    }
}

/// The names `subgrid` gives its lines: `list` is what follows it.
fn subgrid_names(list: &[Track]) -> Vec<crate::flow::SubgridNames<String>> {
    let line = |t: &Track| match t {
        Track::Names(names) => names.iter().map(|n| n.to_string()).collect(),
        _ => Vec::new(),
    };
    let mut out: Vec<crate::flow::SubgridNames<String>> = Vec::new();
    let once = crate::flow::RepetitionCount::Count(1);
    for t in list {
        match t {
            Track::Repeat(r, names) => out.push(crate::flow::SubgridNames {
                count: repetitions(*r),
                lines: names.iter().map(line).collect(),
            }),
            // Those one after another share an entry.
            t => match out.last_mut() {
                Some(last) if last.count == once => last.lines.push(line(t)),
                _ => out.push(crate::flow::SubgridNames {
                    count: once,
                    lines: vec![line(t)],
                }),
            },
        }
    }
    out
}

/// Says of an animated gap whether it's `normal`, for a subgrid.
fn inherit_gap(tracks: &mut [crate::flow::GridTemplateComponent<String>], normal: bool) {
    if let Some(crate::flow::GridTemplateComponent::Subgrid(lines)) = tracks.first_mut() {
        lines.inherits_gap = normal;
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

/// `grid-template-areas` as `ruin::flow` takes it.
pub(crate) fn areas(a: &GridAreas) -> crate::flow::GridTemplateAreas<String> {
    crate::flow::GridTemplateAreas {
        areas: a
            .areas
            .iter()
            .map(|a| crate::flow::GridTemplateArea {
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

pub(crate) fn sides<T: Copy, U>(s: [T; 4], mut f: impl FnMut(T) -> U) -> crate::flow::Rect<U> {
    crate::flow::Rect {
        top: f(s[0]),
        right: f(s[1]),
        bottom: f(s[2]),
        left: f(s[3]),
    }
}

pub(crate) fn safety(s: AlignSafety) -> crate::flow::AlignmentSafety {
    match s {
        AlignSafety::Default => crate::flow::AlignmentSafety::Default,
        AlignSafety::Safe => crate::flow::AlignmentSafety::Safe,
        AlignSafety::Unsafe => crate::flow::AlignmentSafety::Unsafe,
    }
}

pub(crate) fn content_align(a: Aligned<ContentAlign>) -> crate::flow::AlignContent {
    use crate::flow::AlignContent as A;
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

pub(crate) fn item_align(a: Aligned<ItemAlign>) -> crate::flow::AlignItems {
    use crate::flow::AlignItems as A;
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
        ItemAlign::LastBaseline => A::LAST_BASELINE,
        ItemAlign::Stretch => A::STRETCH,
        ItemAlign::Normal => A::NORMAL,
    };
    A {
        safety: safety(a.safety),
        ..keyword
    }
}

pub(crate) fn overflow(o: Overflow) -> crate::flow::Overflow {
    match o {
        Overflow::Visible => crate::flow::Overflow::Visible,
        Overflow::Clip => crate::flow::Overflow::Clip,
        Overflow::Hidden | Overflow::Held => crate::flow::Overflow::Hidden,
        Overflow::Scroll => crate::flow::Overflow::Scroll,
        // A scroll container like `scroll`, but its bar takes no room (it would only once the content overflows).
        Overflow::Auto => crate::flow::Overflow::Hidden,
    }
}

pub(crate) fn placement(l: &GridLine) -> crate::flow::GridPlacement<String> {
    match l {
        GridLine::Auto => crate::flow::GridPlacement::Auto,
        GridLine::Line(n) => crate::flow::GridPlacement::Line((*n).into()),
        GridLine::Span(n) => crate::flow::GridPlacement::Span(*n),
        GridLine::Named(n) if n.span => {
            crate::flow::GridPlacement::NamedSpan(n.name.to_string(), n.index.max(1) as u16)
        }
        GridLine::Named(n) => crate::flow::GridPlacement::NamedLine(n.name.to_string(), n.index),
    }
}

/// Converts element `owner`'s computed style to `ruin::flow`'s, resolving relative lengths through `ctx`, and noting in
/// `out` what layout must keep (see [`Lengths`]), with `samples` (its running layout tracks' values) in place of the
/// style's. An inline element that gets a box of its own (at the root, or as a flex or grid item) is block-level.
pub(crate) fn to_flow(
    s: &ComputedStyle,
    ctx: &LengthCtx,
    owner: NodeId,
    out: &mut Relative,
    samples: &[LayoutSample],
) -> crate::flow::Style {
    let mut t = style_to_flow(s, ctx, owner, out);
    if !samples.is_empty() {
        let mut l = Lengths { ctx, owner, out };
        l.animate(&mut t, samples, s.is_multicol());
    }
    if s.aspect_ratio_auto && t.aspect_ratio.is_some() {
        size_content_box(&mut t);
    }
    t
}

/// A style's insets, margins and sizes (width, height, then the min and max of each) as layout takes them: with each
/// anchor function in them settled into its physical form, or its fallback where it means nothing (see
/// [`crate::style::anchor::settle`]).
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
        let size = |v: Size| match v {
            Size::Length(l) => anchored(l),
            Size::FitContentLimit(l) => anchored(l.length()),
            _ => false,
        };
        if !(p.inset.iter().any(|&v| auto(v)) || p.margin.iter().any(|&v| auto(v)) || p.sizes.iter().any(|&v| size(v)))
        {
            return p;
        }
        use crate::style::anchor::{AnchorProp, settle};
        let positioned = s.position.out_of_flow();
        let rtl = s.used_direction() == TextDirection::Rtl;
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
            let initial = if i < 4 { Size::Auto } else { Size::None };
            let at = |l| settle(l, AnchorProp::Size { vertical: i % 2 == 1 }, positioned, rtl);
            *v = match *v {
                Size::Length(l) => at(l).map_or(initial, Size::Length),
                Size::FitContentLimit(l) => at(l.length()).map_or(initial, |v| Size::FitContentLimit(v.into())),
                s => s,
            };
        }
        p
    }
}

/// Which way items go into a grid, or into lanes, which have `grid-lanes-pack` to say that they go back to fill room too.
fn auto_flow(s: &ComputedStyle) -> crate::flow::GridAutoFlow {
    let lanes_dense = s.display.inner() == Display::GridLanes && s.columns().lanes_dense;
    match s.grid_auto_flow {
        GridAutoFlow::Row if !lanes_dense => crate::flow::GridAutoFlow::Row,
        GridAutoFlow::Column if !lanes_dense => crate::flow::GridAutoFlow::Column,
        GridAutoFlow::Row | GridAutoFlow::RowDense => crate::flow::GridAutoFlow::RowDense,
        GridAutoFlow::Column | GridAutoFlow::ColumnDense => crate::flow::GridAutoFlow::ColumnDense,
    }
}

/// `grid-lanes-direction`, of lanes alone: other boxes share their style, whatever it says.
fn lanes_direction(s: &ComputedStyle) -> crate::flow::LanesDirection {
    if s.display.inner() != Display::GridLanes {
        return crate::flow::LanesDirection::DEFAULT;
    }
    let direction = s.columns().lanes_direction;
    let axis = direction.rows.map(|rows| match rows {
        true => crate::flow::AbsoluteAxis::Vertical,
        false => crate::flow::AbsoluteAxis::Horizontal,
    });
    crate::flow::LanesDirection::new(axis, direction.fill_reverse, direction.track_reverse)
}

/// `column-gap: normal`: `1em` between columns, nothing between flex or grid tracks.
fn gap_normal(ctx: &LengthCtx, multicol: bool) -> crate::flow::LengthPercentage {
    crate::flow::LengthPercentage::length(if multicol { ctx.font_size } else { 0.0 })
}

/// Whether a box of `size` has a use for its `aspect-ratio`: CSS ignores it when both sides are given. One that's a
/// share of a size that isn't known is `auto`, and so left out after all.
pub(crate) fn ratio_matters(size: crate::flow::Size<crate::flow::Dimension>) -> bool {
    !(fixed(size.width) && fixed(size.height))
}

pub(crate) fn style_to_flow(
    s: &ComputedStyle,
    ctx: &LengthCtx,
    owner: NodeId,
    out: &mut Relative,
) -> crate::flow::Style {
    let mut l = Lengths { ctx, owner, out };
    let p = Placement::of(s);
    let size = crate::flow::Size {
        width: l.dimension(p.sizes[0]),
        height: l.dimension(p.sizes[1]),
    };
    // A query container is laid out apart from what's around it, so the tracks of the grid it's in aren't its.
    let is_apart = s.container.kind != crate::style::container::ContainerKind::Normal;
    let mut tracks = |list: &[Track], gap: &Option<_>| match list {
        // Lanes go the way `subgrid` says all the same: one track, as with no template, keeps them so.
        [Track::Subgrid, ..] if is_apart && s.display.inner() == Display::GridLanes => {
            let auto = crate::flow::MinMax {
                min: crate::flow::MinTrackSizingFunction::auto(),
                max: crate::flow::MaxTrackSizingFunction::auto(),
            };
            (vec![crate::flow::GridTemplateComponent::Single(auto)], Vec::new())
        }
        [Track::Subgrid, ..] if is_apart => (Vec::new(), Vec::new()),
        _ => l.tracks(list, gap.is_none()),
    };
    let (grid_template_columns, grid_template_column_names) = tracks(&s.grid_template_columns, &s.column_gap);
    let (grid_template_rows, grid_template_row_names) = tracks(&s.grid_template_rows, &s.row_gap);
    crate::flow::Style {
        display: match s.display.inner() {
            Display::None | Display::Contents => crate::flow::Display::None,
            // A multi-column box holds a formatting context of its own (see `View::multicol_layout`), and so does one
            // whose lines are clamped.
            Display::Block if s.is_multicol() || s.clamped_to().is_some() => crate::flow::Display::FlowRoot,
            Display::Block | Display::Inline => crate::flow::Display::Block,
            // An inline box lays out what's in it as the block it is inside; where it sits is its text's (see
            // `View::inline_layout`), or a flex or grid container's when it's their item.
            Display::FlowRoot | Display::InlineBlock => crate::flow::Display::FlowRoot,
            // A ruby is laid out by `View::ruby_layout`, which `ruin::flow` doesn't see: to it, it holds a
            // formatting context of its own.
            Display::Ruby => crate::flow::Display::FlowRoot,
            // So is a custom layout's box, which `View::custom_layout` lays out (or, while its layout isn't defined,
            // `ruin::flow` does, as a flow root).
            Display::Layout => crate::flow::Display::FlowRoot,
            // And a formula, which `View::math_layout` lays out.
            Display::Math => crate::flow::Display::FlowRoot,
            // And a table with its parts, which `View::table_layout` lays out. A part outside a table (floated, say)
            // is a block.
            Display::Table
            | Display::TableRow
            | Display::TableRowGroup
            | Display::TableHeaderGroup
            | Display::TableFooterGroup
            | Display::TableColumn
            | Display::TableColumnGroup => crate::flow::Display::FlowRoot,
            Display::Flex | Display::InlineFlex => crate::flow::Display::Flex,
            Display::Grid | Display::InlineGrid => crate::flow::Display::Grid,
            Display::GridLanes | Display::InlineGridLanes => crate::flow::Display::GridLanes,
            Display::ListItem
            | Display::ListItemFlowRoot
            | Display::InlineListItem
            | Display::InlineListItemFlowRoot
            | Display::InlineMath
            | Display::InlineTable
            | Display::TableCell
            | Display::TableCaption
            | Display::RubyText => unreachable!("inner display strips what a box is outside"),
        },
        item: match s.display.inner() {
            Display::Table => crate::flow::ItemKind::Table,
            _ => crate::flow::ItemKind::Plain,
        },
        text_align: split::legacy_align(s),
        direction: match s.used_direction() {
            TextDirection::Ltr => crate::flow::Direction::Ltr,
            TextDirection::Rtl => crate::flow::Direction::Rtl,
        },
        box_sizing: match s.box_sizing {
            BoxSizing::ContentBox => crate::flow::BoxSizing::ContentBox,
            BoxSizing::BorderBox => crate::flow::BoxSizing::BorderBox,
        },
        overflow: {
            let mut o = crate::flow::Point {
                x: overflow(s.overflow_x),
                y: overflow(s.overflow_y),
            };
            // One that keeps room for a bar it may not have is laid out as one that has it.
            if s.scrollbar_gutter != crate::style::computed::ScrollbarGutter::Auto {
                let down = if s.writing_mode.is_vertical() {
                    &mut o.x
                } else {
                    &mut o.y
                };
                if *down == crate::flow::Overflow::Hidden {
                    *down = crate::flow::Overflow::Scroll;
                }
            }
            o
        },
        scrollbars: crate::flow::Scrollbars::NONE,
        position: match s.position {
            Position::Static => crate::flow::Position::Static,
            Position::Relative => crate::flow::Position::Relative,
            Position::Absolute => crate::flow::Position::Absolute,
            Position::Fixed => crate::flow::Position::Fixed,
            Position::Held => crate::flow::Position::Held,
        },
        inset: sides(p.inset, |v| l.lpa(v)),
        size,
        min_size: crate::flow::Size {
            width: l.least(p.sizes[2], s.aspect_ratio.is_some()),
            height: l.least(p.sizes[3], s.aspect_ratio.is_some()),
        },
        max_size: crate::flow::Size {
            width: l.limit(p.sizes[4]),
            height: l.limit(p.sizes[5]),
        },
        // Even with both sizes given: a flex item's `flex-basis: content` and its smallest size still go by it.
        aspect_ratio: s.aspect_ratio,
        line_baseline: match s.baseline_source {
            BaselineSource::Auto => crate::flow::LineBaseline::Content,
            BaselineSource::First => crate::flow::LineBaseline::First,
            BaselineSource::Last => crate::flow::LineBaseline::Last,
        },
        margin: sides(p.margin, |v| l.lpa(v)),
        padding: sides(s.padding, |v| l.lp(v)),
        border: sides([0, 1, 2, 3], |side| {
            crate::flow::LengthPercentage::length(s.border_px(side, ctx))
        }),
        align_items: s.align_items.map_or(crate::flow::AlignItems::NORMAL, item_align),
        align_self: s.align_self.map(item_align),
        justify_items: s.justify_items.map_or(crate::flow::AlignItems::NORMAL, item_align),
        justify_self: s.justify_self.map(item_align),
        align_content: s.align_content.map_or(crate::flow::AlignContent::NORMAL, content_align),
        justify_content: s
            .justify_content
            .map_or(crate::flow::AlignContent::NORMAL, content_align),
        gap: crate::flow::Size {
            width: s
                .column_gap
                .map_or_else(|| gap_normal(ctx, s.is_multicol()), |g| l.lp(g)),
            height: s
                .row_gap
                .map_or(crate::flow::LengthPercentage::length(0.0), |g| l.lp(g)),
        },
        flex_direction: match s.flex_direction {
            FlexDirection::Row => crate::flow::FlexDirection::Row,
            FlexDirection::RowReverse => crate::flow::FlexDirection::RowReverse,
            FlexDirection::Column => crate::flow::FlexDirection::Column,
            FlexDirection::ColumnReverse => crate::flow::FlexDirection::ColumnReverse,
        },
        flex_wrap: match s.flex_wrap {
            FlexWrap::NoWrap => crate::flow::FlexWrap::NoWrap,
            FlexWrap::Wrap => crate::flow::FlexWrap::Wrap,
            FlexWrap::WrapReverse => crate::flow::FlexWrap::WrapReverse,
            FlexWrap::Balance => crate::flow::FlexWrap::Balance,
            FlexWrap::BalanceReverse => crate::flow::FlexWrap::BalanceReverse,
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
        grid_auto_flow: auto_flow(s),
        fit_tolerance: match (s.display, s.columns().fit_tolerance) {
            (Display::GridLanes | Display::InlineGridLanes, Some(tolerance)) => l.lp(tolerance),
            // `normal` is `1em`.
            (Display::GridLanes | Display::InlineGridLanes, None) => {
                crate::flow::LengthPercentage::length(ctx.font_size)
            }
            // Boxes with the same style share it, whatever the size of their text.
            _ => crate::flow::LengthPercentage::length(0.0),
        },
        lanes_direction: lanes_direction(s),
        grid_column: crate::flow::Line {
            start: placement(&s.grid_column.0),
            end: placement(&s.grid_column.1),
        },
        grid_row: crate::flow::Line {
            start: placement(&s.grid_row.0),
            end: placement(&s.grid_row.1),
        },
        contain: {
            let mut c = crate::flow::Contain::NONE;
            // `container-type` applies containment with `contain`'s.
            let contain = s.containment();
            if contain.layout {
                c |= crate::flow::Contain::LAYOUT;
            }
            if contain.paint {
                c |= crate::flow::Contain::PAINT;
            }
            // Text is horizontal, so the inline axis is the width.
            if contain.inline_size {
                c |= crate::flow::Contain::INLINE_SIZE;
            }
            if contain.block_size {
                c |= crate::flow::Contain::BLOCK_SIZE;
            }
            // A transform, a filter or an effect holds out-of-flow descendants, as in CSS a transform or a filter does.
            if holds_fixed(s) {
                c |= crate::flow::Contain::POSITIONED;
            }
            if s.scrollbar_gutter == crate::style::computed::ScrollbarGutter::StableBothEdges {
                c |= crate::flow::Contain::BOTH_GUTTERS;
            }
            if s.will_change.position() {
                c |= crate::flow::Contain::HOLDS_ABSOLUTE;
            }
            if s.clamped_to().is_some() {
                c |= crate::flow::Contain::FLOATS_OUT;
            }
            if s.position.out_of_flow() && (s.display.is_inline() || s.display.is_inline_box()) {
                c |= crate::flow::Contain::INLINE_STATIC;
            }
            // Text alignment also positions an inline static position where
            // no text was built, independently of legacy block alignment.
            use crate::style::computed::TextAlign as Align;
            match s.text_align {
                Align::Center | Align::LegacyCenter => c |= crate::flow::Contain::LINE_CENTER,
                Align::End => c |= crate::flow::Contain::LINE_END,
                Align::Left | Align::LegacyLeft if s.used_direction() == TextDirection::Rtl => {
                    c |= crate::flow::Contain::LINE_END
                }
                Align::Right | Align::LegacyRight if s.used_direction() == TextDirection::Ltr => {
                    c |= crate::flow::Contain::LINE_END
                }
                _ => (),
            }
            if s.overlay.is_on() {
                c |= crate::flow::Contain::TOP_LAYER;
            }
            if s.display == Display::Inline && s.float == Float::None && !s.position.out_of_flow() {
                c |= crate::flow::Contain::SHARES_THROUGH;
            }
            c
        },
        clamp: s.clamped_to().and_then(|c| crate::flow::Clamp::new(c.lines, c.height)),
        contain_intrinsic: match &s.skipping {
            Some(k) => {
                let mut px = |i: usize| match k.intrinsic[i].length.map(|v| l.of(v)) {
                    Some(Lp::Px(v)) => v,
                    _ => 0.0,
                };
                crate::flow::Size {
                    width: px(0),
                    height: px(1),
                }
            }
            None => crate::flow::Size::ZERO,
        },
        // An absolutely positioned box isn't floated (CSS 2.2 9.7).
        float: match (s.float, s.position) {
            (_, Position::Absolute | Position::Fixed | Position::Held) | (Float::None, _) => crate::flow::Float::None,
            (Float::Left, _) => crate::flow::Float::Left,
            (Float::Right, _) => crate::flow::Float::Right,
        },
        clear: clear(s),
        ..Default::default()
    }
}

/// The floats a box styled `s` goes under.
pub(crate) fn clear(s: &ComputedStyle) -> crate::flow::Clear {
    match s.clear {
        Clear::None => crate::flow::Clear::None,
        Clear::Left => crate::flow::Clear::Left,
        Clear::Right => crate::flow::Clear::Right,
        Clear::Both => crate::flow::Clear::Both,
    }
}
