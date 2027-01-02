//! The scenes in Ruin, the way a host runs them: change the document, update, upload what changed. The
//! host's submission, which it makes every frame to draw anyway, is left out of the time.

use std::cell::RefCell;
use std::rc::Rc;

use ruin::{Damage, Document, NodeId, Viewport};
use ruin_wgpu::{Renderer, wgpu};

// The scenes a release can't run leave some of these unused.
#[allow(unused_imports)]
use crate::app_sheet::{app_css, panel_html};
#[allow(unused_imports)]
use crate::scenes::{
    BUTTONS_HEIGHT, DASHBOARD_HEIGHT, EFFECT_CARDS, EFFECT_COLUMNS, EFFECTS_HEIGHT, FEED_ROWS, LIST_HEIGHT, LONG_ROWS,
    NARROW, NUMBERS_HEIGHT, SPINNER_JSON, SPINNERS_HEIGHT, Scene, WIDTH, buttons_html, dashboard_html, document_html,
    effects_html, inline_dashboard_html, live_number, long_list_html, numbers_html, row_label_into, rows_html,
    scroll_offset, spinner_time, spinners_html, value_into,
};
#[allow(unused_imports)]
use crate::scenes::{PANEL, PANELS, TABLE_HEIGHT, grid_html, table_html};
#[cfg(ruin_stress_page)]
use crate::scenes::{STRESS_HTML, STRESS_PANE};
use crate::{Frames, Stats, compat, measure_with, stages};

pub(crate) struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Made for each scene and let go of after, so what a scene holds includes it, as the other libraries'
    /// contexts are made in each.
    renderer: Option<Renderer>,
    /// The frame's command encoder, which the uploads are recorded into.
    encoder: Rc<RefCell<Option<wgpu::CommandEncoder>>>,
}

impl Gpu {
    fn renderer(&self) -> Renderer {
        let mut renderer = Renderer::new(&self.device, wgpu::TextureFormat::Rgba8Unorm);
        // Cleared first, as the other libraries' frames are.
        compat::gpu_backdrop(&mut renderer);
        renderer
    }
}

pub struct Ruin {
    gpu: Option<Gpu>,
}

pub(crate) fn viewport(width: f32, height: f32) -> Viewport {
    Viewport {
        width,
        height,
        auto_height: true,
    }
}

/// Uploads what an update changed, if there's a GPU, and returns the bytes written. A frame that changed nothing
/// still moves the renderer's clock, as a host's does: transitions and effects draw from it.
pub(crate) fn upload(gpu: &mut Option<Gpu>, doc: &mut Document, damage: Damage) -> u64 {
    if crate::video::recording() {
        crate::video::ruin(doc);
    }
    if stages::on() {
        update_stages(doc, &damage);
    }
    let Some(g) = gpu else { return 0 };
    let Some(renderer) = g.renderer.as_mut() else { return 0 };
    let Some((frame, engine)) = doc.current_with_engine() else {
        return 0;
    };
    match damage {
        Damage::None => compat::gpu_time(renderer, &frame.display_list),
        Damage::Paint(ranges) => {
            renderer.patch(&g.device, &g.queue, &frame.display_list, &ranges, engine);
            compat::give_back(doc, ranges);
        }
        #[cfg(ruin_splice)]
        Damage::Splice(edit) => {
            renderer.splice(&g.device, &g.queue, &frame.display_list, &edit, engine);
            doc.give_back_splice(edit);
        }
        Damage::Full => renderer.prepare(&g.device, &g.queue, &frame.display_list, engine),
    }
    let mut encoder = g.encoder.borrow_mut();
    let encoder = encoder.get_or_insert_with(|| g.device.create_command_encoder(&Default::default()));
    renderer.record_uploads(encoder);
    renderer.uploaded()
}

/// With `--stages`, charges the frame so far (see [`stages::document`]); then records the update's delta and
/// applies it to a mirror, as Ruin's window's page thread hands a frame to its render thread (where this Ruin can).
fn update_stages(doc: &mut Document, damage: &Damage) {
    stages::document(doc);
    #[cfg(ruin_delta)]
    MIRROR.with_borrow_mut(|(of, delta, mirror)| {
        // A document the mirror hasn't followed from its first update starts it with a whole list.
        let this = std::ptr::from_ref(doc) as usize;
        let whole = *of != this || matches!(damage, Damage::Full);
        *of = this;
        doc.record_delta(if whole { &Damage::Full } else { damage }, 1.0, delta);
        stages::lap("delta");
        mirror.apply(delta);
        stages::lap("apply");
    });
    #[cfg(not(ruin_delta))]
    let _ = damage;
}

