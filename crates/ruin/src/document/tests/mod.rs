use super::*;

/// Drawing a frame on white, as a browser shows a page: what these tests' pixels expect where nothing's drawn.
trait OnWhite {
    fn render_on_white(&mut self, frame: &Frame, scale: f32) -> Image;
}

impl OnWhite for Document {
    fn render_on_white(&mut self, frame: &Frame, scale: f32) -> Image {
        let mut image = self.render(frame, scale);
        image.over(crate::style::values::Color::WHITE);
        image
    }
}

mod anchors;
mod background_animation;
mod background_space;
mod backgrounds;
mod bars;
mod block_in_inline;
mod border_animation;
mod border_bleed;
mod border_gradient;
mod border_space;
mod box_rendering;
mod placed_images;
mod radius_longhands;

mod animation;
mod animation_breadth;
mod animation_overlap;
mod attribute_case;
mod backdrop_animation;
mod bidi;
mod carousel;
mod children_splice;
mod classes;
mod clip_boxes;
mod clip_path_animation;
mod code_made;
mod component_styles;
mod containers;
mod containment;
mod content_images;
mod control_parts;
mod cooked;
mod corner_shapes;
mod counters;
mod curve;
mod custom_elements;
mod custom_layouts;
mod data_addresses;
mod decor;
mod decor_splice;
mod decoration_thickness;
mod deferred_focus;
mod defined;
mod device_media;
mod effect_inputs;
mod element;
mod epaper;
mod escapes;
mod event_triggers;
mod everyday;
mod exit_style;
mod fallback_fonts;
mod films;
mod filter_animation;
mod filtered_nth;
mod first_letter;
mod first_line;
mod float_metrics;
mod float_shapes;
mod flow;
mod font_features;
mod font_features_rendering;
mod font_palettes;
mod font_size_animation;
mod form_states;
mod gap_rules;
mod generated;
mod geometry;
mod glide;
mod grid_lanes;
mod has;
mod hits;
mod image_files;
mod image_orientation;
mod image_rendering;
mod image_set;
mod image_sizes;
mod important;
mod imports;
mod individual_transforms;
mod inline_edges;
mod inline_opacity;
mod inline_style;
mod into_view;
mod keyframe_easing;
mod language;
mod layers;
mod layout_animation;
mod leaving;
mod line_clamp;
mod line_height;
mod lists;
mod live_cases;
mod live_lines;
mod live_sizes;
mod logical;
mod looks;
mod margins;
mod markers;
mod mask_hits;
mod mask_images;
mod mask_layers;
#[cfg(feature = "math")]
mod mathml;
#[cfg(feature = "math")]
mod mathml_layout;
mod media;
mod media_queries;
mod motion_path;
mod multicol;
mod named_counters;
mod native;
mod nav_cues;
mod navigation;
mod nesting;
mod nesting_limits;
mod overlays;
mod overscroll;
mod page_canvas;
mod page_defaults;
mod page_flow;
mod page_scroll;
mod paint_memory;
mod paint_order;
mod patching;
mod picture_sizes;
mod players;
mod positions;
mod predefined_counters;
mod preferences;
mod preformatted;
mod preserve3d;
mod quiet_frames;
mod quiet_removal;
mod quotes;
mod radio_tab;
mod radius_content;
mod random_changes;
mod ratio;
mod recolor;
mod reconcile;
mod redraw;
mod registered;
mod relative_text;
mod reloading;
mod resting_pointer;
mod restyle;
mod ruby;
mod scenes3d;
mod scoped;
mod scripts;
mod scroll_anchoring;
mod scroll_animation;
mod scroll_ends;
mod scroll_snap;
mod scroll_state;
mod scrolling;
mod selection_colors;
mod shaped_corners;
mod shared_sheets;
mod siblings;
mod skipping;
mod source_locations;
mod stacked_out_of_flow;
mod standard;
mod starting_style;
mod state_reach;
mod stylesheet_media;
mod subgrid;
mod supports;
mod svg_animation;
mod svg_hit;
mod svg_images;
mod symbols;
mod tables;
mod text_box;
mod text_decor;
mod text_fields;
mod text_fill;
mod text_fit;
mod text_order;
mod text_shadow_animation;
mod text_spacing;
mod text_stroke;
mod top_level;
mod touch_scroll;
mod trail;
mod transforms3d;
mod tree_counting;
mod triggers;
mod user_settings;
mod vast;
mod vector_effect;
mod view_transition;
mod viewport_height;
mod views3d;
mod web_fonts;
mod wide;
mod window_drag;
mod word_breaks;
mod writing_modes;

