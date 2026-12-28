use crate::common::*;
use ruin::document::{Damage, Document, Viewport};

const HTML: &str = r##"<style>
body {margin:0;background:white}
.pattern {background:repeating-linear-gradient(90deg,#e64 0px,#39e 9px,#e64 18px)}
#under {position:absolute;width:180px;height:150px}
#glass {position:absolute;left:12px;top:15px;width:85px;height:65px;border-radius:12px;
    transform:rotate(6deg);background:#fff2;transition:backdrop-filter 1s linear}
#glass.on {backdrop-filter:blur(3px) hue-rotate(180deg) brightness(0.7) drop-shadow(5px -3px 2px #0088)}
#outer {position:absolute;left:95px;top:30px;width:60px;height:90px;overflow:hidden;border-radius:10px;
    opacity:0.8;filter:blur(1px);transform:rotate(-4deg)}
#inner {width:80px;height:60px;animation:pair 2s linear infinite alternate}
@keyframes pair {
    from {backdrop-filter:blur(0px) blur(3px) drop-shadow(0px 0px 0px transparent)}
    50% {backdrop-filter:blur(3px) blur(0px) drop-shadow(4px 2px 1px #0008)}
    to {backdrop-filter:invert(1)}
}
#over {position:absolute;left:8px;top:85px;width:95px;height:50px;border-radius:6px;
    animation:blur 1s cubic-bezier(0.2,2,0.8,2) infinite alternate}
@keyframes blur {from {backdrop-filter:none} to {backdrop-filter:blur(3px)}}
</style><body><div id="under" class="pattern"></div><div id="glass"></div>
<div id="outer" class="pattern"><div id="inner"></div></div><div id="over"></div></body>"##;

#[test]
fn static_backdrop_control_matches_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let html = HTML.replace(
        "</style>",
        "#glass{transition:none}#inner{animation:none;backdrop-filter:blur(3px)}#over{animation:none}</style>",
    );
    let mut doc = Document::from_html("static-control.html", &html);
    compare(
        "backdrop-static-control",
        &mut doc,
        &mut gpu,
        Viewport {
            width: 180.0,
            height: 150.0,
            auto_height: false,
        },
        1.5,
    );
}

#[test]
fn hard_stop_backdrop_matches_cpu() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let mut doc = Document::from_html(
        "hard-stop.html",
        include_str!("../../../../docs/fixtures/backdrop-hard-stop.html"),
    );
    for scale in [1.0, 1.5, 2.0] {
        compare(
            "backdrop-hard-stop",
            &mut doc,
            &mut gpu,
            Viewport {
                width: 180.0,
                height: 150.0,
                auto_height: false,
            },
            scale,
        );
    }
}

#[test]
fn backdrop_tracks_match_cpu_and_fresh_gpu_through_clock_ticks_and_retargeting() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let viewport = Viewport {
        width: 180.0,
        height: 150.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5] {
        let mut doc = Document::from_html("backdrop-animation.html", HTML);
        doc.update(viewport);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let glass = doc.element_by_id("glass").unwrap();
        let list = doc.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        let mut clocks = 0;
        for (time, on) in [
            (0.0, Some(true)),
            (0.25, None),
            (0.5, None),
            (0.75, None),
            (0.8, Some(false)),
            (0.9, None),
            (1.25, None),
            (1.75, None),
            (2.25, None),
        ] {
            doc.set_time(time);
            if let Some(on) = on {
                doc.set_class(glass, "on", on);
            }
            let damage = doc.update(viewport);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(viewport).display_list);
            let list = frame.display_list.scaled(scale);
            match damage {
                Damage::None => {
                    gpu.renderer.set_time(time);
                    clocks += 1;
                }
                Damage::Paint(ranges) => {
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
                }
                _ => gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut()),
            }
            let image = gpu.renderer.capture(
                &gpu.device,
                &gpu.queue,
                ((180.0 * scale) as u32, (150.0 * scale) as u32),
            );
            check(&format!("backdrop-{time}"), &doc.render(&frame, scale), &image, scale);
            let mut fresh = gpu.renderer.sibling();
            let expected = fresh.render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            check(&format!("backdrop-fresh-{time}"), &expected, &image, scale);
        }
        assert!(clocks >= 5);
    }
}

/// A hover card with a backdrop filter, kept drawn at opacity 0 for its fade: fading in and out patches it, and
/// each frame the GPU draws what the CPU does; faded out, both draw the page as it is without the card.
#[test]
fn a_backdrop_card_fading_in_and_out_matches_cpu_and_draws_nothing_at_0() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let viewport = Viewport {
        width: 180.0,
        height: 150.0,
        auto_height: false,
    };
    let page = r##"<style>
body {margin:0;background:white}
#under {position:absolute;width:180px;height:150px;background:repeating-linear-gradient(90deg,#e64 0px,#39e 9px,#e64 18px)}
</style><body><div id="under"></div></body>"##;
    let card = "#card {position:absolute;left:30px;top:25px;width:110px;height:80px;border-radius:10px;\
        background:#fff3;backdrop-filter:blur(4px) brightness(0.8);opacity:0;transition:opacity 0.4s linear}\
        #card.on {opacity:1}</style>";
    let html = page
        .replace("</style>", card)
        .replace("</body>", "<div id=\"card\"></div></body>");
    let mut bare = Document::from_html("no-card.html", page);
    let bare = {
        let frame = bare.frame(viewport);
        bare.render(&frame, 1.0)
    };
    let mut doc = Document::from_html("backdrop-card.html", &html);
    doc.set_time(0.0);
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let card = doc.element_by_id("card").unwrap();
    let list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (time, on) in [
        (0.0, None),
        (0.1, Some(true)),
        (0.3, None),
        (0.6, None),
        (0.7, Some(false)),
        (0.9, None),
        (1.2, None),
    ] {
        doc.set_time(time);
        if let Some(on) = on {
            doc.set_class(card, "on", on);
        }
        let damage = doc.update(viewport);
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(viewport).display_list);
        match damage {
            Damage::None => _ = gpu.renderer.set_time(time),
            Damage::Paint(ranges) => {
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &frame.display_list, &ranges, doc.engine_mut());
            }
            other => panic!("at {time}, the card's fade took {other:?}"),
        }
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (180, 150));
        let cpu = doc.render(&frame, 1.0);
        check(&format!("backdrop-card-{time}"), &cpu, &image, 1.0);
        // At rest faded out (before it shows, and once it's gone), it draws nothing: not its backdrop either.
        if time == 0.0 || time >= 1.2 {
            assert!(
                cpu == bare,
                "faded out at {time}, the CPU draws the page without the card"
            );
            check(&format!("backdrop-card-gone-{time}"), &bare, &image, 1.0);
        }
    }
}

