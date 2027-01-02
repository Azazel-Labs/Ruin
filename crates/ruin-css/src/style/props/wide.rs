//! CSS-wide keywords: expand shorthands once, then copy one computed property.

use super::*;
use crate::sort::Sort as _;
use std::sync::LazyLock;

/// These copies resolve lengths that ordinary computed styles leave relative until layout or paint.
pub(super) fn freezes_lengths(name: &str) -> bool {
    let name = logical::physical(name, None).unwrap_or(name);
    matches!(
        name,
        "top"
            | "right"
            | "bottom"
            | "left"
            | "width"
            | "height"
            | "min-width"
            | "min-height"
            | "max-width"
            | "max-height"
            | "row-gap"
            | "column-gap"
            | "flex-basis"
            | "background-image"
            | "background-position"
            | "background-position-x"
            | "background-position-y"
            | "background-size"
            | "box-shadow"
            | "filter"
            | "backdrop-filter"
            | "transform"
            | "translate"
            | "transform-origin"
            | "offset-distance"
            | "offset-anchor"
            | "offset-position"
            | "object-position"
            | "clip-path"
            | "clip"
            | "mask-image"
            | "mask-position"
            | "mask-size"
            | "stroke-width"
            | "stroke-dasharray"
            | "stroke-dashoffset"
            | "cx"
            | "cy"
            | "r"
            | "rx"
            | "ry"
            | "x"
            | "y"
            | "outline-width"
            | "column-width"
            | "shape-outside"
            | "shape-margin"
            | "outline-offset"
            | "border-image-source"
            | "border-image-width"
            | "border-image-outset"
            | "grid-template-columns"
            | "grid-template-rows"
            | "grid-auto-columns"
            | "grid-auto-rows"
    ) || name.starts_with("margin-")
        || name.starts_with("padding-")
        || name.starts_with("border-") && (name.ends_with("-width") || name.ends_with("-radius"))
        || rules::part(name).is_some()
}

/// Expand the registry once, so new supported longhands participate automatically. Aliases and
/// overlapping shorthands must not repeat a reset. CSS excludes direction, unicode-bidi and --*.
fn all_longhands() -> &'static [&'static str] {
    static NAMES: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
        let mut declarations = Vec::new();
        for property in PROPERTIES
            .iter()
            .filter(|p| p.name != "all" && p.status == Status::Supported)
        {
            expand(property.name, CssWide::Initial, &mut declarations);
        }
        let mut names: Vec<_> = declarations
            .into_iter()
            .filter_map(|d| {
                let Decl::Wide(name, _) = d else {
                    unreachable!("wide expansion produces longhand resets")
                };
                let name = identity::canonical(name);
                // A logical longhand repeats a physical one.
                (!matches!(name, "direction" | "unicode-bidi")
                    && !name.starts_with("--")
                    && logical::physical(name, None).is_none())
                .then_some(name)
            })
            .collect();
        names.order();
        names.dedup();
        names
    });
    &NAMES
}