#[cfg(ruin_delta)]
thread_local! {
    /// The document the mirror follows (by address), the delta recorded and the render thread's copy.
    static MIRROR: RefCell<(usize, ruin::FrameDelta, ruin::Mirror)> = RefCell::default();
}

/// The elements of a document whose selector starts with `tag`.
pub(crate) fn elements(doc: &Document, tag: &str) -> Vec<NodeId> {
    doc.tree()
        .descendants(doc.tree().root())
        .filter(|&n| doc.tree().element(n).is_some() && doc.selector(n).split(['.', '#']).next() == Some(tag))
        .collect()
}

/// The middle of each button of the hover scenes' page, which the pointer goes to in turn.
fn button_centers(doc: &Document) -> Vec<(f32, f32)> {
    let frame = doc.current().expect("a frame");
    elements(doc, "button")
        .into_iter()
        .filter_map(|n| frame.layout.box_of(n))
        .map(|b| (b.rect.x + b.rect.w / 2.0, b.rect.y + b.rect.h / 2.0))
        .collect()
}

/// Scene `scene`'s page, set up as the scene sets it up before its first update, and the viewport it's laid out
/// in; or why this version can't make it.
fn open(scene: Scene) -> Result<(Document, Viewport), String> {
    let doc = |name: &str, html: &str| Document::from_html(name, html);
    Ok(match scene {
        Scene::Startup | Scene::Idle | Scene::Restyle | Scene::Resize | Scene::HoverPage => (
            doc("dashboard.html", &dashboard_html()),
            viewport(WIDTH, DASHBOARD_HEIGHT),
        ),
        Scene::InlineStartup => (
            doc("dashboard.html", &inline_dashboard_html()),
            viewport(WIDTH, DASHBOARD_HEIGHT),
        ),
        Scene::Hover | Scene::HoverRecorded => (doc("buttons.html", &buttons_html()), viewport(WIDTH, BUTTONS_HEIGHT)),
        Scene::LiveNumbers => (doc("numbers.html", &numbers_html()), viewport(WIDTH, NUMBERS_HEIGHT)),
        Scene::TableStart | Scene::TableCell => (doc("table.html", &table_html()), viewport(WIDTH, TABLE_HEIGHT)),
        Scene::GridStart | Scene::GridCell => (doc("grid.html", &grid_html()), viewport(WIDTH, TABLE_HEIGHT)),
        Scene::Spinners => {
            let mut d = doc("spinners.html", &spinners_html());
            compat::set_animation(&mut d, "spinner.json", SPINNER_JSON)?;
            (d, viewport(WIDTH, SPINNERS_HEIGHT))
        }
        #[cfg(all(ruin_stress_page, any(ruin_events, ruin_drain_events)))]
        Scene::Stress => {
            let mut d = doc("stress.html", STRESS_HTML);
            // The playground logs animation events, and names each event's element.
            d.set_event_log(true);
            (d, viewport(STRESS_PANE.0, STRESS_PANE.1))
        }
        // The sheet alone is checked as a panel reads it: every diagnostic but the ones it has on purpose.
        #[cfg(ruin_load_links_with)]
        Scene::ParseSheet | Scene::ParseFrame | Scene::ParseMany => (
            compat::open_linked("panel.html", &panel_html(0), &app_css()),
            viewport(PANEL.0, PANEL.1),
        ),
        #[cfg(ruin_effects)]
        Scene::Effects => {
            let mut d = doc("effects.html", &effects_html());
            d.register_effect("lightning", ruin::fx::lightning::Lightning::default());
            (d, viewport(WIDTH, EFFECTS_HEIGHT))
        }
        #[cfg(ruin_hud)]
        Scene::Hud => {
            let mut d = Document::new();
            drop(crate::hud::mount(&mut d));
            (d, hud_viewport())
        }
        #[cfg(ruin_gizmos)]
        Scene::Gizmos => (
            doc("gizmos.html", crate::gizmos::HTML),
            viewport(WIDTH, crate::gizmos::HEIGHT),
        ),
        #[cfg(ruin_layers)]
        Scene::Layers => (
            doc("layers.html", &crate::scenes::layers_html()),
            viewport(WIDTH, crate::layers::HEIGHT),
        ),
        Scene::Scrolling => (doc("rows.html", &rows_html()), viewport(WIDTH, LIST_HEIGHT)),
        Scene::Document { skips } | Scene::OpenDocument { skips } => (
            doc("document.html", &document_html(skips)),
            viewport(WIDTH, LIST_HEIGHT),
        ),
        Scene::LongList => (doc("long-list.html", &long_list_html()), viewport(WIDTH, LIST_HEIGHT)),
        #[cfg(ruin_list_edits)]
        Scene::Feed => (doc("feed.html", &long_list_html()), viewport(WIDTH, LIST_HEIGHT)),
        #[cfg(all(ruin_insert_clone, not(ruin_list_edits)))]
        Scene::Feed => (
            doc("feed.html", &crate::scenes::feed_html()),
            viewport(WIDTH, LIST_HEIGHT),
        ),
        #[allow(unreachable_patterns)]
        _ => {
            return Err(compat::missing(scene, crate::scenes::Library::Ruin)
                .unwrap_or("not in this version")
                .into());
        }
    })
}

