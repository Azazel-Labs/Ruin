//! Applying a declaration to a computed style.

use super::*;

/// Whether a declaration resolves before the others: font size (other lengths' `em` depends on it) and the
/// `math-depth` it may be by, custom
/// properties, `direction` and `writing-mode` (flow-relative properties map by them) and `accent-color` (the user
/// agent's controls are drawn in it).
pub fn is_early(d: &Decl) -> bool {
    matches!(
        d,
        Decl::FontSize(_)
            | Decl::MathDepth(_)
            // `ex`, `ch` and the like are of the font these choose.
            | Decl::FontFamily(_)
            | Decl::FontWeight(_)
            | Decl::FontStyle(_)
            | Decl::Wide(
                "font-size"
                    | "font-family"
                    | "font-weight"
                    | "font-style"
                    | "math-depth"
                    | "direction"
                    | "writing-mode"
                    | "text-orientation",
                _
            )
            | Decl::Direction(_)
            | Decl::WritingMode(_)
            // `ch` is a height where a `0` stands upright.
            | Decl::TextOrientation(_)
            | Decl::ColorAdjust(ColorAdjustDecl::AccentColor(_))
            | Decl::Wide("accent-color", _)
            | Decl::Custom(..)
    ) || matches!(d, Decl::Wide(name, _) if font_details::is_longhand(name))
        // Colors change no letter's size.
        || matches!(d, Decl::FontDetail(d) if !matches!(d, FontDetailDecl::Palette(_)))
}

/// The size in pixels font size `v` computes to on element `s`, whose parent is `parent`.
pub fn font_size(
    v: &FontSizeValue,
    s: &ComputedStyle,
    parent: &ComputedStyle,
    root: Root,
    viewport: (f32, f32),
) -> f32 {
    let base = parent.font_size;
    match *v {
        FontSizeValue::Px(px) => px,
        FontSizeValue::Smaller => base / 1.2,
        FontSizeValue::Larger => base * 1.2,
        FontSizeValue::Math => Math::size(base, parent.math.depth(), s.math.depth()),
        FontSizeValue::Length(l) => {
            // `em`, `lh`, `ex` and percentages are of the parent's font and line height here.
            let ctx = LengthCtx {
                font_size: base,
                line_height: parent.lh(),
                root_font_size: root.font_size,
                root_line_height: root.line_height,
                viewport,
                container: s.length_ctx(root, viewport).container,
                units: parent.font_units(),
                root_units: root.units,
            };
            l.resolve(base, &ctx)
        }
    }
}

/// Whether a declaration's computed value depends on the viewport's size: a font size or line height in a
/// viewport unit (other lengths stay relative until layout).
pub fn uses_viewport(d: &Decl) -> bool {
    match d {
        // Explicit inheritance can freeze a parent's viewport-relative lengths into pixels.
        Decl::Wide(
            name,
            CssWide::Inherit | CssWide::Unset | CssWide::Revert | CssWide::RevertLayer | CssWide::RevertRule,
        ) => wide::freezes_lengths(name),
        Decl::FontSize(FontSizeValue::Length(l))
        | Decl::LineHeight(LineHeightValue::Length(l))
        | Decl::TextStrokeWidth(l)
        | Decl::LetterSpacing(l)
        | Decl::VerticalAlignLength(l) => l.uses_viewport(),
        Decl::BorderSpacing(x, y) => x.uses_viewport() || y.uses_viewport(),
        Decl::TextDecorationThickness(DecorationThickness::Length(l)) | Decl::TextUnderlineOffset(Some(l)) => {
            l.uses_viewport()
        }
        Decl::ListStyleImage(Some(v)) => lists::image_uses_viewport(v),
        Decl::Content(v) => v.images().any(|i| lists::image_uses_viewport(i)),
        Decl::Spacing(v) => v.uses_viewport(),
        Decl::TextShadow(v) => v.iter().any(|s| [s.x, s.y, s.blur].iter().any(|l| l.uses_viewport())),
        _ => false,
    }
}

/// Applies a declaration to `s`, whose parent's computed style is `parent`.
/// The style's animations, to set one of: made (from the initial ones) if it has none, and its own.
pub(crate) fn animations(s: &mut ComputedStyle) -> &mut Animations {
    Arc::make_mut(s.animations.get_or_insert_with(|| Arc::new(Animations::initial())))
}