/// Frosted glass cards moved with the pointer by parts of a pixel, one blurred enough to run shrunk: their
/// backdrops' passes move with them, and each frame the GPU draws what the CPU and a fresh GPU renderer do.
#[test]
fn backdrop_cards_moved_match_cpu_and_fresh_gpu() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let viewport = Viewport {
        width: 180.0,
        height: 150.0,
        auto_height: false,
    };
    let page = r##"<style>
body {margin:0;background:white}
#under {position:absolute;width:180px;height:150px;background:repeating-linear-gradient(90deg,#e64 0px,#39e 9px,#e64 18px)}
.card {position:absolute;left:0;top:0;border-radius:10px;background:#fff3}
#glass {width:60px;height:40px;backdrop-filter:blur(10px) brightness(0.8)}
#frost {width:40px;height:30px;backdrop-filter:blur(2px) drop-shadow(3px 2px 2px #0008)}
</style><body><div id="under"></div><div class="card" id="glass"></div><div class="card" id="frost"></div></body>"##;
    let mut doc = Document::from_html("moved-backdrops.html", page);
    let glass = doc.element_by_id("glass").unwrap();
    let frost = doc.element_by_id("frost").unwrap();
    doc.set_translate(glass, Some((50.0, 45.0)));
    doc.set_translate(frost, Some((110.0, 80.0)));
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (k, (x, y, fx, fy)) in [
        (50.6, 45.3, 109.25, 80.5),
        (53.1, 47.9, 105.0, 83.4),
        (60.75, 50.5, 100.33, 70.0),
        (61.2, 51.1, 99.5, 69.6),
    ]
    .into_iter()
    .enumerate()
    {
        doc.set_translate(glass, Some((x, y)));
        doc.set_translate(frost, Some((fx, fy)));
        let damage = doc.update(viewport);
        let frame = doc.current().unwrap().clone();
        let Damage::Paint(ranges) = damage else {
            panic!("move {k} repaints: {damage:?}");
        };
        gpu.renderer
            .patch(&gpu.device, &gpu.queue, &frame.display_list, &ranges, doc.engine_mut());
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (180, 150));
        check(&format!("backdrop-moved-{k}"), &doc.render(&frame, 1.0), &image, 1.0);
        let mut fresh = gpu.renderer.sibling();
        let expected = fresh.render_image(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
        check(&format!("backdrop-moved-fresh-{k}"), &expected, &image, 1.0);
    }
}

/// A frosted glass card resized as it moves (a hover card filled for another place): the patches that keep its
/// passes, the build that gives them room and those after it each draw what the CPU and a fresh GPU renderer do.
#[test]
fn backdrop_card_resized_matches_cpu_and_fresh_gpu() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let viewport = Viewport {
        width: 180.0,
        height: 150.0,
        auto_height: false,
    };
    let page = r##"<style>
body {margin:0;background:white}
#under {position:absolute;width:180px;height:150px;background:repeating-linear-gradient(90deg,#e64 0px,#39e 9px,#e64 18px)}
#glass {position:absolute;left:0;top:0;width:60px;height:40px;border-radius:10px;background:#fff3;
    backdrop-filter:blur(10px) brightness(0.8)}
#glass.short {height:30px} #glass.tall {height:52px} #glass.taller {height:62px}
</style><body><div id="under"></div><div id="glass"></div></body>"##;
    let mut doc = Document::from_html("resized-backdrop.html", page);
    let glass = doc.element_by_id("glass").unwrap();
    doc.set_translate(glass, Some((50.0, 35.0)));
    doc.update(viewport);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for (k, (class, x, y)) in [
        ("short", 50.6, 35.3),
        ("", 53.1, 37.9),
        ("tall", 55.75, 36.5),
        ("taller", 56.2, 37.1),
        ("short", 60.0, 40.5),
        ("tall", 59.5, 39.6),
    ]
    .into_iter()
    .enumerate()
    {
        for c in ["short", "tall", "taller"] {
            doc.set_class(glass, c, c == class);
        }
        doc.set_translate(glass, Some((x, y)));
        let damage = doc.update(viewport);
        let frame = doc.current().unwrap().clone();
        let Damage::Paint(ranges) = damage else {
            panic!("move {k} repaints: {damage:?}");
        };
        gpu.renderer
            .patch(&gpu.device, &gpu.queue, &frame.display_list, &ranges, doc.engine_mut());
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (180, 150));
        check(&format!("backdrop-resized-{k}"), &doc.render(&frame, 1.0), &image, 1.0);
        let mut fresh = gpu.renderer.sibling();
        let expected = fresh.render_image(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
        check(&format!("backdrop-resized-fresh-{k}"), &expected, &image, 1.0);
    }
}