/// Why Ruin can't run `scene` in this version, if it can't: an API it lacks, or a page it doesn't read whole.
/// Made and updated once, outside any timing and memory count.
pub fn unavailable(scene: Scene) -> Option<String> {
    if let Some(why) = compat::missing(scene, crate::scenes::Library::Ruin) {
        return Some(why.into());
    }
    let (mut doc, at) = match open(scene) {
        Ok(page) => page,
        Err(why) => return Some(why),
    };
    doc.update(at);
    compat::problems(&doc)
}

/// [`open`], for a scene that [`unavailable`] passed.
fn opened(scene: Scene) -> (Document, Viewport) {
    open(scene).expect("the scene is available")
}

impl Ruin {
    pub fn new(gpu: Option<(wgpu::Device, wgpu::Queue)>) -> Ruin {
        Ruin {
            gpu: gpu.map(|(device, queue)| Gpu {
                device,
                queue,
                renderer: None,
                encoder: Rc::default(),
            }),
        }
    }

    pub fn run(&mut self, scene: Scene, frames: Frames) -> Stats {
        self.hosted(|gpu, submit| scene_in(gpu, submit, scene, frames))
    }

    /// Runs `scene` with a renderer of its own, and the host's submission to call after each frame.
    pub(crate) fn hosted(&mut self, scene: impl FnOnce(&mut Option<Gpu>, &mut dyn FnMut()) -> Stats) -> Stats {
        // A scene's document may be where the last one's was: the mirror starts again.
        #[cfg(ruin_delta)]
        MIRROR.with_borrow_mut(|(of, ..)| *of = 0);
        if let Some(g) = &mut self.gpu {
            g.renderer = Some(g.renderer());
            crate::renderer_made();
        }
        // The host submits the frame and starts the next.
        let host = self
            .gpu
            .as_ref()
            .map(|g| (g.device.clone(), g.queue.clone(), g.encoder.clone()));
        let mut submit = || {
            if let Some((device, queue, encoder)) = &host {
                let mut encoder = encoder.borrow_mut();
                if let Some(e) = encoder.take() {
                    queue.submit([e.finish()]);
                }
                *encoder = Some(device.create_command_encoder(&Default::default()));
            }
        };
        let stats = scene(&mut self.gpu, &mut submit);
        if let Some(g) = &mut self.gpu {
            g.renderer = None;
        }
        stats
    }
}

/// Starts from nothing to a first frame, with `start` making the document and changing it as it likes, then
/// updates and uploads it. A new renderer for every start, so glyphs are rasterized again, made beforehand and let
/// go of afterward: compiling shaders and destroying pipelines are the GPU backend's cost, which the other
/// libraries' numbers don't include either.
pub(crate) fn startup(
    gpu: &mut Option<Gpu>,
    submit: &mut dyn FnMut(),
    frames: Frames,
    mut start: impl FnMut() -> Document,
) -> Stats {
    let mut fresh: Vec<Renderer> = gpu
        .as_ref()
        .map(|g| (0..frames.warmup + frames.timed).map(|_| g.renderer()).collect())
        .unwrap_or_default();
    let mut used = Vec::with_capacity(fresh.len());
    let stats = measure_with(
        frames,
        |_| {
            let mut doc = start();
            stages::time_updates(&mut doc);
            let damage = doc.update(viewport(WIDTH, DASHBOARD_HEIGHT));
            if let (Some(g), Some(r)) = (gpu.as_mut(), fresh.pop()) {
                used.push(g.renderer.replace(r));
            }
            upload(gpu, &mut doc, damage)
        },
        submit,
    );
    drop(used);
    stats
}