pub(super) fn expand(name: &'static str, keyword: CssWide, out: &mut Vec<Decl>) {
    if name == "all" {
        out.extend(all_longhands().iter().map(|&name| Decl::Wide(name, keyword)));
        return;
    }
    let name = identity::canonical(name);
    if let Some(names) = logical::expand(name).or_else(|| multicol::longhands(name)) {
        for &name in names {
            expand(name, keyword, out);
        }
        return;
    }
    if let Some(names) = font_details::longhands(name) {
        out.extend(names.map(|name| Decl::Wide(name, keyword)));
        return;
    }
    if let Some(names) = rules::longhands(name) {
        out.extend(names.into_iter().map(|name| Decl::Wide(name, keyword)));
        return;
    }
    let names: &[&'static str] = match name {
        "app-region" | "-webkit-app-region" => &["window-drag"],
        "-webkit-text-stroke" => &["-webkit-text-stroke-width", "-webkit-text-stroke-color"],
        "list-style" => &["list-style-type", "list-style-position", "list-style-image"],
        "white-space" => &["white-space-collapse", "text-wrap-mode"],
        "text-wrap" => &["text-wrap-mode", "text-wrap-style"],
        "line-clamp" | "-webkit-line-clamp" => clamp::LONGHANDS,
        "inset" => &["top", "right", "bottom", "left"],
        "overflow" => &["overflow-x", "overflow-y"],
        "overscroll-behavior" => &["overscroll-behavior-x", "overscroll-behavior-y"],
        "contain-intrinsic-size" => &["contain-intrinsic-width", "contain-intrinsic-height"],
        "text-box" => &["text-box-trim", "text-box-edge"],
        "container" => &["container-name", "container-type"],
        "margin" => &["margin-top", "margin-right", "margin-bottom", "margin-left"],
        "padding" => &["padding-top", "padding-right", "padding-bottom", "padding-left"],
        "mask" => &[
            "mask-image",
            "mask-position",
            "mask-size",
            "mask-repeat",
            "mask-origin",
            "mask-clip",
            "mask-mode",
            "mask-composite",
        ],
        "marker" => &MARKERS,
        "scroll-padding" => &[
            "scroll-padding-top",
            "scroll-padding-right",
            "scroll-padding-bottom",
            "scroll-padding-left",
        ],
        "scroll-margin" => &[
            "scroll-margin-top",
            "scroll-margin-right",
            "scroll-margin-bottom",
            "scroll-margin-left",
        ],
        "gap" => &["row-gap", "column-gap"],
        "offset" => &[
            "offset-position",
            "offset-path",
            "offset-distance",
            "offset-rotate",
            "offset-anchor",
        ],
        "flex" => &["flex-grow", "flex-shrink", "flex-basis"],
        "flex-flow" => &["flex-direction", "flex-wrap"],
        "place-content" => &["align-content", "justify-content"],
        "place-items" => &["align-items", "justify-items"],
        "place-self" => &["align-self", "justify-self"],
        "position-try" => &["position-try-order", "position-try-fallbacks"],
        "grid-template" => &["grid-template-rows", "grid-template-columns", "grid-template-areas"],
        "grid" => &[
            "grid-template-rows",
            "grid-template-columns",
            "grid-template-areas",
            "grid-auto-rows",
            "grid-auto-columns",
            "grid-auto-flow",
        ],
        "grid-area" => &["grid-row-start", "grid-column-start", "grid-row-end", "grid-column-end"],
        "grid-row" => &["grid-row-start", "grid-row-end"],
        "grid-column" => &["grid-column-start", "grid-column-end"],
        "background" => &[
            "background-color",
            "background-image",
            "background-position",
            "background-size",
            "background-repeat",
            "background-origin",
            "background-clip",
            "background-attachment",
        ],
        "border" => &["border-width", "border-style", "border-color", "border-image"],
        "border-width" => &[
            "border-top-width",
            "border-right-width",
            "border-bottom-width",
            "border-left-width",
        ],
        "border-style" => &[
            "border-top-style",
            "border-right-style",
            "border-bottom-style",
            "border-left-style",
        ],
        "border-color" => &[
            "border-top-color",
            "border-right-color",
            "border-bottom-color",
            "border-left-color",
        ],
        "border-top" => &["border-top-width", "border-top-style", "border-top-color"],
        "border-right" => &["border-right-width", "border-right-style", "border-right-color"],
        "border-bottom" => &["border-bottom-width", "border-bottom-style", "border-bottom-color"],
        "border-left" => &["border-left-width", "border-left-style", "border-left-color"],
        "border-radius" => &[
            "border-top-left-radius",
            "border-top-right-radius",
            "border-bottom-right-radius",
            "border-bottom-left-radius",
        ],
        "corner-shape" => &SHAPED_CORNERS,
        "corner-top-shape" => &["corner-top-left-shape", "corner-top-right-shape"],
        "corner-right-shape" => &["corner-top-right-shape", "corner-bottom-right-shape"],
        "corner-bottom-shape" => &["corner-bottom-left-shape", "corner-bottom-right-shape"],
        "corner-left-shape" => &["corner-top-left-shape", "corner-bottom-left-shape"],
        "border-image" => &[
            "border-image-source",
            "border-image-slice",
            "border-image-width",
            "border-image-outset",
            "border-image-repeat",
        ],
        "outline" => &["outline-width", "outline-style", "outline-color"],
        "font" => &[
            "font-style",
            "font-weight",
            "font-size",
            "line-height",
            "font-family",
            "font-width",
            "font-optical-sizing",
            "font-variation-settings",
            "font-feature-settings",
            "font-language-override",
            "font-kerning",
            "font-variant-ligatures",
            "font-variant-caps",
            "font-variant-position",
            "font-variant-east-asian",
            "font-variant-alternates",
            "font-variant-numeric",
        ],
        "font-variant" => &[
            "font-variant-ligatures",
            "font-variant-caps",
            "font-variant-position",
            "font-variant-east-asian",
            "font-variant-alternates",
            "font-variant-numeric",
        ],
        "text-decoration" => &[
            "text-decoration-line",
            "text-decoration-style",
            "text-decoration-color",
            "text-decoration-thickness",
        ],
        "text-emphasis" => &["text-emphasis-style", "text-emphasis-color"],
        "transition" => &[
            "transition-property",
            "transition-duration",
            "transition-delay",
            "transition-timing-function",
            "transition-behavior",
        ],
        "animation" => &[
            "animation-name",
            "animation-duration",
            "animation-delay",
            "animation-timing-function",
            "animation-iteration-count",
            "animation-direction",
            "animation-fill-mode",
            "animation-play-state",
            "animation-timeline",
            "animation-range-start",
            "animation-range-end",
            "animation-trigger",
        ],
        "animation-range" => &["animation-range-start", "animation-range-end"],
        "timeline-trigger" => &[
            "timeline-trigger-name",
            "timeline-trigger-source",
            "timeline-trigger-activation-range-start",
            "timeline-trigger-activation-range-end",
            "timeline-trigger-active-range-start",
            "timeline-trigger-active-range-end",
        ],
        "timeline-trigger-range" => &[
            "timeline-trigger-activation-range-start",
            "timeline-trigger-activation-range-end",
            "timeline-trigger-active-range-start",
            "timeline-trigger-active-range-end",
        ],
        "event-trigger" => &["event-trigger-name", "event-trigger-source"],
        "timeline-trigger-activation-range" => &[
            "timeline-trigger-activation-range-start",
            "timeline-trigger-activation-range-end",
        ],
        "timeline-trigger-active-range" => &[
            "timeline-trigger-active-range-start",
            "timeline-trigger-active-range-end",
        ],
        "scroll-timeline" => &["scroll-timeline-name", "scroll-timeline-axis"],
        "view-timeline" => &["view-timeline-name", "view-timeline-axis", "view-timeline-inset"],
        _ => {
            out.push(Decl::Wide(name, keyword));
            return;
        }
    };
    for &name in names {
        expand(name, keyword, out);
    }
}