fn viewport() -> Viewport {
    Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: true,
    }
}

const LIVE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    .card { padding: 8px; background: #eee; border: 1px solid #ccc; border-radius: 4px }
    .card:hover { background: #ddf; border-color: #88f }
    .dark .title { color: white }
    .wide { width: 300px }
    .faded { opacity: 0.5 }
    .shadow { box-shadow: 0 2px 4px rgba(0,0,0,0.3) }
</style></head><body>
    <div class="card" id="a"><p class="title" id="t">Hello <b id="b">there</b></p></div>
    <div class="card" id="c"><p id="p">Second</p></div>
</body></html>"#;

/// Applies a change, updates, and checks the live frame against one built from scratch.
#[track_caller]
fn step<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> Damage {
    let before = doc.current().map(|f| f.display_list.clone());
    change(doc);
    let damage = doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    let size = doc.current().unwrap().layout.size;
    let fresh = doc.frame(viewport());
    assert_eq!(size, fresh.layout.size, "the page's size after {damage:?}");
    let fresh = fresh.display_list;
    assert_eq!(live, fresh, "after {damage:?}");
    // A splice says everything that changed: the list before, spliced, is the list now.
    if let (Damage::Splice(edit), Some(mut spliced)) = (&damage, before) {
        // And drawing only what it says is as drawing it all: tried on small pages, as it draws each three times.
        let mut kept = (size.0 * size.1 < 800.0 * 200.0).then(crate::paint::cpu::Renderer::new);
        if let Some(kept) = &mut kept {
            kept.render(&spliced, doc.engine_mut(), None);
        }
        spliced.splice_scaled(&live, edit, 1.0);
        assert_eq!(spliced, live, "after {damage:?}");
        if let Some(kept) = &mut kept {
            let image = kept.render_spliced(&live, doc.engine_mut(), edit).clone();
            let mut fresh = crate::paint::cpu::Renderer::new();
            assert!(
                image == *fresh.render(&live, doc.engine_mut(), None),
                "the picture after {damage:?}"
            );
        }
    }
    damage
}

const LAYOUT: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    .row { display: flex; gap: 6px }
    .grid { display: grid; grid-template-columns: 1fr 2fr; gap: 4px }
    .big { font-size: 22px }
    .pad { padding: 12px }
    .gone { display: none }
    .flex { display: flex }
    .pre { white-space: pre }
    .center { text-align: center }
    .bold { font-weight: 700 }
    .tall { line-height: 30px }
    .right { justify-content: flex-end; width: 200px }
    .top { align-items: flex-start; height: 40px }
    .spread { justify-content: space-between }
    .col { flex-direction: column }
</style></head><body>
    <p id="p">A paragraph long enough to wrap onto more than one line, with <span id="s">inline</span> text.</p>
    <div class="row" id="row"><span id="r1">one</span><span id="r2">two</span><div id="r3">three</div></div>
    <div class="grid" id="grid"><div id="g1">cell</div><div id="g2">another cell</div> <div id="g3">third</div></div>
    <div id="d"> </div>
    <button id="btn">Save</button>
</body></html>"#;

mod discrete;
mod display_contents;
mod early;
mod frame_history;
mod z_order;
