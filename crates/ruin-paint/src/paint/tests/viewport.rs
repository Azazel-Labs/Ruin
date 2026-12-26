//! A retained software viewport bounds pixel storage without changing the page's drawing.

use super::*;

fn crop(image: &cpu::Image, origin: (u32, u32), size: (u32, u32)) -> cpu::Image {
    let mut pixels = Vec::new();
    for y in origin.1..origin.1 + size.1 {
        let start = ((y * image.width + origin.0) * 4) as usize;
        pixels.extend_from_slice(&image.pixels[start..start + size.0 as usize * 4]);
    }
    cpu::Image {
        width: size.0,
        height: size.1,
        pixels,
    }
}

#[test]
fn viewport_matches_a_crop_including_filter_input_outside_its_edges() {
    for effect in ["", "filter: blur(3px)", "backdrop-filter: blur(3px)"] {
        let css = format!(
            "{BASE} html {{ background: #fff }} p {{ margin: 0; font-size: 16px }}
             #clip {{ margin: 17px; width: 130px; height: 100px; overflow: hidden; border-radius: 12px }}
             #ink {{ width: 140px; height: 65px; background: #37a; transform: translate(4px, 7px); {effect} }}"
        );
        let (list, whole, mut engine) = draw_with_engine(
            "<div id=\"clip\"><div id=\"ink\"><p>Viewport text</p></div><p>Below</p></div>",
            &css,
            180.0,
            150.0,
        );
        let mut renderer = cpu::Renderer::new();
        renderer.set_backdrop(Color::WHITE);
        for origin in [(20, 21), (60, 45), (10, 80)] {
            renderer.set_view((73, 51), (origin.0 as f32, origin.1 as f32));
            let actual = renderer.render(&list, &mut engine, Some(&[]));
            assert_eq!(
                actual.pixels,
                crop(&whole, origin, (73, 51)).pixels,
                "{effect}, {origin:?}"
            );
        }
        renderer.clear_view();
        assert_eq!(renderer.render(&list, &mut engine, Some(&[])), &whole);
    }
}

/// The reference draws a translated list into a small output through the existing whole-list API.
fn reference(list: &DisplayList, engine: &mut TextEngine, size: (u32, u32), origin: (f32, f32)) -> cpu::Image {
    let mut shifted = list.clone();
    shifted.size = (size.0 as f32, size.1 as f32);
    shifted
        .cmds
        .insert(0, Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, -origin.0, -origin.1]));
    shifted.cmds.push(Cmd::PopTransform);
    for (cmd, _) in &mut shifted.animated {
        *cmd += 1;
    }
    cpu::render(&shifted, engine)
}

#[test]
fn viewport_patches_scrolls_and_resizes_match_a_fresh_drawing() {
    let css =
        format!("{BASE} div {{ margin: 10px; width: 100px; height: 40px; background: #37a; border-radius: 8px }}");
    let (mut list, _, mut engine) = draw_with_engine("<div>Some text</div><div></div>", &css, 160.0, 160.0);
    let mut renderer = cpu::Renderer::new();
    let mut size = (61, 47);
    let mut origin = (19.25, 18.5);
    renderer.set_view(size, origin);
    assert_eq!(
        renderer.render(&list, &mut engine, None),
        &reference(&list, &mut engine, size, origin)
    );
    let at = list
        .cmds
        .iter()
        .position(|cmd| matches!(cmd, Cmd::Fill { .. }))
        .expect("a fill");
    if let Cmd::Fill { paint, shape, .. } = &mut list.cmds[at] {
        *paint = Paint::Solid(Color::rgba(1.0, 0.0, 0.0, 1.0));
        *shape = shape.translate(9.0, 6.0);
    }
    let range = at..at + 1;
    assert_eq!(
        renderer.render(&list, &mut engine, Some(std::slice::from_ref(&range))),
        &reference(&list, &mut engine, size, origin)
    );
    origin = (4.5, 47.25);
    renderer.set_view(size, origin);
    assert_eq!(
        renderer.render(&list, &mut engine, Some(&[])),
        &reference(&list, &mut engine, size, origin)
    );
    size = (84, 29);
    renderer.set_view(size, origin);
    assert_eq!(
        renderer.render(&list, &mut engine, Some(&[])),
        &reference(&list, &mut engine, size, origin)
    );
    list.cmds.remove(at);
    assert_eq!(
        renderer.render(&list, &mut engine, None),
        &reference(&list, &mut engine, size, origin)
    );
}

#[test]
fn a_large_page_only_allocates_viewport_pixels() {
    let css = format!("{BASE} div {{ width: 64px; height: 64px; background: #37a }}");
    let (mut list, _, mut engine) = draw_with_engine("<div></div>", &css, 64.0, 64.0);
    list.size = (1_000_000.0, 1_000_000.0);
    list.cmds
        .insert(0, Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, 0.0, 900_000.0]));
    list.cmds.push(Cmd::PopTransform);
    let mut renderer = cpu::Renderer::new();
    renderer.set_view((32, 24), (0.0, 900_000.0));
    let image = renderer.render(&list, &mut engine, None);
    assert_eq!((image.width, image.height, image.pixels.len()), (32, 24, 32 * 24 * 4));
    assert_eq!(image.pixel(8, 8), [51, 119, 170, 255]);
    assert_eq!((renderer.raster.w, renderer.raster.h), (32, 24));
    renderer.set_view((0, 0), (0.0, 0.0));
    let image = renderer.render(&list, &mut engine, Some(&[]));
    assert_eq!((image.width, image.height), (1, 1));
}

#[test]
fn viewport_clock_updates_match_a_fresh_drawing() {
    use crate::style::transition::{AnimatedValue, Easing};

    let css = format!("{BASE} div {{ margin: 10px; width: 70px; height: 60px; background: #f00 }}");
    let (mut list, _, mut engine) = draw_with_engine("<div></div>", &css, 100.0, 100.0);
    let at = list
        .cmds
        .iter()
        .position(|cmd| matches!(cmd, Cmd::Fill { .. }))
        .expect("a fill");
    list.tracks.push(Track {
        node: NodeId::from_bits(1 << 32).unwrap(),
        property: Animatable::BackgroundColor,
        from: AnimatedValue::Colors([Color::rgba(1.0, 0.0, 0.0, 1.0); 4]),
        to: AnimatedValue::Colors([Color::rgba(0.0, 0.0, 1.0, 1.0); 4]),
        start: 0.0,
        duration: 1.0,
        easing: Easing::LINEAR,
        pivot: [0.0; 4],
        perspective: [0.0; 3],
        radii_mask: 15,
        scale: 1.0,
        animation: None,
    });
    list.animated.push((at as u32, 0));
    let (size, origin) = ((39, 41), (20.25, 15.5));
    let mut renderer = cpu::Renderer::new();
    renderer.set_view(size, origin);
    renderer.render(&list, &mut engine, None);
    for time in [0.25, 0.75, 1.0] {
        list.time = time;
        assert_eq!(
            renderer.render(&list, &mut engine, Some(&[])),
            &reference(&list, &mut engine, size, origin)
        );
    }
}