/// The longhands a property sets, itself when it is one. None for a name Ruin doesn't know.
pub(crate) fn longhands(name: &str) -> Vec<&'static str> {
    let Ok(property) = lookup(name) else {
        return Vec::new();
    };
    let mut expanded = Vec::new();
    expand(property.name, CssWide::Initial, &mut expanded);
    expanded
        .iter()
        .filter_map(|d| match d {
            Decl::Wide(name, _) => Some(identity::canonical(name)),
            _ => None,
        })
        .collect()
}

/// Whether two longhands may set the same thing: they're one, one is a part of the other
/// (`background-position-x`), or one is flow-relative, so that the element's flow says which side it's for.
pub(crate) fn may_overlap(a: &str, b: &str) -> bool {
    let part = |whole: &str, name: &str| name.strip_prefix(whole).is_some_and(|rest| rest.starts_with('-'));
    a == b || part(a, b) || part(b, a) || [a, b].iter().any(|n| logical::physical(n, None).is_some())
}

pub(crate) fn inherits(name: &str, keyword: CssWide) -> bool {
    keyword == CssWide::Inherit
        || matches!(
            keyword,
            CssWide::Unset | CssWide::Revert | CssWide::RevertLayer | CssWide::RevertRule
        ) && (name.starts_with("--") || spec(name).is_some_and(|p| p.inherited))
}

#[cfg(feature = "inspect")]
pub(crate) fn inspect_longhand(name: &str) -> Option<&'static str> {
    let property = lookup(name).ok()?;
    let mut expanded = Vec::new();
    expand(property.name, CssWide::Initial, &mut expanded);
    match expanded.as_slice() {
        [Decl::Wide(n, _)] => Some(identity::canonical(n)),
        _ => None,
    }
}