/// The style's border image, to set one of its parts: made (from the initial one) if it has none, and its own.
pub(crate) fn border_image(s: &mut ComputedStyle) -> &mut crate::style::border_image::BorderImage {
    Arc::make_mut(
        s.border_image
            .get_or_insert_with(|| Arc::new(crate::style::border_image::BorderImage::initial())),
    )
}

/// The style's transitions, to set one of: made (from the initial ones) if it has none, and its own.
pub(crate) fn transitions(s: &mut ComputedStyle) -> &mut Transitions {
    Arc::make_mut(s.transitions.get_or_insert_with(|| Arc::new(Transitions::initial())))
}

pub fn apply(s: &mut ComputedStyle, d: &Decl, parent: &ComputedStyle, root: Root, viewport: (f32, f32)) {
    match d {
        Decl::Wide(name, keyword) => wide::apply(s, name, *keyword, parent, root, viewport),
        Decl::Logical(_, d) => match logical::flow_relative(s) {
            Some(sides) => apply(s, &logical::mapped(d, sides), parent, root, viewport),
            None => apply(s, d, parent, root, viewport),
        },
        Decl::Display(v) => {
            s.display = *v;
            s.line_clamp.set_boxed(false);
            if s.layout_name().is_some() {
                s.set_layout_name(None);
            }
        }
        Decl::DisplayLayout(name) => {
            s.display = Display::Layout;
            s.line_clamp.set_boxed(false);
            s.set_layout_name(Some(name.clone()));
        }
        Decl::Position(v) => s.position = *v,
        Decl::ZIndex(v) => s.z_index = *v,
        Decl::Inset(i, v) => s.inset[*i] = *v,
        Decl::Width(v) => s.width = *v,
        Decl::Height(v) => s.height = *v,
        Decl::MinWidth(v) => s.min_width = *v,
        Decl::MinHeight(v) => s.min_height = *v,
        Decl::MaxWidth(v) => s.max_width = *v,
        Decl::MaxHeight(v) => s.max_height = *v,
        Decl::AspectRatio(v) => (s.aspect_ratio, s.aspect_ratio_auto) = (*v, false),
        Decl::AutoAspectRatio(v) => (s.aspect_ratio, s.aspect_ratio_auto) = (Some(*v), true),
        Decl::BoxSizing(v) => s.box_sizing = *v,
        Decl::Float(v) => s.float = *v,
        Decl::Clear(v) => s.clear = *v,
        Decl::Contain(v) => s.contain = *v,
        Decl::ContainerType(kind, scroll) => (s.container.kind, s.container.scroll) = (*kind, *scroll),
        Decl::ContainerName(v) => s.container.names.clone_from(v),
        Decl::OverflowX(v) => s.overflow_x = *v,
        Decl::OverflowY(v) => s.overflow_y = *v,
        Decl::Margin(i, v) => s.margin[*i] = *v,
        Decl::Padding(i, v) => s.padding[*i] = *v,
        Decl::RowGap(v) => s.row_gap = *v,
        Decl::ColumnGap(v) => s.column_gap = *v,
        Decl::FlexDirection(v) => s.flex_direction = *v,
        Decl::FlexWrap(v) => s.flex_wrap = *v,
        Decl::FlexLineCount(v) => s.flex_line_count = *v,
        Decl::FlexGrow(v) => s.flex_grow = *v,
        Decl::FlexShrink(v) => s.flex_shrink = *v,
        Decl::FlexBasis(v) => s.flex_basis = *v,
        Decl::Order(v) => s.order = *v,
        Decl::JustifyContent(v) => s.justify_content = *v,
        Decl::AlignContent(v) => s.align_content = *v,
        Decl::AlignItems(v) => s.align_items = *v,
        Decl::AlignSelf(v) => s.align_self = *v,
        Decl::JustifyItems(v) => s.justify_items = *v,
        Decl::JustifySelf(v) => s.justify_self = *v,
        Decl::GridTemplateColumns(v) => s.grid_template_columns = v.clone(),
        Decl::GridTemplateRows(v) => s.grid_template_rows = v.clone(),
        Decl::GridAutoColumns(v) => s.grid_auto_columns = v.clone(),
        Decl::GridAutoRows(v) => s.grid_auto_rows = v.clone(),
        Decl::GridTemplateAreas(v) => s.grid_template_areas = v.clone(),
        Decl::GridColumnStart(v) => s.grid_column.0 = v.clone(),
        Decl::GridColumnEnd(v) => s.grid_column.1 = v.clone(),
        Decl::GridRowStart(v) => s.grid_row.0 = v.clone(),
        Decl::GridRowEnd(v) => s.grid_row.1 = v.clone(),
        Decl::GridAutoFlow(v) => s.grid_auto_flow = *v,
        Decl::FitTolerance(v) => s.set_columns(|c| c.fit_tolerance = *v),
        Decl::LanesDirection(v) => s.set_columns(|c| c.lanes_direction = *v),
        Decl::LanesPack(v) => s.set_columns(|c| c.lanes_dense = *v),
        Decl::BackgroundColor(v) => s.background_color = *v,
        Decl::BackgroundImage(v) => s.background_image = image_set::picked_layers(v, root.density),
        Decl::BackgroundPosition(v) => s.background_position = v.clone(),
        Decl::BackgroundSize(v) => s.background_size = v.clone(),
        Decl::BackgroundRepeat(v) => s.background_repeat = v.clone(),
        Decl::BackgroundPositionX(v) => s.background_position = backgrounds::with_axis(&s.background_position, 0, v),
        Decl::BackgroundPositionY(v) => s.background_position = backgrounds::with_axis(&s.background_position, 1, v),
        Decl::BackgroundClip(v) => {
            s.background_layers = BackgroundLayers::edited(&s.background_layers, |l| l.clip.clone_from(v))
        }
        Decl::BackgroundOrigin(v) => {
            s.background_layers = BackgroundLayers::edited(&s.background_layers, |l| l.origin.clone_from(v))
        }
        Decl::BackgroundAttachment(v) => {
            s.background_layers = BackgroundLayers::edited(&s.background_layers, |l| l.attachment.clone_from(v))
        }
        Decl::BackgroundBlendMode(v) => {
            s.background_layers = BackgroundLayers::edited(&s.background_layers, |l| l.blend.clone_from(v))
        }
        Decl::BorderWidth(i, v) => s.border_width[*i] = *v,
        Decl::BorderStyle(i, v) => {
            let hidden = *v == BorderStyle::Hidden;
            s.border_style[*i] = if hidden { BorderStyle::None } else { *v };
            s.set_border_hidden(*i, hidden);
        }
        Decl::BorderColor(i, v) => s.border_color[*i] = *v,
        Decl::OutlineWidth(v) => s.outline_width = *v,
        Decl::OutlineStyle(v) => s.outline_style = *v,
        Decl::OutlineColor(v) => s.outline_color = *v,
        Decl::OutlineOffset(v) => s.outline_offset = *v,
        Decl::BorderRadius(i, v) => s.set_corner(*i, *v),
        Decl::CornerShape(i, v) => s.set_corner_shape(*i, *v),
        Decl::BoxShadow(v) => s.box_shadow = v.clone(),
        Decl::TextShadow(v) => {
            s.text_shadow_set = true;
            // Lengths in pixels here, so text that inherits the shadow keeps its size.
            let ctx = s.length_ctx(root, viewport);
            let px = |l: Length| Length::Px(l.resolve(s.font_size, &ctx));
            s.text_shadow = if v
                .iter()
                .all(|sh| [sh.x, sh.y, sh.blur].iter().all(|l| matches!(l, Length::Px(_))))
            {
                v.clone()
            } else {
                v.iter()
                    .map(|sh| Shadow {
                        x: px(sh.x),
                        y: px(sh.y),
                        blur: px(sh.blur),
                        ..*sh
                    })
                    .collect()
            };
        }
        Decl::Opacity(v) => s.opacity = *v,
        Decl::Isolation(v) => s.isolation = *v,
        Decl::ViewTransitionName(n) => s.set_view_transition(|v| v.name = n.clone()),
        Decl::ViewTransitionClass(c) => s.set_view_transition(|v| v.classes = c.clone()),
        Decl::AnchorName(v) => s.set_anchoring(|a| a.names = v.clone()),
        Decl::PositionAnchor(v) => s.set_anchoring(|a| a.default = *v),
        Decl::AnchorScope(v) => s.set_anchoring(|a| a.scope = v.clone()),
        Decl::PositionArea(v) => s.set_anchoring(|a| a.area = *v),
        Decl::PositionTryFallbacks(v) => s.set_anchoring(|a| a.fallbacks = v.clone()),
        Decl::PositionTryOrder(v) => s.set_anchoring(|a| a.try_order = *v),
        Decl::PositionVisibility(v) => s.set_anchoring(|a| a.visibility = *v),
        Decl::MixBlendMode(v) => s.mix_blend_mode = *v,
        Decl::Filter(v) => s.filter = v.clone(),
        Decl::BackdropFilter(v) => s.backdrop_filter = v.clone(),
        Decl::Effect(v) => s.effect = v.clone(),
        Decl::Appearance(v) => s.set_look(v.clone()),
        Decl::HostBend(v) => s.host_bend = *v,
        Decl::TransitionProperty(v) => transitions(s).property = v.clone(),
        Decl::TransitionDuration(v) => transitions(s).duration = v.clone(),
        Decl::TransitionDelay(v) => transitions(s).delay = v.clone(),
        Decl::TransitionBehavior(v) => transitions(s).behavior = v.clone(),
        Decl::TransitionTimingFunction(v) => transitions(s).easing = v.clone(),
        Decl::AnimationName(v) => animations(s).name = v.clone(),
        Decl::AnimationDuration(v) => animations(s).duration = v.clone(),
        Decl::AnimationTimingFunction(v) => animations(s).easing = v.clone(),
        Decl::AnimationDelay(v) => animations(s).delay = v.clone(),
        Decl::AnimationIterationCount(v) => animations(s).iterations = v.clone(),
        Decl::AnimationDirection(v) => animations(s).direction = v.clone(),
        Decl::AnimationFillMode(v) => animations(s).fill = v.clone(),
        Decl::AnimationPlayState(v) => animations(s).paused = v.clone(),
        Decl::AnimationTimeline(v) => animations(s).timeline = v.clone(),
        Decl::AnimationRangeStart(v) => animations(s).range_start = v.clone(),
        Decl::AnimationRangeEnd(v) => animations(s).range_end = v.clone(),
        Decl::AnimationComposition(v) => animations(s).composition = v.clone(),
        Decl::ScrollTimelineName(v) => s.set_timelines(|t| t.scroll_name = v.clone()),
        Decl::ScrollTimelineAxis(v) => s.set_timelines(|t| t.scroll_axis = v.clone()),
        Decl::ViewTimelineName(v) => s.set_timelines(|t| t.view_name = v.clone()),
        Decl::ViewTimelineAxis(v) => s.set_timelines(|t| t.view_axis = v.clone()),
        Decl::ViewTimelineInset(v) => s.set_timelines(|t| t.view_inset = v.clone()),
        Decl::TimelineScope(v) => s.set_timelines(|t| t.scope = v.clone()),
        Decl::AnimationTrigger(v) => animations(s).trigger = v.clone(),
        Decl::TriggerScope(v) => s.set_timelines(|t| t.trigger_scope = v.clone()),
        Decl::EventTriggerName(v) => s.set_timelines(|t| t.events.name = v.clone()),
        Decl::EventTriggerSource(v) => s.set_timelines(|t| t.events.source = v.clone()),
        Decl::TimelineTriggerName(v) => s.set_timelines(|t| t.triggers.name = v.clone()),
        Decl::TimelineTriggerSource(v) => s.set_timelines(|t| t.triggers.source = v.clone()),
        Decl::TimelineTriggerActivationStart(v) => s.set_timelines(|t| t.triggers.activation_start = v.clone()),
        Decl::TimelineTriggerActivationEnd(v) => s.set_timelines(|t| t.triggers.activation_end = v.clone()),
        Decl::TimelineTriggerActiveStart(v) => s.set_timelines(|t| t.triggers.active_start = v.clone()),
        Decl::TimelineTriggerActiveEnd(v) => s.set_timelines(|t| t.triggers.active_end = v.clone()),
        Decl::Transform(v) => s.transform = v.clone(),
        Decl::FontFeatureSettings(v) => s.set_font_details(|d| d.features = v.clone()),
        Decl::FontLanguageOverride(v) => s.set_font_details(|d| d.language_override = *v),
        Decl::FontKerning(v) => s.font_kerning = *v,
        Decl::FontVariantLigatures(v) => s.font_variant_ligatures = *v,
        Decl::FontVariantCaps(v) => s.font_variant_caps = *v,
        Decl::FontVariantPosition(v) => s.font_variant_position = *v,
        Decl::FontVariantEastAsian(v) => s.font_variant_east_asian = *v,
        Decl::FontVariantAlternates(v, names) => font_features::set_alternates(s, *v, names),
        Decl::FontVariantNumeric(v) => s.font_variant_numeric = *v,
        Decl::Translate(v) => s.set_individual_transform(|i| &mut i.translate, v.clone()),
        Decl::Rotate(v) => s.set_individual_transform(|i| &mut i.rotate, v.clone()),
        Decl::Scale(v) => s.set_individual_transform(|i| &mut i.scale, v.clone()),
        Decl::TransformOrigin(x, y) => s.transform_origin = (*x, *y),
        Decl::Perspective(v) => s.perspective = *v,
        Decl::Spatial(v) => s.spatial.set_page(*v),
        Decl::PerspectiveOrigin(x, y) => s.perspective_origin = (*x, *y),
        Decl::BaselineSource(v) => s.baseline_source = *v,
        Decl::BackfaceVisibility(v) => s.backface_visibility = *v,
        Decl::TransformStyle(v) => s.transform_style = *v,
        Decl::TransformBox(v) => s.set_motion(|m| m.transform_box = *v),
        Decl::OffsetPath(path, coord_box) => s.set_motion(|m| (m.path, m.coord_box) = (path.clone(), *coord_box)),
        Decl::OffsetDistance(v) => s.set_motion(|m| m.distance = *v),
        Decl::OffsetRotate(v) => s.set_motion(|m| m.rotate = *v),
        Decl::OffsetAnchor(v) => s.set_motion(|m| m.anchor = *v),
        Decl::OffsetPosition(v) => s.set_motion(|m| m.position = *v),
        Decl::TextStrokeWidth(v) => {
            s.text_stroke_width_set = true;
            s.text_stroke_width = v.resolve(0.0, &s.length_ctx(root, viewport)).max(0.0);
        }
        Decl::TextStrokeColor(v) => {
            s.text_stroke_color = *v;
            s.text_stroke_set = true;
        }
        Decl::TextFillColor(v) => {
            s.text_fill_color = *v;
            s.text_fill_set = true;
        }
        Decl::Color(v) => {
            s.color = v.resolve(parent.color);
            s.color_set = matches!(v, ColorValue::Color(_));
        }
        Decl::FontFamily(v) => s.font_family = v.clone(),
        Decl::FontSize(v) => {
            s.math.set_sized(matches!(v, FontSizeValue::Math));
            s.font_size = font_size(v, s, parent, root, viewport);
        }
        Decl::FontWeight(v) => {
            let w = parent.font_weight;
            s.font_weight = match *v {
                FontWeightValue::Absolute(n) => n,
                FontWeightValue::Bolder if w < 350 => 400,
                FontWeightValue::Bolder if w < 550 => 700,
                FontWeightValue::Bolder => 900,
                FontWeightValue::Lighter if w < 550 => 100,
                FontWeightValue::Lighter if w < 750 => 400,
                FontWeightValue::Lighter => 700,
            }
        }
        Decl::FontStyle(v) => s.font_style = *v,
        Decl::LineHeight(v) => {
            s.line_height = match *v {
                LineHeightValue::Normal => LineHeight::Normal,
                LineHeightValue::Number(n) => LineHeight::Number(n),
                LineHeightValue::Length(l) => {
                    // Percentages are of the font size, and `lh` of the parent's line height.
                    let ctx = LengthCtx {
                        line_height: parent.lh(),
                        ..s.length_ctx(root, viewport)
                    };
                    LineHeight::Px(l.resolve(s.font_size, &ctx))
                }
            }
        }
        Decl::TextAlign(v) => s.text_align = *v,
        Decl::TextAlignHeading => {
            s.text_align = match parent.text_align {
                TextAlign::Start => TextAlign::Center,
                a => a,
            }
        }
        Decl::Direction(v) => s.direction = *v,
        Decl::UnicodeBidi(v) => s.unicode_bidi = *v,
        Decl::WritingMode(v) => s.writing_mode = *v,
        Decl::TextOrientation(v) => s.text_orientation = *v,
        Decl::TextCombine(v) => s.text_combine = *v,
        Decl::WhiteSpaceCollapse(v) => s.white_space.collapse = *v,
        Decl::TextWrapMode(v) => s.white_space.wrap = *v,
        Decl::Spacing(v) => v.apply(s, s.font_size, &s.length_ctx(root, viewport)),
        Decl::OverflowWrap(v) => s.overflow_wrap = *v,
        Decl::WordBreak(v) => s.word_break = *v,
        Decl::TextOverflow(v) => s.text_overflow = *v,
        Decl::Clamp(c) => c.apply(s),
        Decl::TextFit(v) => s.text_fit = *v,
        Decl::TextTransform(v) => s.text_transform = *v,
        // Computed to pixels where it's declared, so descendants with another font size inherit those pixels;
        // a percentage is of the font size, as CSS Text 4 has it.
        Decl::LetterSpacing(l) => s.letter_spacing = l.resolve(s.font_size, &s.length_ctx(root, viewport)),
        Decl::Content(v) => s.content = content::computed(v, root.density, &s.length_ctx(root, viewport)),
        Decl::ListStyleType(v) => s.list_style_type = v.clone(),
        Decl::ListStylePosition(v) => s.list_style_position = *v,
        Decl::ListStyleImage(v) => {
            s.list_style_image = lists::computed_image(v.as_deref(), root.density, &s.length_ctx(root, viewport))
        }
        Decl::Quotes(v) => s.quotes = v.clone(),
        Decl::CounterSet(v) => crate::style::counters::Operations::edit(&mut s.counters, |ops| ops.set = v.clone()),
        Decl::CounterIncrement(v) => {
            crate::style::counters::Operations::edit(&mut s.counters, |ops| ops.increment = v.clone())
        }
        Decl::CounterReset(v) => crate::style::counters::Operations::edit(&mut s.counters, |ops| ops.reset = v.clone()),
        // (It's a shorthand: it sets `baseline-source` too.)
        Decl::VerticalAlign(v) => (s.vertical_align, s.baseline_source) = (*v, BaselineSource::Auto),
        Decl::VerticalAlignLength(Length::Percent(p)) => {
            (s.vertical_align, s.baseline_source) = (VerticalAlign::Percent(*p), BaselineSource::Auto);
        }
        Decl::VerticalAlignLength(l) => {
            s.vertical_align = VerticalAlign::Px(l.resolve(s.font_size, &s.length_ctx(root, viewport)));
            s.baseline_source = BaselineSource::Auto;
        }
        Decl::TextDecorationLine(v) => s.text_decoration_line = *v,
        Decl::TextDecorationColor(v) => s.text_decoration_color = *v,
        Decl::TextDecorationStyle(v) => s.text_decoration_style = *v,
        Decl::TextUnderlineOffset(v) => {
            let offset = v.map(|l| wide_values::get(&l, &s.length_ctx(root, viewport), true));
            s.set_decor(|d| d.underline_offset = offset);
        }
        Decl::TextUnderlinePosition(v) => s.set_decor(|d| d.underline_position = *v),
        Decl::TextDecorationSkipInk(v) => s.set_decor(|d| d.skip_ink = *v),
        Decl::TextEmphasisStyle(v) => s.set_decor(|d| d.emphasis_style = v.clone()),
        Decl::TextEmphasisColor(v) => s.set_decor(|d| d.emphasis_color = *v),
        Decl::TextEmphasisPosition(v) => s.set_decor(|d| d.emphasis_position = *v),
        Decl::CaretColor(v) => s.set_decor(|d| d.caret_color = *v),
        Decl::TextDecorationThickness(v) => {
            s.text_decoration_thickness = match *v {
                DecorationThickness::Length(l) => {
                    DecorationThickness::Length(wide_values::get(&l, &s.length_ctx(root, viewport), true))
                }
                value => value,
            };
        }
        Decl::Visibility(v) => s.visibility = *v,
        Decl::ObjectFit(v) => s.object_fit = *v,
        Decl::ObjectPosition(v) => s.object_position = *v,
        Decl::ImageRendering(v) => s.image_rendering = *v,
        Decl::BoxRendering(v) => s.crisp_edges = v.at(root.density),
        Decl::ImageOrientation(v) => s.image_orientation = *v,
        Decl::ImageTint(v) => s.image_tint = *v,
        Decl::ColorAdjust(d) => d.apply(s),
        // The cascade then gives one the document opened its place.
        Decl::Overlay(on) => s.overlay = if *on { Overlay::TOP } else { Overlay::NONE },
        Decl::Accent(target, contrast) => color_adjust::apply_accent(s, *target, *contrast),
        Decl::BorderImageSource(v) => {
            if v.is_some() || s.border_image.is_some() {
                border_image(s).source = v.as_ref().map(|v| v.picked(root.density));
            }
        }
        Decl::BorderImageSlice(v, fill) => (border_image(s).slice, border_image(s).fill) = (**v, *fill),
        Decl::BorderImageWidth(v) => border_image(s).width = *v,
        Decl::BorderImageOutset(v) => border_image(s).outset = *v,
        Decl::BorderImageRepeat(v) => border_image(s).repeat = *v,
        Decl::Cursor(v) => s.cursor = v.clone(),
        Decl::PointerEvents(v) => s.pointer_events = *v,
        Decl::Navigation(side, v) => {
            s.navigation_inherit &= !(1 << side);
            crate::style::navigation::set(&mut s.navigation, *side, v.as_deref().cloned());
        }
        Decl::RubyPosition(v) => s.ruby.position = *v,
        Decl::RubyAlign(v) => s.ruby.align = *v,
        Decl::RubyMerge(v) => s.ruby.merge = *v,
        Decl::BorderCollapse(v) => s.set_table(|t| t.collapse = *v),
        Decl::BorderSpacing(x, y) => {
            // In pixels here, as text that inherits a length in ems keeps it.
            let ctx = s.length_ctx(root, viewport);
            let spacing = [x, y].map(|l| l.resolve(0.0, &ctx).max(0.0));
            s.set_table(|t| t.spacing = spacing);
        }
        Decl::CaptionSide(v) => s.set_table(|t| t.caption_side = *v),
        Decl::EmptyCells(v) => s.set_table(|t| t.hide_empty = *v),
        Decl::TableLayout(v) => s.set_table(|t| t.fixed = *v),
        Decl::MathStyle(v) => s.math.set_style(*v),
        Decl::MathShift(v) => s.math.set_shift(*v),
        Decl::MathDepth(v) => v.apply(s, parent),
        Decl::TextBoxTrim(v) => s.text_box.trim = *v,
        Decl::TextBoxEdge(v) => s.text_box.edge = *v,
        Decl::UserSelect(v) => {
            if let Some(v) = v {
                s.user_select = v.under(parent.user_select);
            }
        }
        Decl::WindowDrag(v) => s.window_drag = *v,
        Decl::WillChange(v) => s.will_change = *v,
        Decl::ScrollbarGutter(v) => s.scrollbar_gutter = *v,
        Decl::FieldSizing(fits) => s.field_fits = *fits,
        Decl::TouchAction(v) => s.touch_action = *v,
        Decl::SpatialNavigationContain(v) => s.spatial.set_contains_navigation(*v),
        Decl::ScrollbarWidth(v) => s.scrollbar_width = *v,
        Decl::Overscroll(axis, v) => s.overscroll[*axis] = *v,
        Decl::ScrollbarColor(v) => s.scrollbar_color = v.as_deref().copied(),
        Decl::Fill(v) => Arc::make_mut(&mut s.svg).fill = (**v).clone(),
        Decl::FillRule(v) => Arc::make_mut(&mut s.svg).fill_rule = *v,
        Decl::FillOpacity(v) => Arc::make_mut(&mut s.svg).fill_opacity = *v,
        Decl::Stroke(v) => Arc::make_mut(&mut s.svg).stroke = (**v).clone(),
        Decl::StopColor(v) => Arc::make_mut(&mut s.svg).stop_color = *v,
        Decl::StopOpacity(v) => Arc::make_mut(&mut s.svg).stop_opacity = *v,
        Decl::ClipRule(v) => Arc::make_mut(&mut s.svg).clip_rule = *v,
        Decl::ClipPath(v) => s.clip_path.set_path(v.clone()),
        Decl::Clip(v) => s.clip_path.set_rect(v.as_deref().copied()),
        Decl::MaskImage(v) => s.mask_image = image_set::picked_masks(v, root.density),
        Decl::MaskType(v) => s.mask_type = *v,
        Decl::MaskPosition(v) => s.set_mask_layers(|m| m.position.clone_from(v)),
        Decl::MaskSize(v) => s.set_mask_layers(|m| m.size.clone_from(v)),
        Decl::MaskRepeat(v) => s.set_mask_layers(|m| m.repeat.clone_from(v)),
        Decl::MaskOrigin(v) => s.set_mask_layers(|m| m.origin.clone_from(v)),
        Decl::MaskClip(v) => s.set_mask_layers(|m| m.clip.clone_from(v)),
        Decl::MaskMode(v) => s.set_mask_layers(|m| m.mode.clone_from(v)),
        Decl::MaskComposite(v) => s.set_mask_layers(|m| m.composite.clone_from(v)),
        Decl::StrokeWidth(v) => Arc::make_mut(&mut s.svg).stroke_width = *v,
        Decl::StrokeLinecap(v) => Arc::make_mut(&mut s.svg).stroke_linecap = *v,
        Decl::TextAnchor(v) => Arc::make_mut(&mut s.svg).text_anchor = *v,
        Decl::DominantBaseline(v) => Arc::make_mut(&mut s.svg).dominant_baseline = *v,
        Decl::StrokeLinejoin(v) => Arc::make_mut(&mut s.svg).stroke_linejoin = *v,
        Decl::StrokeMiterlimit(v) => Arc::make_mut(&mut s.svg).stroke_miterlimit = *v,
        Decl::StrokeDasharray(v) => Arc::make_mut(&mut s.svg).stroke_dasharray = v.clone(),
        Decl::StrokeDashoffset(v) => Arc::make_mut(&mut s.svg).stroke_dashoffset = *v,
        Decl::Geometry(g, v) => s.set_geometry(*g, *v),
        Decl::VectorEffect(on) => s.set_non_scaling_stroke(*on),
        Decl::Column(c) => c.apply(s),
        Decl::Rule(r) => r.apply(s),
        Decl::FontDetail(d) => d.apply(s),
        Decl::FloatShape(c) => c.apply(s, root.density),
        Decl::ContentVisibility(v) => s.set_skipping(|k| k.content = *v),
        Decl::ContainIntrinsic(axis, v) => s.set_skipping(|k| k.intrinsic[*axis] = *v),
        Decl::OverflowAnchor(v) => s.set_skipping(|k| k.no_anchor = *v),
        Decl::ScrollSnapType(axis, mandatory) => s.set_snap(|n| (n.axis, n.mandatory) = (*axis, *mandatory)),
        Decl::ScrollSnapAlign(v) => s.set_snap(|n| n.align = *v),
        Decl::ScrollSnapStop(v) => s.set_snap(|n| n.always = *v),
        Decl::ScrollBehavior(v) => s.set_snap(|n| n.smooth = *v),
        Decl::ScrollMarkerGroup(place, tabs) => s.set_snap(|n| (n.markers, n.tabs) = (*place, *tabs)),
        Decl::ScrollTargetGroup(v) => s.set_snap(|n| n.target_group = *v),
        Decl::ScrollInitialTarget(v) => s.set_snap(|n| n.initial_target = *v),
        Decl::ScrollPadding(i, v) => s.set_snap(|n| n.padding[*i] = *v),
        Decl::ScrollMargin(i, v) => s.set_snap(|n| n.margin[*i] = *v),
        Decl::PaintOrder(v) => Arc::make_mut(&mut s.svg).paint_order = *v,
        Decl::SvgMarker(k, v) => Arc::make_mut(&mut s.svg).markers[*k] = v.clone(),
        Decl::StrokeOpacity(v) => Arc::make_mut(&mut s.svg).stroke_opacity = *v,
        Decl::Custom(..) | Decl::CustomWide(..) | Decl::Pending { .. } => {}
    }
}