/// [`Scene::HoverRecorded`]: the hover scene's frames, each recorded.
#[cfg(ruin_recorder)]
fn hover_recorded(gpu: &mut Option<Gpu>, submit: &mut dyn FnMut(), frames: Frames) -> Stats {
    use ruin::render::{FrameCosts, FrameRecorder};
    // The elements the inspector keeps of each frame.
    const ELEMENTS: usize = 40;
    #[cfg(ruin_cost_source)]
    const DRAWN: ruin::render::CostSource = ruin::render::CostSource::Renderer;
    #[cfg(not(ruin_cost_source))]
    const DRAWN: bool = true;
    let (mut doc, at) = opened(Scene::HoverRecorded);
    doc.update(at);
    let centers = button_centers(&doc);
    let mut hover = compat::Hover::new();
    let mut change = |doc: &mut Document, i: usize| {
        let (x, y) = centers[i % centers.len()];
        let target = doc.hit_test(x, y);
        hover.set(doc, target);
        doc.update(at)
    };
    // Full before the first frame that counts, so each lets go of the oldest too. These frames, which aren't
    // uploaded, all have the first's costs: the page draws the same commands whichever button is hovered.
    let (frame, engine) = doc.current_with_engine().expect("a frame");
    let first = FrameCosts::of_list(&frame.display_list, engine);
    let mut recorder = FrameRecorder::default();
    recorder.start();
    for i in 0..recorder.capacity() {
        change(&mut doc, i);
        assert!(recorder.record(&doc, &first, DRAWN, ELEMENTS), "a frame to record");
    }
    upload(gpu, &mut doc, Damage::Full);
    submit();
    measure_with(
        frames,
        |i| {
            let damage = change(&mut doc, i);
            let uploaded = upload(gpu, &mut doc, damage);
            stages::lap("upload");
            // What the renderer has is counted, as the inspector counts it; nothing is, with no GPU.
            let renderer = gpu.as_ref().and_then(|g| g.renderer.as_ref());
            let frame = doc.current().expect("a frame");
            let costs = renderer.map(|r| r.core().costs(&frame.display_list));
            stages::lap("costs");
            recorder.record(&doc, costs.as_ref().unwrap_or(&first), DRAWN, ELEMENTS);
            stages::lap("record");
            uploaded
        },
        submit,
    )
}

