//! Checks that a page is drawn again when what it shows changed, and only then.

use godot::classes::RenderingServer;
use godot::classes::rendering_device::{DataFormat, TextureUsageBits};
use godot::prelude::*;
use ruin::{Document, Input, Pointer, User};

use crate::gpu::{Gpu, make_texture};
use crate::page::Page;

const SIZE: (u32, u32) = (200, 100);

/// Glass over whatever is behind the page, a button that changes under the mouse, and a box that moves for a second.
const PAGE: &str = "<style>
    body { margin: 0; height: 100vh; }
    #glass { position: absolute; left: 0; top: 0; width: 100px; height: 100px; backdrop-filter: blur(2px); }
    #hover { position: absolute; left: 150px; top: 0; width: 50px; height: 20px; background: #800; }
    #hover:hover { background: #080; }
    #box { position: absolute; left: 100px; top: 50px; width: 10px; height: 10px; background: #fff; }
    #box.go { animation: go 1s linear forwards; }
    @keyframes go { to { transform: translateX(80px); } }
    </style><div id=glass></div><div id=hover></div><div id=box></div>";

/// What went wrong: nothing when it all passed.
pub fn check() -> Vec<String> {
    let mut failures = Vec::new();
    let mut page = Page::from_document(Document::from_html("still", PAGE), true);
    if !page.on_gpu() {
        return vec!["no RenderingDevice".to_owned()];
    }
    if let Err(e) = page.gpu().map_or(Ok(()), Gpu::wait) {
        return vec![e];
    }
    let mut frame = |page: &mut Page, what: &str, size, scale, time, want: bool| {
        let drew = page.frame(size, scale, time);
        if drew != want {
            failures.push(format!("{what}: {}", if drew { "drew" } else { "didn't draw" }));
        }
        page.gpu()
            .and_then(|g| g.read_root())
            .map_or_else(Vec::new, |(w, h, pixels)| {
                if (w, h) != size {
                    failures.push(format!("{what}: the picture is {w}x{h}"));
                }
                pixels
            })
    };
    let mut same = Vec::new();
    let mut alike = |what: &'static str, a: &[u8], b: &[u8], want: bool| {
        if (a == b) != want || a.is_empty() {
            same.push(format!(
                "{what}: the picture is {}",
                if want { "another" } else { "the same" }
            ));
        }
    };

    let first = frame(&mut page, "the first frame", SIZE, 1.0, 0.0, true);
    let still = frame(&mut page, "a still page, its clock moving", SIZE, 1.0, 0.1, false);
    alike("a still page", &first, &still, true);

    // What the host, the user and the game change.
    frame(&mut page, "a resize", (300, 120), 1.0, 0.1, true);
    frame(&mut page, "after a resize", (300, 120), 1.0, 0.1, false);
    frame(&mut page, "another zoom", (300, 120), 2.0, 0.1, true);
    let back = frame(&mut page, "back to its size and zoom", SIZE, 1.0, 0.1, true);
    alike("back to its size and zoom", &first, &back, true);
    page.doc
        .input(User::FIRST, Input::PointerMove(Pointer::mouse(160.0, 10.0)));
    let hovered = frame(&mut page, "a hover", SIZE, 1.0, 0.1, true);
    alike("a hover", &first, &hovered, false);
    frame(&mut page, "after a hover", SIZE, 1.0, 0.1, false);

    // The target gone, as after someone freed it.
    page.gpu().expect("on the GPU").lose_root();
    let again = frame(&mut page, "a lost target", SIZE, 1.0, 0.1, true);
    alike("a lost target", &hovered, &again, true);
    frame(&mut page, "after a lost target", SIZE, 1.0, 0.1, false);

    // An animation, to its very end.
    let node = page.doc.element_by_id("box").expect("on the page");
    page.doc.set_class(node, "go", true);
    let started = frame(&mut page, "an animation's start", SIZE, 1.0, 1.0, true);
    let middle = frame(&mut page, "an animation", SIZE, 1.0, 1.5, true);
    alike("an animation", &started, &middle, false);
    let end = frame(&mut page, "an animation's end", SIZE, 1.0, 5.0, true);
    alike("an animation's end", &middle, &end, false);
    let after = frame(&mut page, "after an animation", SIZE, 1.0, 5.1, false);
    alike("after an animation", &end, &after, true);
    let again = frame(&mut page, "the clock set back", SIZE, 1.0, 1.5, true);
    alike("the clock set back", &middle, &again, true);
    frame(&mut page, "the animation's end again", SIZE, 1.0, 5.1, true);

    // A 3D scene behind the glass, moving while the page doesn't.
    let mut rd = RenderingServer::singleton()
        .get_rendering_device()
        .expect("the page is on it");
    let fill = |color: [u8; 4]| color.repeat((SIZE.0 * SIZE.1) as usize);
    let usage = TextureUsageBits::SAMPLING_BIT | TextureUsageBits::CAN_UPDATE_BIT;
    let red = fill([255, 0, 0, 255]);
    let scene = make_texture(&mut rd, DataFormat::R8G8B8A8_UNORM, SIZE, usage, Some(&red));
    page.gpu().expect("on the GPU").scene = Some(scene);
    let over_red = frame(&mut page, "a scene behind it", SIZE, 1.0, 5.1, true);
    alike("a scene behind it", &after, &over_red, false);
    rd.texture_update(scene, 0, &PackedByteArray::from(fill([0, 0, 255, 255])));
    let over_blue = frame(&mut page, "a scene that moved", SIZE, 1.0, 5.1, true);
    alike("a scene that moved", &over_red, &over_blue, false);
    page.gpu().expect("on the GPU").scene = None;
    let alone = frame(&mut page, "the scene taken away", SIZE, 1.0, 5.1, true);
    alike("the scene taken away", &after, &alone, true);
    frame(&mut page, "after the scene", SIZE, 1.0, 5.1, false);
    drop(page);
    rd.free_rid(scene);

    // An animated picture, red for half a second and then green for good: drawn when its next frame is due, not between.
    let html = "<style>body { margin: 0 }</style><img src='film.gif' width='100' height='100'>";
    let mut page = Page::from_document(Document::from_html("film", html), true);
    if let Err(e) = page.gpu().map_or(Ok(()), Gpu::wait) {
        return vec![e];
    }
    let film = include_bytes!("../../../../crates/ruin/src/test/pages/film.gif");
    page.doc.load_image("film.gif", film).expect("a GIF");
    let red = frame(&mut page, "a GIF", SIZE, 1.0, 0.0, true);
    let still = frame(&mut page, "a GIF between frames", SIZE, 1.0, 0.3, false);
    alike("a GIF between frames", &red, &still, true);
    let green = frame(&mut page, "a GIF's next frame", SIZE, 1.0, 0.5, true);
    alike("a GIF's next frame", &red, &green, false);
    if green.get(..3).is_some_and(|c| c != [0, 170, 0]) {
        same.push(format!("a GIF's next frame: it starts with {:?}", &green[..3]));
    }
    frame(&mut page, "a GIF that ended", SIZE, 1.0, 2.0, false);
    drop(page);

    // The CPU draws until the driver has compiled the shaders, then the GPU takes over although nothing changed.
    let mut page = Page::from_document(Document::from_html("still", PAGE), true);
    let mut handover = Vec::new();
    for (time, waiting) in [(0.0, true), (0.1, true), (0.2, false), (0.3, false)] {
        page.gpu().expect("on the GPU").waiting = waiting;
        let drew = page.frame(SIZE, 1.0, time);
        handover.push((drew, page.drawn_by_gpu(), page.texture().map(|t| t.instance_id())));
    }
    let done: Vec<_> = handover.iter().map(|h| (h.0, h.1)).collect();
    if done != [(true, false), (false, false), (true, true), (false, true)] || handover[1].2 == handover[2].2 {
        failures.push(format!("from the CPU to the GPU: {done:?} (drew, on the GPU)"));
    }
    if page
        .gpu()
        .and_then(|g| g.read_root())
        .is_none_or(|(_, _, pixels)| pixels != first)
    {
        failures.push("from the CPU to the GPU: another picture".to_owned());
    }
    // And back for a change that needs a shader that isn't made, then to the GPU again.
    page.gpu().expect("on the GPU").waiting = true;
    page.doc
        .input(User::FIRST, Input::PointerMove(Pointer::mouse(160.0, 10.0)));
    let mut back = vec![page.frame(SIZE, 1.0, 0.4), page.drawn_by_gpu()];
    page.gpu().expect("on the GPU").waiting = false;
    back.extend([
        page.frame(SIZE, 1.0, 0.5),
        page.drawn_by_gpu(),
        page.frame(SIZE, 1.0, 0.6),
    ]);
    if back != [true, false, true, true, false] {
        failures.push(format!("from the GPU to the CPU and back: {back:?}"));
    }
    if page
        .gpu()
        .and_then(|g| g.read_root())
        .is_none_or(|(_, _, pixels)| pixels != hovered)
    {
        failures.push("from the GPU to the CPU and back: another picture".to_owned());
    }
    drop(page);

    // The CPU renderer keeps to the same rule.
    let mut page = Page::from_document(Document::from_html("still", PAGE), false);
    let drew = [(SIZE, 0.0), (SIZE, 0.1), ((300, 120), 0.1), ((300, 120), 0.2)].map(|(s, t)| page.frame(s, 1.0, t));
    if drew != [true, false, true, false] {
        failures.push(format!("on the CPU it drew {drew:?}"));
    }
    failures.extend(same);
    failures
}
