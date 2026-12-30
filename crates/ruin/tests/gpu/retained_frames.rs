//! A kept frame drawn again only where the page changed ([`ruin::gpu::Renderer::set_retained`]) is, pixel for
//! pixel, the frame a fresh renderer draws whole: after patches, splices, transitions and animations, layers that
//! change, and a view that moves.
//!
//! Without a GPU (or a software rasterizer such as lavapipe or WARP) the tests say so and pass.

use ruin::document::{Damage, Document, Image, User, Viewport};
use ruin::gpu::{GpuPass, wgpu};

use crate::common::*;
use crate::timing::until;

/// A renderer that keeps its frame, on white.
fn kept(gpu: &Gpu) -> ruin::gpu::Renderer {
    let mut r = gpu.renderer.sibling();
    r.set_backdrop(Some(wgpu::Color::WHITE));
    r.set_retained(true);
    r
}

/// What a fresh renderer on white draws of `list`, viewed at `view` if given.
fn fresh(
    gpu: &Gpu,
    doc: &mut Document,
    list: &ruin::document::DisplayList,
    size: (u32, u32),
    view: Option<(f32, f32)>,
    time: f64,
) -> Image {
    fresh_after(gpu, doc, list, size, view, time, None)
}

/// [`fresh`], building as `kept` would if given: a transform its patches zoomed is drawn from vectors.
fn fresh_after(
    gpu: &Gpu,
    doc: &mut Document,
    list: &ruin::document::DisplayList,
    size: (u32, u32),
    view: Option<(f32, f32)>,
    time: f64,
    kept: Option<&ruin::gpu::Renderer>,
) -> Image {
    let mut r = gpu.renderer.sibling();
    if let Some(kept) = kept {
        r.follow(kept);
    }
    r.set_backdrop(Some(wgpu::Color::WHITE));
    if let Some(origin) = view {
        r.set_view(size, origin);
    }
    r.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut());
    r.set_time(time);
    r.capture(&gpu.device, &gpu.queue, size)
}

/// Fails unless `kept` is `fresh`, pixel for pixel, saving both when they differ.
fn same(name: &str, kept: &Image, fresh: &Image) {
    assert_eq!((kept.width, kept.height), (fresh.width, fresh.height), "{name}: size");
    let off = kept
        .pixels
        .chunks(4)
        .zip(fresh.pixels.chunks(4))
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    if !off.is_empty() {
        let dir = out_dir();
        save(&dir.join(format!("{name}-kept.png")), kept);
        save(&dir.join(format!("{name}-fresh.png")), fresh);
        let w = kept.width as usize;
        let first = off[0];
        panic!(
            "{name}: {} pixels differ from a fresh frame, the first at ({}, {}): {:?} kept, {:?} fresh (images in {})",
            off.len(),
            first % w,
            first / w,
            &kept.pixels[first * 4..first * 4 + 4],
            &fresh.pixels[first * 4..first * 4 + 4],
            dir.display()
        );
    }
}

/// Whether the last render drew the kept frame again in pieces smaller than half of it.
fn piecewise(r: &ruin::gpu::Renderer, size: (u32, u32)) -> bool {
    r.core().root_damage().is_some_and(|rects| {
        let area: u64 = rects.iter().map(|r| u64::from(r[2]) * u64::from(r[3])).sum();
        area < u64::from(size.0) * u64::from(size.1) / 2
    })
}

/// Whether the last render drew in pieces, each with fewer of the root pass's instances than all of them.
fn culled(r: &ruin::gpu::Renderer) -> bool {
    let core = r.core();
    let mut runs = Vec::new();
    core.root_damage().is_some_and(|pieces| {
        !pieces.is_empty()
            && pieces.iter().all(|&piece| {
                let (mut drawn, mut all) = (0, 0);
                for item in &core.passes()[0].items {
                    if let ruin::render::PassItem::Instances(range) = item {
                        core.root_runs_in(range.clone(), piece, &mut runs);
                        drawn += runs.iter().map(|(run, _)| run.len()).sum::<usize>();
                        all += range.len();
                    }
                }
                drawn < all
            })
    })
}