fn scene_in(gpu: &mut Option<Gpu>, mut submit: &mut dyn FnMut(), scene: Scene, frames: Frames) -> Stats {
    match scene {
        Scene::Startup => {
            let html = dashboard_html();
            startup(gpu, submit, frames, || Document::from_html("dashboard.html", &html))
        }
        Scene::InlineStartup => {
            let html = inline_dashboard_html();
            startup(gpu, submit, frames, || Document::from_html("dashboard.html", &html))
        }
        Scene::TableStart | Scene::GridStart => {
            let html = if scene == Scene::TableStart {
                table_html()
            } else {
                grid_html()
            };
            startup(gpu, submit, frames, || Document::from_html("cells.html", &html))
        }
        Scene::TableCell | Scene::GridCell => {
            let (mut doc, at) = opened(scene);
            let damage = doc.update(at);
            upload(gpu, &mut doc, damage);
            let texts: Vec<NodeId> = elements(&doc, if scene == Scene::TableCell { "td" } else { "span" })
                .into_iter()
                .filter_map(|n| doc.tree().children(n).next())
                .collect();
            let mut buf = String::new();
            measure_with(
                frames,
                |i| {
                    // A cell in another row and column each frame.
                    let k = (i * 97) % texts.len();
                    live_number(k, i + 1, &mut buf);
                    doc.set_text(texts[k], &buf);
                    let damage = doc.update(at);
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        Scene::OpenDocument { skips } => {
            let html = document_html(skips);
            startup(gpu, submit, frames, || Document::from_html("document.html", &html))
        }
        #[cfg(all(ruin_parse_sheet, ruin_load_links_with))]
        Scene::ParseSheet => {
            // Each parse is kept until after its frame, so letting go of it isn't timed.
            let css = app_css();
            let kept = RefCell::new(Vec::new());
            measure_with(
                frames,
                |_| {
                    kept.borrow_mut().push(compat::parse_sheet(&css));
                    0
                },
                || {
                    kept.borrow_mut().clear();
                    submit();
                },
            )
        }
        #[cfg(ruin_load_links_with)]
        Scene::ParseFrame => {
            let (css, html) = (app_css(), panel_html(0));
            startup(gpu, submit, frames, || compat::open_linked("panel.html", &html, &css))
        }
        #[cfg(ruin_load_links_with)]
        Scene::ParseMany => {
            // The panels are kept until after the frame, as an app keeps them open.
            let css = app_css();
            let pages: Vec<String> = (0..PANELS).map(panel_html).collect();
            let kept = RefCell::new(Vec::with_capacity(PANELS));
            measure_with(
                frames,
                |_| {
                    let mut kept = kept.borrow_mut();
                    for (k, html) in pages.iter().enumerate() {
                        let mut doc = compat::open_linked(&format!("panel-{k}.html"), html, &css);
                        doc.update(viewport(PANEL.0, PANEL.1));
                        kept.push(doc);
                    }
                    0
                },
                || {
                    kept.borrow_mut().clear();
                    submit();
                },
            )
        }
        Scene::Idle => {
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, DASHBOARD_HEIGHT));
            upload(gpu, &mut doc, damage);
            measure_with(
                frames,
                |_| {
                    let damage = doc.update(viewport(WIDTH, DASHBOARD_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        Scene::Hover => {
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, BUTTONS_HEIGHT));
            upload(gpu, &mut doc, damage);
            let centers = button_centers(&doc);
            let mut hover = compat::Hover::new();
            measure_with(
                frames,
                |i| {
                    let (x, y) = centers[i % centers.len()];
                    let target = doc.hit_test(x, y);
                    hover.set(&mut doc, target);
                    let damage = doc.update(viewport(WIDTH, BUTTONS_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        Scene::HoverPage => {
            let (mut doc, at) = opened(scene);
            let damage = doc.update(at);
            upload(gpu, &mut doc, damage);
            let centers = button_centers(&doc);
            let mut hover = compat::Hover::new();
            measure_with(
                frames,
                |i| {
                    let (x, y) = centers[i % centers.len()];
                    let target = doc.hit_test(x, y).filter(|_| i % 2 == 0);
                    hover.set(&mut doc, target);
                    let damage = doc.update(at);
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(ruin_recorder)]
        Scene::HoverRecorded => hover_recorded(gpu, submit, frames),
        Scene::LiveNumbers => {
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, NUMBERS_HEIGHT));
            upload(gpu, &mut doc, damage);
            let texts: Vec<NodeId> = elements(&doc, "span")
                .into_iter()
                .filter_map(|n| doc.tree().children(n).next())
                .collect();
            let mut buf = String::new();
            measure_with(
                frames,
                |i| {
                    for (k, &t) in texts.iter().enumerate() {
                        live_number(k, i + 1, &mut buf);
                        doc.set_text(t, &buf);
                    }
                    let damage = doc.update(viewport(WIDTH, NUMBERS_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        Scene::Restyle => {
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, DASHBOARD_HEIGHT));
            upload(gpu, &mut doc, damage);
            let html = elements(&doc, "html")[0];
            measure_with(
                frames,
                |i| {
                    doc.set_class(html, "dark", i % 2 == 0);
                    let damage = doc.update(viewport(WIDTH, DASHBOARD_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        Scene::Spinners => {
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, SPINNERS_HEIGHT));
            upload(gpu, &mut doc, damage);
            measure_with(
                frames,
                |i| {
                    doc.set_time(spinner_time(i));
                    let damage = doc.update(viewport(WIDTH, SPINNERS_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(all(ruin_stress_page, any(ruin_events, ruin_drain_events)))]
        Scene::Stress => {
            let (mut doc, _) = opened(scene);
            let (width, height) = STRESS_PANE;
            let damage = doc.update(viewport(width, height));
            upload(gpu, &mut doc, damage);
            let mut events = Vec::new();
            measure_with(
                frames,
                |i| {
                    doc.set_time(spinner_time(i));
                    let damage = doc.update(viewport(width, height));
                    compat::read_animation_events(&mut doc, &mut events);
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(ruin_effects)]
        Scene::Effects => {
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, EFFECTS_HEIGHT));
            upload(gpu, &mut doc, damage);
            let cards = elements(&doc, "div")[1..].to_vec();
            measure_with(
                frames,
                |i| {
                    doc.set_time(spinner_time(i));
                    if i % 30 == 0 {
                        // A row warms up, and the one before it cools down.
                        let rows = EFFECT_CARDS / EFFECT_COLUMNS;
                        let (row, last) = ((i / 30) % rows, (i / 30 + rows - 1) % rows);
                        for k in 0..EFFECT_COLUMNS {
                            doc.set_class(cards[last * EFFECT_COLUMNS + k], "hot", false);
                            doc.set_class(cards[row * EFFECT_COLUMNS + k], "hot", true);
                        }
                    }
                    let damage = doc.update(viewport(WIDTH, EFFECTS_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(ruin_scroll)]
        Scene::Scrolling | Scene::Document { .. } => {
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, LIST_HEIGHT));
            upload(gpu, &mut doc, damage);
            let list = elements(&doc, "div")[0];
            measure_with(
                frames,
                |i| {
                    doc.scroll_to(list, (0.0, scroll_offset(i)));
                    let damage = doc.update(viewport(WIDTH, LIST_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(all(ruin_scroll, ruin_virtual_list))]
        Scene::LongList => {
            let (mut doc, _) = opened(scene);
            doc.update(viewport(WIDTH, LIST_HEIGHT));
            let scroller = elements(&doc, "div")[0];
            let mut list = ruin::VirtualList::new(&mut doc, scroller, LONG_ROWS).expect("the list has a template");
            let mut text = String::new();
            let mut bind = move |doc: &mut Document, row: &ruin::Row, k: usize| bind_row(doc, row, k, &mut text);
            list.sync(&mut doc, &mut bind);
            let damage = doc.update(viewport(WIDTH, LIST_HEIGHT));
            upload(gpu, &mut doc, damage);
            measure_with(
                frames,
                |i| {
                    doc.scroll_to(scroller, (0.0, scroll_offset(i)));
                    list.sync(&mut doc, &mut bind);
                    let damage = doc.update(viewport(WIDTH, LIST_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(ruin_list_edits)]
        Scene::Feed => {
            // Rows for the items in view, as the other libraries' clippers draw: item `r` is row number
            // `newest - r`, and a new item at the top moves the rows down and binds one.
            let (mut doc, _) = opened(scene);
            doc.update(viewport(WIDTH, LIST_HEIGHT));
            let scroller = elements(&doc, "div")[0];
            let mut list = ruin::VirtualList::new(&mut doc, scroller, FEED_ROWS).expect("the feed has a template");
            let mut text = String::new();
            let newest = FEED_ROWS - 1;
            list.sync(&mut doc, |doc, row, r| bind_row(doc, row, newest - r, &mut text));
            let damage = doc.update(viewport(WIDTH, LIST_HEIGHT));
            upload(gpu, &mut doc, damage);
            measure_with(
                frames,
                |i| {
                    list.remove(&mut doc, FEED_ROWS - 1, 1);
                    list.insert(&mut doc, 0, 1);
                    let newest = FEED_ROWS + i;
                    list.sync(&mut doc, |doc, row, r| bind_row(doc, row, newest - r, &mut text));
                    let damage = doc.update(viewport(WIDTH, LIST_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(all(ruin_insert_clone, not(ruin_list_edits)))]
        Scene::Feed => {
            // Before virtual lists took rows in and out (0.43), every item is a row in the page: a new item at the
            // top is a copy of the newest row, filled in, and the oldest row leaves.
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, LIST_HEIGHT));
            upload(gpu, &mut doc, damage);
            let list = elements(&doc, "div")[0];
            let mut text = String::new();
            measure_with(
                frames,
                |i| {
                    let tree = doc.tree();
                    let (first, last) = (tree.node(list).first_child(), tree.node(list).last_child());
                    let (first, last) = (first.expect("the feed has rows"), last.expect("the feed has rows"));
                    doc.remove(last).expect("the oldest row leaves");
                    let row = doc.insert_clone(list, Some(first), first).expect("a new row comes in");
                    let spans: Vec<NodeId> = doc.tree().children(row).collect();
                    let k = FEED_ROWS + i;
                    for (span, write) in spans.into_iter().zip([row_label_into, value_into]) {
                        let t = doc.tree().node(span).first_child().expect("the span has text");
                        write(k, &mut text);
                        doc.set_text(t, &text);
                    }
                    let damage = doc.update(viewport(WIDTH, LIST_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(ruin_hud)]
        Scene::Hud => {
            // The app's frames are a frame of time apart, from its first: a few to lay the HUD out and click ×16,
            // as the user does, and for the app to grow it, then the measured ones.
            let at = hud_viewport();
            let mut doc = Document::new();
            let mut app = crate::hud::mount(&mut doc);
            let mut setup = 0;
            let mut clicked = false;
            while setup < HUD_SETUP_FRAMES || !clicked {
                assert!(setup < 60, "the HUD's ×16 button is laid out");
                let damage = hud_frame(&mut doc, app.as_mut(), setup, at);
                upload(gpu, &mut doc, damage);
                clicked = clicked || crate::hud::click_x16(&mut doc);
                setup += 1;
            }
            measure_with(
                frames,
                |i| {
                    let damage = hud_frame(&mut doc, app.as_mut(), setup + i, at);
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        #[cfg(ruin_gizmos)]
        Scene::Gizmos => {
            let (mut doc, at) = opened(scene);
            let mut level = crate::gizmos::Level::new(&mut doc);
            let damage = doc.update(at);
            upload(gpu, &mut doc, damage);
            // The view's pixels are drawn in the frame's own submission. On a runner that's the CPU's work too, for
            // longer than the frame: left running, it takes the cores from the frames after it.
            let device = gpu.as_ref().map(|g| g.device.clone());
            level.press(&mut doc);
            let damage = doc.update(at);
            upload(gpu, &mut doc, damage);
            measure_with(
                frames,
                |i| {
                    level.drag(&mut doc, i);
                    let damage = doc.update(at);
                    upload(gpu, &mut doc, damage)
                },
                || {
                    submit();
                    if let Some(device) = &device {
                        let _ = device.poll(wgpu::PollType::wait_indefinitely());
                    }
                },
            )
        }
        #[cfg(ruin_layers)]
        Scene::Layers => {
            let (mut doc, at) = opened(scene);
            let mut host = crate::layers::Host::new(&mut doc, at);
            measure_with(frames, |i| host.frame(&mut doc, at, i), &mut submit)
        }
        Scene::Resize => {
            let (mut doc, _) = opened(scene);
            let damage = doc.update(viewport(WIDTH, DASHBOARD_HEIGHT));
            upload(gpu, &mut doc, damage);
            measure_with(
                frames,
                |i| {
                    let width = if i % 2 == 0 { NARROW } else { WIDTH };
                    let damage = doc.update(viewport(width, DASHBOARD_HEIGHT));
                    upload(gpu, &mut doc, damage)
                },
                &mut submit,
            )
        }
        // The scenes [`unavailable`] turns away.
        #[allow(unreachable_patterns)]
        _ => unreachable!("{} isn't available in this version", scene.title()),
    }
}

/// The frames the HUD scene runs before its warm-up: it's clicked to ×16 after the first.
#[cfg(ruin_hud)]
const HUD_SETUP_FRAMES: usize = 4;

#[cfg(ruin_hud)]
fn hud_viewport() -> Viewport {
    Viewport {
        width: crate::hud::SIZE.0,
        height: crate::hud::SIZE.1,
        auto_height: false,
    }
}

/// The HUD's frame `n`, as a host runs it: the page's time, the app's frame, then the update.
#[cfg(ruin_hud)]
fn hud_frame(doc: &mut Document, app: &mut dyn crate::hud::App, n: usize, at: Viewport) -> Damage {
    let time = spinner_time(n);
    doc.set_time(time);
    app.frame(doc, time);
    doc.update(at)
}

/// Fills a list's row in with row number `k`'s label and value.
#[cfg(ruin_virtual_list)]
fn bind_row(doc: &mut Document, row: &ruin::Row, k: usize, text: &mut String) {
    row_label_into(k, text);
    doc.set_text(row.texts[0], text);
    value_into(k, text);
    doc.set_text(row.texts[1], text);
}