pub(super) fn apply(
    s: &mut ComputedStyle,
    name: &str,
    keyword: CssWide,
    parent: &ComputedStyle,
    root: Root,
    viewport: (f32, f32),
) {
    if let Some(physical) = logical::physical(name, Some(s)) {
        return apply(s, physical, keyword, parent, root, viewport);
    }
    static INITIAL: LazyLock<ComputedStyle> = LazyLock::new(ComputedStyle::initial);
    let inherit = inherits(name, keyword);
    let p = if inherit { parent } else { &INITIAL };
    let ctx = p.length_ctx(root, viewport);
    macro_rules! copy {
        ($field:ident) => {
            s.$field.clone_from(&p.$field)
        };
    }
    macro_rules! value {
        ($v:expr) => {
            super::wide_values::get(&$v, &ctx, inherit)
        };
    }
    macro_rules! resolved {
        ($field:ident) => {
            s.$field = value!(p.$field)
        };
    }
    // The inherited decoration group's properties: currentColor stays a keyword, resolved where it's used.
    macro_rules! decor {
        ($field:ident) => {{
            let v = p.decor().$field.clone();
            s.set_decor(|d| d.$field = v);
        }};
    }
    macro_rules! motion {
        ($helper:ident, $field:ident, $ty:ident) => {{
            let initial = $ty::initial();
            let from = p.$helper.as_deref().unwrap_or(&initial);
            super::apply::$helper(s).$field.clone_from(&from.$field);
            if s.$helper.as_deref() == Some(&initial) {
                s.$helper = None;
            }
        }};
    }
    if multicol::copy(s, name, p, |l| value!(l)) {
        return;
    }
    match name {
        "display" => {
            copy!(display);
            s.line_clamp.set_boxed(p.line_clamp.boxed());
            if s.layout_name() != p.layout_name() {
                s.set_layout_name(p.layout_name().cloned());
            }
        }
        "position" => copy!(position),
        "z-index" => copy!(z_index),
        "top" | "right" | "bottom" | "left" => {
            let i = side(name);
            s.inset[i] = value!(p.inset[i]);
        }
        "width" => resolved!(width),
        "height" => resolved!(height),
        "min-width" => resolved!(min_width),
        "min-height" => resolved!(min_height),
        "max-width" => resolved!(max_width),
        "max-height" => resolved!(max_height),
        "aspect-ratio" => {
            copy!(aspect_ratio);
            copy!(aspect_ratio_auto);
        }
        "box-sizing" => copy!(box_sizing),
        "float" => copy!(float),
        "clear" => copy!(clear),
        "contain" => copy!(contain),
        "container-type" => (s.container.kind, s.container.scroll) = (p.container.kind, p.container.scroll),
        "container-name" => s.container.names.clone_from(&p.container.names),
        "overflow-x" => copy!(overflow_x),
        "overflow-y" => copy!(overflow_y),
        "margin-top" | "margin-right" | "margin-bottom" | "margin-left" => {
            let i = side(name);
            s.margin[i] = value!(p.margin[i]);
        }
        "padding-top" | "padding-right" | "padding-bottom" | "padding-left" => {
            let i = side(name);
            s.padding[i] = value!(p.padding[i]);
        }
        "row-gap" => resolved!(row_gap),
        "column-gap" => resolved!(column_gap),
        "flex-direction" => copy!(flex_direction),
        "flex-wrap" => copy!(flex_wrap),
        "flex-line-count" => copy!(flex_line_count),
        "flex-grow" => copy!(flex_grow),
        "flex-shrink" => copy!(flex_shrink),
        "flex-basis" => resolved!(flex_basis),
        "order" => copy!(order),
        "justify-content" => copy!(justify_content),
        "align-content" => copy!(align_content),
        "align-items" => copy!(align_items),
        "align-self" => copy!(align_self),
        "justify-items" => copy!(justify_items),
        "justify-self" => copy!(justify_self),
        "grid-template-columns" => resolved!(grid_template_columns),
        "grid-template-rows" => resolved!(grid_template_rows),
        "grid-template-areas" => copy!(grid_template_areas),
        "grid-auto-columns" => resolved!(grid_auto_columns),
        "grid-auto-rows" => resolved!(grid_auto_rows),
        "grid-auto-flow" => copy!(grid_auto_flow),
        "grid-column-start" => s.grid_column.0.clone_from(&p.grid_column.0),
        "grid-column-end" => s.grid_column.1.clone_from(&p.grid_column.1),
        "grid-row-start" => s.grid_row.0.clone_from(&p.grid_row.0),
        "grid-row-end" => s.grid_row.1.clone_from(&p.grid_row.1),
        "background-color" => resolved!(background_color),
        "background-image" => resolved!(background_image),
        "background-position" => resolved!(background_position),
        "background-size" => resolved!(background_size),
        "background-repeat" => copy!(background_repeat),
        "background-position-x" | "background-position-y" => {
            let axis = usize::from(name.ends_with('y'));
            let from: Option<Arc<[Length]>> =
                value!(p.background_position).map(|l| l.iter().map(|&(x, y)| if axis == 0 { x } else { y }).collect());
            s.background_position = backgrounds::with_axis(&s.background_position, axis, &from);
        }
        "background-clip" | "background-origin" | "background-attachment" | "background-blend-mode" => {
            let from = p.background_layers.as_deref();
            s.background_layers = BackgroundLayers::edited(&s.background_layers, |l| match name {
                "background-clip" => l.clip = from.and_then(|f| f.clip.clone()),
                "background-origin" => l.origin = from.and_then(|f| f.origin.clone()),
                "background-attachment" => l.attachment = from.and_then(|f| f.attachment.clone()),
                _ => l.blend = from.and_then(|f| f.blend.clone()),
            });
        }
        "border-top-width" | "border-right-width" | "border-bottom-width" | "border-left-width" => {
            let i = side(name);
            s.border_width[i] = value!(p.border_width[i]);
        }
        "border-top-style" | "border-right-style" | "border-bottom-style" | "border-left-style" => {
            let i = side(name);
            s.border_style[i] = p.border_style[i];
            s.set_border_hidden(i, p.table().hidden_borders & (1 << i) != 0);
        }
        "border-top-color" | "border-right-color" | "border-bottom-color" | "border-left-color" => {
            let i = side(name);
            s.border_color[i] = value!(p.border_color[i]);
        }
        "border-top-left-radius" => s.set_corner(0, value!(p.corner(0))),
        "border-top-right-radius" => s.set_corner(1, value!(p.corner(1))),
        "border-bottom-right-radius" => s.set_corner(2, value!(p.corner(2))),
        "border-bottom-left-radius" => s.set_corner(3, value!(p.corner(3))),
        "corner-top-left-shape"
        | "corner-top-right-shape"
        | "corner-bottom-right-shape"
        | "corner-bottom-left-shape" => {
            let k = SHAPED_CORNERS.iter().position(|n| *n == name).unwrap_or(0);
            s.set_corner_shape(k, p.corner_shapes()[k]);
        }
        "outline-width" => resolved!(outline_width),
        "outline-style" => copy!(outline_style),
        "outline-color" => resolved!(outline_color),
        "outline-offset" => resolved!(outline_offset),
        "box-shadow" => resolved!(box_shadow),
        "text-shadow" => {
            resolved!(text_shadow);
            s.text_shadow_set = !inherit;
        }
        "opacity" => copy!(opacity),
        "isolation" => copy!(isolation),
        "anchor-name" => s.set_anchoring(|a| a.names = p.anchor_names().into()),
        "position-anchor" => s.set_anchoring(|a| a.default = p.position_anchor()),
        "anchor-scope" => s.set_anchoring(|a| a.scope = p.anchor_scope().clone()),
        "position-area" => s.set_anchoring(|a| a.area = p.position_area()),
        "position-try-fallbacks" => s.set_anchoring(|a| a.fallbacks = p.position_try_fallbacks().into()),
        "position-try-order" => s.set_anchoring(|a| a.try_order = p.position_try_order()),
        "position-visibility" => s.set_anchoring(|a| a.visibility = p.position_visibility()),
        "view-transition-name" => s.set_view_transition(|v| v.name = p.view_transition_name().clone()),
        "view-transition-class" => s.set_view_transition(|v| v.classes = p.view_transition_class().into()),
        "mix-blend-mode" => copy!(mix_blend_mode),
        "filter" => resolved!(filter),
        "backdrop-filter" => resolved!(backdrop_filter),
        "effect" => copy!(effect),
        "appearance" => copy!(host_look),
        "-ruin-host-bend" | "-ruin-bend" => copy!(host_bend),
        "transform" => resolved!(transform),
        "translate" => s.set_individual_transform(|i| &mut i.translate, value!(individual(p, |i| &i.translate))),
        "rotate" => s.set_individual_transform(|i| &mut i.rotate, individual(p, |i| &i.rotate)),
        "scale" => s.set_individual_transform(|i| &mut i.scale, individual(p, |i| &i.scale)),
        "transform-origin" => resolved!(transform_origin),
        "perspective" => resolved!(perspective),
        "-ruin-spatial" => s.spatial.set_page(p.spatial.is_page()),
        "perspective-origin" => resolved!(perspective_origin),
        "backface-visibility" => copy!(backface_visibility),
        "transform-box" => s.set_motion(|m| m.transform_box = p.transform_box()),
        "offset-path" => {
            let (path, coord_box) = (p.motion().path.clone(), p.motion().coord_box);
            s.set_motion(|m| (m.path, m.coord_box) = (path, coord_box));
        }
        "offset-distance" => {
            let v = value!(p.motion().distance);
            s.set_motion(|m| m.distance = v);
        }
        "offset-rotate" => s.set_motion(|m| m.rotate = p.motion().rotate),
        "offset-anchor" => {
            let v = value!(p.motion().anchor);
            s.set_motion(|m| m.anchor = v);
        }
        "offset-position" => {
            let v = match p.motion().position {
                OffsetPosition::At(x, y) => OffsetPosition::At(value!(x), value!(y)),
                v => v,
            };
            s.set_motion(|m| m.position = v);
        }
        "transform-style" => copy!(transform_style),
        "-webkit-text-stroke-width" => {
            s.text_stroke_width = p.text_stroke_width;
            s.text_stroke_width_set = !inherit;
        }
        "-webkit-text-stroke-color" => {
            s.text_stroke_color = p.text_stroke_color;
            s.text_stroke_set = !inherit;
        }
        "-webkit-text-fill-color" => {
            s.text_fill_color = p.text_fill_color;
            s.text_fill_set = !inherit;
        }
        "color" => {
            s.color = p.color;
            s.color_set = !inherit;
        }
        "font-family" => copy!(font_family),
        "font-size" => {
            s.math.set_sized(false);
            copy!(font_size);
        }
        "font-weight" => copy!(font_weight),
        "font-style" => copy!(font_style),
        "line-height" => copy!(line_height),
        "text-align" => copy!(text_align),
        "direction" => copy!(direction),
        "unicode-bidi" => copy!(unicode_bidi),
        "writing-mode" => copy!(writing_mode),
        "text-orientation" => copy!(text_orientation),
        "text-combine-upright" => copy!(text_combine),
        "white-space-collapse" => s.white_space.collapse = p.white_space.collapse,
        "text-wrap-mode" => s.white_space.wrap = p.white_space.wrap,
        "overflow-wrap" | "word-wrap" => copy!(overflow_wrap),
        "word-break" => copy!(word_break),
        "text-overflow" => copy!(text_overflow),
        "text-fit" => copy!(text_fit),
        "text-transform" => copy!(text_transform),
        "font-kerning" => copy!(font_kerning),
        "font-variant-ligatures" => copy!(font_variant_ligatures),
        "font-variant-caps" => copy!(font_variant_caps),
        "font-variant-position" => copy!(font_variant_position),
        "font-variant-east-asian" => copy!(font_variant_east_asian),
        "font-variant-alternates" => {
            font_features::set_alternates(s, p.font_variant_alternates, &p.font_details().alternates);
        }
        "font-variant-numeric" => copy!(font_variant_numeric),
        "letter-spacing" => copy!(letter_spacing),
        "content" => copy!(content),
        "list-style-type" => copy!(list_style_type),
        "list-style-position" => copy!(list_style_position),
        "list-style-image" => copy!(list_style_image),
        "quotes" => copy!(quotes),
        "counter-reset" => crate::style::counters::Operations::edit(&mut s.counters, |ops| {
            ops.reset = p.counters.as_ref().map_or_else(Default::default, |o| o.reset.clone())
        }),
        "counter-increment" => crate::style::counters::Operations::edit(&mut s.counters, |ops| {
            ops.increment = p
                .counters
                .as_ref()
                .map_or_else(Default::default, |o| o.increment.clone())
        }),
        "counter-set" => crate::style::counters::Operations::edit(&mut s.counters, |ops| {
            ops.set = p.counters.as_ref().map_or_else(Default::default, |o| o.set.clone())
        }),
        "vertical-align" => {
            copy!(vertical_align);
            copy!(baseline_source);
        }
        "baseline-source" => copy!(baseline_source),
        "text-decoration-line" => copy!(text_decoration_line),
        "text-decoration-color" => resolved!(text_decoration_color),
        "text-decoration-style" => copy!(text_decoration_style),
        "text-decoration-thickness" => copy!(text_decoration_thickness),
        "text-underline-offset" => decor!(underline_offset),
        "text-underline-position" => decor!(underline_position),
        "text-decoration-skip-ink" => decor!(skip_ink),
        "text-emphasis-style" => decor!(emphasis_style),
        "text-emphasis-color" => decor!(emphasis_color),
        "text-emphasis-position" => decor!(emphasis_position),
        "caret-color" => decor!(caret_color),
        "visibility" => copy!(visibility),
        "object-fit" => copy!(object_fit),
        "object-position" => resolved!(object_position),
        "image-rendering" => copy!(image_rendering),
        "-ruin-box-rendering" => copy!(crisp_edges),
        "image-orientation" => copy!(image_orientation),
        "image-tint" => resolved!(image_tint),
        "cursor" => copy!(cursor),
        "pointer-events" => copy!(pointer_events),
        "nav-up" | "nav-right" | "nav-down" | "nav-left" => {
            let side = match name {
                "nav-up" => 0,
                "nav-right" => 1,
                "nav-down" => 2,
                _ => 3,
            };
            s.navigation_inherit = (s.navigation_inherit & !(1 << side)) | (u8::from(inherit) << side);
            let value = p.navigation.as_ref().and_then(|v| v[side].clone());
            crate::style::navigation::set(&mut s.navigation, side, value);
        }
        "user-select" => copy!(user_select),
        "window-drag" => copy!(window_drag),
        "will-change" => copy!(will_change),
        "scrollbar-gutter" => copy!(scrollbar_gutter),
        "field-sizing" => copy!(field_fits),
        "ruby-position" => s.ruby.position = p.ruby.position,
        "ruby-align" => s.ruby.align = p.ruby.align,
        "ruby-merge" => s.ruby.merge = p.ruby.merge,
        "border-collapse" => s.set_table(|t| t.collapse = p.table().collapse),
        "border-spacing" => s.set_table(|t| t.spacing = p.table().spacing),
        "caption-side" => s.set_table(|t| t.caption_side = p.table().caption_side),
        "empty-cells" => s.set_table(|t| t.hide_empty = p.table().hide_empty),
        "table-layout" => s.set_table(|t| t.fixed = p.table().fixed),
        "math-style" => s.math.set_style(p.math.style()),
        "math-shift" => s.math.set_shift(p.math.shift()),
        "math-depth" => math::set_depth(s, parent, p.math.depth().into()),
        "text-box-trim" => s.text_box.trim = p.text_box.trim,
        "text-box-edge" => s.text_box.edge = p.text_box.edge,
        "touch-action" => copy!(touch_action),
        "-ruin-spatial-navigation-contain" => s.spatial.set_contains_navigation(p.spatial.contains_navigation()),
        "scrollbar-width" => copy!(scrollbar_width),
        "overscroll-behavior-x" => s.overscroll[0] = p.overscroll[0],
        "overscroll-behavior-y" => s.overscroll[1] = p.overscroll[1],
        "scrollbar-color" => resolved!(scrollbar_color),
        "color-scheme" => s.set_color_adjust(|c| c.color_scheme = p.color_adjust().color_scheme),
        "accent-color" => s.set_color_adjust(|c| c.accent_color = p.color_adjust().accent_color),
        "print-color-adjust" => s.set_color_adjust(|c| c.print_exact = p.color_adjust().print_exact),
        "forced-color-adjust" => s.set_color_adjust(|c| c.forced_color_adjust = p.color_adjust().forced_color_adjust),
        "clip-path" => s.clip_path.set_path(value!(p.clip_path.path())),
        "clip" => s.clip_path.set_rect(value!(p.clip_path.rect().copied())),
        "shape-outside" => {
            let v = value!(p.float_shape().outside);
            s.set_float_shape(|f| f.outside = v);
        }
        "shape-margin" => {
            let v = value!(p.float_shape().margin);
            s.set_float_shape(|f| f.margin = v);
        }
        "shape-image-threshold" => s.set_float_shape(|f| f.threshold = p.float_shape().threshold),
        "mask-image" => resolved!(mask_image),
        "mask-position" | "mask-size" | "mask-repeat" | "mask-origin" | "mask-clip" | "mask-mode"
        | "mask-composite" => {
            let from = p.mask_layers.as_deref().cloned().unwrap_or_default();
            let (position, size) = (value!(from.position), value!(from.size));
            s.set_mask_layers(|m| match name {
                "mask-position" => m.position = position,
                "mask-size" => m.size = size,
                "mask-repeat" => m.repeat = from.repeat,
                "mask-origin" => m.origin = from.origin,
                "mask-clip" => m.clip = from.clip,
                "mask-mode" => m.mode = from.mode,
                _ => m.composite = from.composite,
            });
        }
        "mask-type" => copy!(mask_type),
        "fill" => Arc::make_mut(&mut s.svg).fill = value!(p.svg.fill),
        "stroke" => Arc::make_mut(&mut s.svg).stroke = value!(p.svg.stroke),
        "fill-rule" => Arc::make_mut(&mut s.svg).fill_rule = p.svg.fill_rule,
        "fill-opacity" => Arc::make_mut(&mut s.svg).fill_opacity = p.svg.fill_opacity,
        "clip-rule" => Arc::make_mut(&mut s.svg).clip_rule = p.svg.clip_rule,
        "stop-color" => Arc::make_mut(&mut s.svg).stop_color = value!(p.svg.stop_color),
        "stop-opacity" => Arc::make_mut(&mut s.svg).stop_opacity = p.svg.stop_opacity,
        "stroke-width" => Arc::make_mut(&mut s.svg).stroke_width = value!(p.svg.stroke_width),
        "stroke-linecap" => Arc::make_mut(&mut s.svg).stroke_linecap = p.svg.stroke_linecap,
        "stroke-linejoin" => Arc::make_mut(&mut s.svg).stroke_linejoin = p.svg.stroke_linejoin,
        "stroke-miterlimit" => Arc::make_mut(&mut s.svg).stroke_miterlimit = p.svg.stroke_miterlimit,
        "stroke-dasharray" => Arc::make_mut(&mut s.svg).stroke_dasharray = value!(p.svg.stroke_dasharray),
        "stroke-dashoffset" => Arc::make_mut(&mut s.svg).stroke_dashoffset = value!(p.svg.stroke_dashoffset),
        "stroke-opacity" => Arc::make_mut(&mut s.svg).stroke_opacity = p.svg.stroke_opacity,
        "paint-order" => Arc::make_mut(&mut s.svg).paint_order = p.svg.paint_order,
        "marker-start" | "marker-mid" | "marker-end" => {
            let k = MARKERS.iter().position(|m| *m == name).unwrap_or(0);
            Arc::make_mut(&mut s.svg).markers[k] = p.svg.markers[k].clone();
        }
        "cx" | "cy" | "r" | "rx" | "ry" | "x" | "y" => {
            let g = Geometry::from_name(name).unwrap();
            let v = p.geometry().get(g).map(|l| value!(l));
            s.set_geometry(g, v);
        }
        "content-visibility" => {
            let v = p.content_visibility();
            s.set_skipping(|k| k.content = v);
        }
        "contain-intrinsic-width" | "contain-intrinsic-height" => {
            let axis = usize::from(name == "contain-intrinsic-height");
            let mut v = p.skipping().intrinsic[axis];
            v.length = v.length.map(|l| value!(l));
            s.set_skipping(|k| k.intrinsic[axis] = v);
        }
        "overflow-anchor" => {
            let v = p.skipping().no_anchor;
            s.set_skipping(|k| k.no_anchor = v);
        }
        "scroll-snap-type" => {
            let (axis, mandatory) = (p.snap().axis, p.snap().mandatory);
            s.set_snap(|n| (n.axis, n.mandatory) = (axis, mandatory));
        }
        "scroll-snap-align" => {
            let v = p.snap().align;
            s.set_snap(|n| n.align = v);
        }
        "scroll-snap-stop" => {
            let v = p.snap().always;
            s.set_snap(|n| n.always = v);
        }
        "scroll-behavior" => {
            let v = p.snap().smooth;
            s.set_snap(|n| n.smooth = v);
        }
        "scroll-marker-group" => {
            let v = (p.snap().markers, p.snap().tabs);
            s.set_snap(|n| (n.markers, n.tabs) = v);
        }
        "scroll-target-group" => {
            let v = p.snap().target_group;
            s.set_snap(|n| n.target_group = v);
        }
        "scroll-initial-target" => {
            let v = p.snap().initial_target;
            s.set_snap(|n| n.initial_target = v);
        }
        "scroll-padding-top" | "scroll-padding-right" | "scroll-padding-bottom" | "scroll-padding-left" => {
            let i = side(&name[15..]);
            let v = p.snap().padding[i].map(|l| value!(l));
            s.set_snap(|n| n.padding[i] = v);
        }
        "scroll-margin-top" | "scroll-margin-right" | "scroll-margin-bottom" | "scroll-margin-left" => {
            let i = side(&name[14..]);
            let v = value!(p.snap().margin[i]);
            s.set_snap(|n| n.margin[i] = v);
        }
        "vector-effect" => s.set_non_scaling_stroke(p.geometry().non_scaling_stroke),
        "text-anchor" => Arc::make_mut(&mut s.svg).text_anchor = p.svg.text_anchor,
        "dominant-baseline" => Arc::make_mut(&mut s.svg).dominant_baseline = p.svg.dominant_baseline,
        "transition-property" => motion!(transitions, property, Transitions),
        "transition-duration" => motion!(transitions, duration, Transitions),
        "transition-delay" => motion!(transitions, delay, Transitions),
        "transition-timing-function" => motion!(transitions, easing, Transitions),
        "transition-behavior" => motion!(transitions, behavior, Transitions),
        "animation-name" => motion!(animations, name, Animations),
        "animation-duration" => motion!(animations, duration, Animations),
        "animation-delay" => motion!(animations, delay, Animations),
        "animation-timing-function" => motion!(animations, easing, Animations),
        "animation-iteration-count" => motion!(animations, iterations, Animations),
        "animation-direction" => motion!(animations, direction, Animations),
        "animation-fill-mode" => motion!(animations, fill, Animations),
        "animation-play-state" => motion!(animations, paused, Animations),
        "animation-timeline" => motion!(animations, timeline, Animations),
        "animation-range-start" => motion!(animations, range_start, Animations),
        "animation-range-end" => motion!(animations, range_end, Animations),
        "animation-composition" => motion!(animations, composition, Animations),
        "scroll-timeline-name" => s.set_timelines(|t| t.scroll_name.clone_from(&p.timelines().scroll_name)),
        "scroll-timeline-axis" => s.set_timelines(|t| t.scroll_axis.clone_from(&p.timelines().scroll_axis)),
        "view-timeline-name" => s.set_timelines(|t| t.view_name.clone_from(&p.timelines().view_name)),
        "view-timeline-axis" => s.set_timelines(|t| t.view_axis.clone_from(&p.timelines().view_axis)),
        "view-timeline-inset" => s.set_timelines(|t| t.view_inset.clone_from(&p.timelines().view_inset)),
        "timeline-scope" => s.set_timelines(|t| t.scope.clone_from(&p.timelines().scope)),
        "animation-trigger" => motion!(animations, trigger, Animations),
        "trigger-scope" => s.set_timelines(|t| t.trigger_scope.clone_from(&p.timelines().trigger_scope)),
        "event-trigger-name" => s.set_timelines(|t| t.events.name.clone_from(&p.timelines().events.name)),
        "event-trigger-source" => s.set_timelines(|t| t.events.source.clone_from(&p.timelines().events.source)),
        name if name.starts_with("timeline-trigger-") => {
            let from = &p.timelines().triggers;
            s.set_timelines(|t| match &name[17..] {
                "name" => t.triggers.name.clone_from(&from.name),
                "source" => t.triggers.source.clone_from(&from.source),
                "activation-range-start" => t.triggers.activation_start.clone_from(&from.activation_start),
                "activation-range-end" => t.triggers.activation_end.clone_from(&from.activation_end),
                "active-range-start" => t.triggers.active_start.clone_from(&from.active_start),
                "active-range-end" => t.triggers.active_end.clone_from(&from.active_end),
                _ => {}
            });
        }
        name if name.starts_with("border-image-") => {
            let initial = crate::style::border_image::BorderImage::initial();
            let from = p.border_image.as_deref().unwrap_or(&initial);
            let to = border_image(s);
            match name {
                "border-image-source" => to.source = value!(from.source),
                "border-image-slice" => {
                    to.slice = from.slice;
                    to.fill = from.fill;
                }
                "border-image-width" => to.width = value!(from.width),
                "border-image-outset" => to.outset = value!(from.outset),
                "border-image-repeat" => to.repeat = from.repeat,
                _ => unreachable!("supported border image longhand"),
            }
            if *to == initial {
                s.border_image = None;
            }
        }
        _ if clamp::copy(name, s, p) => {}
        _ if text_spacing::copy(name, s, p) => {}
        _ if font_details::copy(s, name, p) => {}
        _ if rules::copy(s, name, p, |l| value!(l)) => {}
        _ => unreachable!("CSS-wide keyword on an unexpanded or unsupported property: {name}"),
    }
}

/// One of `p`'s `translate`, `rotate` and `scale`.
fn individual(p: &ComputedStyle, part: fn(&IndividualTransforms) -> &Arc<[TransformFn]>) -> Arc<[TransformFn]> {
    p.individual_transforms
        .as_deref()
        .map_or_else(|| Arc::from([]), |i| part(i).clone())
}

fn side(name: &str) -> usize {
    name.split('-')
        .find_map(|part| match part {
            "top" => Some(0),
            "right" => Some(1),
            "bottom" => Some(2),
            "left" => Some(3),
            _ => None,
        })
        .expect("a side property")
}