#[test]
fn kept_frames_match_fresh_frames_through_patches() {
    let Some(gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; font-size: 14px; background: #f4f4f0 }
        .card { margin: 8px; padding: 12px; background: #eee; border: 2px solid #ccc; border-radius: 6px;
                box-shadow: 0 2px 6px rgba(0,0,0,0.25) }
        .card:hover { background: linear-gradient(90deg, #ddf, #fdd); border-color: #88f;
                      box-shadow: 0 4px 12px rgba(0,0,40,0.35) }
        .fade { opacity: 0.8 }
        .fade:hover { opacity: 0.4 }
        .soft { filter: blur(2px); width: 60px; height: 20px; background: #8ac; margin: 6px }
        .soft:hover { background: #c8a }
        .tilt { margin: 8px; padding: 6px; background: #cdf; border-radius: 4px; transform: rotate(3deg) }
        .tilt:hover { transform: rotate(-8deg) scale(1.2); background: #fdc }
        .clip { width: 60px; height: 20px; margin: 4px; overflow: hidden; white-space: nowrap; background: #ffd }
        .row { display: flex; gap: 4px; font-size: 10px }
        .dim .row span { color: #448 }
        .grow { padding: 20px }
    </style></head><body id="page">
        <div class="tilt" id="t">Tilted <b>text</b></div>
        <div class="clip" id="c">Cut off</div>
        <div class="soft" id="s"></div>
        <div class="row"><span>one</span><span>two</span><span id="n">3</span><span>four</span></div>
        <div class="card fade" id="b"><p>Faded <b>card</b></p></div>
        <div class="card" id="a"><p class="title" id="p">Hover me</p></div>
    </body></html>"##;
    let mut doc = Document::from_html("kept.html", html);
    let viewport = Viewport {
        width: 320.0,
        height: 300.0,
        auto_height: false,
    };
    let scale = 1.5;
    assert_eq!(doc.update(viewport), Damage::Full);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
    let mut r = kept(&gpu);
    r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    same(
        "kept-first",
        &r.capture(&gpu.device, &gpu.queue, size),
        &fresh(&gpu, &mut doc, &list, size, None, 0.0),
    );
    let id = |doc: &Document, id: &str| doc.element_by_id(id).unwrap();
    let (a, b, tilt, soft, page) = (
        id(&doc, "a"),
        id(&doc, "b"),
        id(&doc, "t"),
        id(&doc, "s"),
        id(&doc, "page"),
    );
    let text = doc.tree().children(id(&doc, "p")).next().unwrap();
    let number = doc.tree().children(id(&doc, "n")).next().unwrap();
    let cut = doc.tree().children(id(&doc, "c")).next().unwrap();
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: Vec<Step> = vec![
        ("count-4", Box::new(move |d| _ = d.set_text(number, "4"))),
        ("count-5", Box::new(move |d| _ = d.set_text(number, "5"))),
        ("count-10", Box::new(move |d| _ = d.set_text(number, "10"))),
        (
            "tilt-hover",
            Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(tilt))),
        ),
        ("tilt-leave", Box::new(move |d| _ = d.set_hovered(User::FIRST, None))),
        ("hover-a", Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(a)))),
        ("hover-b", Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(b)))),
        (
            "hover-soft",
            Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(soft))),
        ),
        ("leave", Box::new(move |d| _ = d.set_hovered(User::FIRST, None))),
        ("longer", Box::new(move |d| _ = d.set_text(text, "Hover me!"))),
        ("shorter", Box::new(move |d| _ = d.set_text(text, "Hi"))),
        ("cut-text", Box::new(move |d| _ = d.set_text(cut, "WWWWWWW"))),
        ("cut-shorter", Box::new(move |d| _ = d.set_text(cut, "Cut"))),
        ("rows-dim", Box::new(move |d| _ = d.set_class(page, "dim", true))),
        ("rows-light", Box::new(move |d| _ = d.set_class(page, "dim", false))),
        ("grow", Box::new(move |d| _ = d.set_class(a, "grow", true))),
        ("count-11", Box::new(move |d| _ = d.set_text(number, "11"))),
    ];
    let (mut pieces, mut culls) = (0, 0);
    for (name, change) in steps {
        change(&mut doc);
        let damage = doc.update(viewport);
        let frame = doc.current().unwrap();
        match &damage {
            Damage::Paint(ranges) => {
                list.patch_scaled(&frame.display_list, ranges, scale);
                if !r.patch(&gpu.device, &gpu.queue, &list, ranges, doc.engine_mut()) {
                    r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                }
            }
            Damage::None => {}
            _ => {
                list = frame.display_list.scaled(scale);
                r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            }
        }
        let image = r.capture(&gpu.device, &gpu.queue, size);
        pieces += usize::from(piecewise(&r, size));
        culls += usize::from(culled(&r));
        same(
            &format!("kept-{name}"),
            &image,
            &fresh(&gpu, &mut doc, &list, size, None, 0.0),
        );
    }
    assert!(pieces >= 8, "only {pieces} frames were drawn again in pieces");
    assert!(
        culls >= 8,
        "only {culls} frames drew less than the whole pass in each piece"
    );
}

#[test]
fn kept_frames_match_fresh_frames_along_animations_and_scrolling() {
    let Some(gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; background: white; font-size: 14px }
        #spin { width: 30px; height: 30px; margin: 10px; background: #c63; animation: spin 2s linear infinite }
        #glow { width: 60px; height: 20px; margin: 10px; background: #36c; animation: glow 1s linear infinite alternate }
        #fade { margin: 10px; animation: fade 1s linear infinite alternate }
        #slide { width: 40px; height: 12px; background: #3a3; animation: slide 1.5s ease-in-out infinite alternate }
        .tall { height: 600px; background: linear-gradient(#eee, #ccd) }
        @keyframes spin { to { transform: rotate(360deg) } }
        @keyframes glow { to { background-color: #c3c } }
        @keyframes fade { from { opacity: 1 } to { opacity: 0.2 } }
        @keyframes slide { from { transform: translateX(0) } to { transform: translateX(120px) } }
    </style></head><body>
        <div id="spin"></div><div id="glow"></div><div id="fade">Fading <b>words</b></div><div id="slide"></div>
        <div class="tall"></div>
    </body></html>"##;
    let mut doc = Document::from_html("kept-moving.html", html);
    let viewport = Viewport {
        width: 240.0,
        height: 800.0,
        auto_height: false,
    };
    let scale = 1.0;
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = doc.current().unwrap().display_list.scaled(scale);
    let size = (240, 200);
    let mut r = kept(&gpu);
    r.set_view(size, (0.0, 0.0));
    r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut pieces = 0;
    let mut origin = (0.0, 0.0);
    for step in 0..16 {
        let time = f64::from(step) * 0.13;
        // The view moves now and then, as a scroll does.
        if step % 5 == 4 {
            origin.1 += 37.0;
            r.set_view(size, origin);
        }
        doc.set_time(time);
        assert_eq!(doc.update(viewport), Damage::None);
        r.set_time(time);
        let image = r.capture(&gpu.device, &gpu.queue, size);
        pieces += usize::from(piecewise(&r, size));
        let want = fresh(&gpu, &mut doc, &list, size, Some(origin), time);
        same(&format!("kept-moving-{step}"), &image, &want);
    }
    assert!(pieces >= 8, "only {pieces} frames were drawn again in pieces");
}

/// A page with a blurred panel (`backdrop-filter`) is drawn again only where it changed while what's under the panel
/// holds, and whole when that changes: either way, what a fresh renderer draws.
#[test]
fn kept_frames_with_a_backdrop_match_fresh_frames() {
    let Some(gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; background: #e8e4dc; font-size: 14px }
        .under { position: absolute; left: 180px; top: 20px; width: 90px; height: 90px; background: #c63 }
        .under.on { background: #36c }
        .panel { position: absolute; left: 160px; top: 10px; width: 120px; height: 160px;
                 background: rgba(255, 255, 255, 0.3); backdrop-filter: blur(6px) }
        .count { position: absolute; left: 10px; top: 200px; width: 60px; padding: 4px; background: #ffd }
    </style></head><body>
        <div class="under" id="u"></div><div class="panel"></div><div class="count" id="n">3</div>
    </body></html>"##;
    let mut doc = Document::from_html("kept-backdrop.html", html);
    let viewport = Viewport {
        width: 320.0,
        height: 260.0,
        auto_height: false,
    };
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut list = doc.current().unwrap().display_list.scaled(1.0);
    let size = (320, 260);
    let mut r = kept(&gpu);
    r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    same(
        "kept-backdrop-first",
        &r.capture(&gpu.device, &gpu.queue, size),
        &fresh(&gpu, &mut doc, &list, size, None, 0.0),
    );
    let under = doc.element_by_id("u").unwrap();
    let number = doc.tree().children(doc.element_by_id("n").unwrap()).next().unwrap();
    type Step = (&'static str, bool, Box<dyn Fn(&mut Document)>);
    let steps: Vec<Step> = vec![
        ("still", true, Box::new(|_| {})),
        ("count-4", true, Box::new(move |d| _ = d.set_text(number, "4"))),
        ("under-on", false, Box::new(move |d| _ = d.set_class(under, "on", true))),
        ("count-5", true, Box::new(move |d| _ = d.set_text(number, "5"))),
        (
            "under-off",
            false,
            Box::new(move |d| _ = d.set_class(under, "on", false)),
        ),
        ("count-6", true, Box::new(move |d| _ = d.set_text(number, "6"))),
        ("still-again", true, Box::new(|_| {})),
    ];
    for (name, pieces, change) in steps {
        change(&mut doc);
        let damage = doc.update(viewport);
        let frame = doc.current().unwrap();
        match &damage {
            Damage::Paint(ranges) => {
                list.patch_scaled(&frame.display_list, ranges, 1.0);
                if !r.patch(&gpu.device, &gpu.queue, &list, ranges, doc.engine_mut()) {
                    r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                }
            }
            Damage::None => {}
            _ => {
                list = frame.display_list.scaled(1.0);
                r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            }
        }
        let image = r.capture(&gpu.device, &gpu.queue, size);
        assert_eq!(piecewise(&r, size), pieces, "{name}: drawn in pieces");
        same(
            &format!("kept-backdrop-{name}"),
            &image,
            &fresh(&gpu, &mut doc, &list, size, None, 0.0),
        );
    }
}

/// Numbers all over a page that change every frame, then one alone, then all again, in a window that changes size on the
/// way: the frames drawn straight into the target, those kept, and the first kept after each are what a fresh renderer
/// draws.
#[test]
fn frames_that_change_most_of_the_page_match_fresh_frames() {
    let Some(gpu) = gpu() else { return };
    let mut html = String::from(
        "<html><head><style>body { margin: 0; padding: 8px; background: #f4f5f7; font-size: 12px }
        #grid { display: grid; grid-template-columns: repeat(6, 1fr); gap: 4px }
        #grid div { height: 18px; text-align: center; background: #fff; border: 1px solid #dde0e8; border-radius: 4px }
        </style></head><body><div id=grid>",
    );
    for k in 0..60 {
        html.push_str(&format!("<div id=n{k}>{k:06}</div>"));
    }
    html.push_str("</div></body></html>");
    let mut doc = Document::from_html("kept-numbers.html", &html);
    let cells: Vec<_> = (0..60)
        .map(|k| doc.element_by_id(&format!("n{k}")).unwrap())
        .map(|cell| doc.tree().children(cell).next().unwrap())
        .collect();
    let mut r = kept(&gpu);
    let mut list: Option<ruin::document::DisplayList> = None;
    // By frame: how many of the numbers change, the window's width, and whether the frame is kept, not drawn straight
    // into the target.
    let steps = [
        // Nothing is kept until a small change.
        &[(60, 480.0, false); 8][..],
        &[(1, 480.0, true); 3],
        // One frame that changes most of it, between small changes, is still kept.
        &[(60, 480.0, true), (1, 480.0, true)],
        // The window is resized, and once back at the size of what's kept.
        &[(60, 400.0, false), (60, 480.0, true), (60, 400.0, false)],
        &[(1, 400.0, true); 3],
        &[(0, 480.0, false), (0, 480.0, true), (1, 480.0, true)],
        // Many in a row: the first few are kept.
        &[(60, 480.0, true); 4],
        &[(60, 480.0, false); 3],
        &[(1, 480.0, true); 2],
    ]
    .concat();
    // A frame that's kept is copied into the target, which is timed on its own where that can be.
    let timed = gpu
        .device
        .features()
        .contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
        && r.set_gpu_timing(&gpu.queue, true).changed();
    let (mut was, mut last) = (0.0, None);
    for (step, (changes, width, keeps)) in steps.into_iter().enumerate() {
        for (k, &cell) in cells.iter().take(changes).enumerate() {
            doc.set_text(cell, &format!("{:06}", (k * 7919 + (step + 1) * 104_729) % 1_000_000));
        }
        let damage = doc.update(Viewport {
            width,
            height: 260.0,
            auto_height: false,
        });
        let frame = doc.current().unwrap();
        let patched = match (&damage, &mut list) {
            (Damage::None, Some(_)) => true,
            (Damage::Paint(ranges), Some(list)) => {
                list.patch_scaled(&frame.display_list, ranges, 1.0);
                r.patch(&gpu.device, &gpu.queue, list, ranges, doc.engine_mut())
            }
            _ => {
                list = Some(frame.display_list.scaled(1.0));
                false
            }
        };
        let list = list.as_ref().unwrap();
        if !patched {
            r.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut());
        }
        let size = (width as u32, 260);
        let image = r.capture(&gpu.device, &gpu.queue, size);
        if timed {
            gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            let time = until(|| r.gpu_frame_time().filter(|t| Some(t.frame) > last));
            let copied = time.passes.iter().any(|p| p.0 == GpuPass::KeptCopy);
            assert_eq!(copied, keeps, "frame {step}: kept, {:?}", time.names);
            last = Some(time.frame);
        }
        same(
            &format!("kept-numbers-{step}"),
            &image,
            &fresh(&gpu, &mut doc, list, size, None, 0.0),
        );
        if patched && width == was {
            assert_eq!(piecewise(&r, size), changes < 60, "frame {step}: drawn in pieces");
        }
        // Drawn in pieces over a frame that was kept.
        was = if keeps { width } else { 0.0 };
    }
}

/// Every example, hovered here and there along its animations, kept and drawn again in pieces, is what a fresh
/// renderer draws whole.
#[test]
fn kept_examples_match_fresh_frames() {
    let Some(gpu) = gpu() else { return };
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut pages: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    pages.sort();
    let viewport = Viewport {
        width: 640.0,
        height: 480.0,
        auto_height: false,
    };
    let mut pieces = 0;
    for page in pages {
        let name = page.file_stem().unwrap().to_string_lossy().into_owned();
        let mut doc = Document::open(&page).unwrap();
        doc.update(viewport);
        let mut list = doc.current().unwrap().display_list.clone();
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let mut r = kept(&gpu);
        r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        for step in 0..8u32 {
            let time = f64::from(step) * 0.11;
            let (x, y) = (40.0 + 83.0 * step as f32 % 600.0, 30.0 + 57.0 * step as f32 % 440.0);
            let hovered = doc.hit_test(x, y);
            doc.set_hovered(User::FIRST, hovered);
            doc.set_time(time);
            let damage = doc.update(viewport);
            let frame = doc.current().unwrap();
            match &damage {
                Damage::Paint(ranges) => {
                    list.patch_scaled(&frame.display_list, ranges, 1.0);
                    if !r.patch(&gpu.device, &gpu.queue, &list, ranges, doc.engine_mut()) {
                        r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                    }
                }
                Damage::None => {}
                _ => {
                    list = frame.display_list.clone();
                    r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                }
            }
            r.set_time(time);
            let image = r.capture(&gpu.device, &gpu.queue, size);
            pieces += usize::from(piecewise(&r, size));
            same(
                &format!("kept-{name}-{step}"),
                &image,
                &fresh_after(&gpu, &mut doc, &list, size, None, time, Some(&r)),
            );
        }
    }
    assert!(pieces >= 40, "only {pieces} frames were drawn again in pieces");
}
