//! What a drawing says it wrote ([`cpu::Renderer::redrawn`]): every pixel that changed, and little else.

use super::*;

/// Checks that each pixel of `renderer`'s last drawing that isn't as it was `before` is in one of the parts it says it
/// wrote, and that those don't overlap and are inside the image.
pub(super) fn assert_told(before: &cpu::Image, renderer: &cpu::Renderer, what: &str) {
    let after = renderer.image();
    let (w, h) = (after.width as usize, after.height as usize);
    assert_eq!((before.width as usize, before.height as usize), (w, h), "{what}");
    let mut told = vec![false; w * h];
    for (x, y, rw, rh) in renderer.redrawn() {
        let (x, y, rw, rh) = (x as usize, y as usize, rw as usize, rh as usize);
        assert!(
            rw > 0 && rh > 0 && x + rw <= w && y + rh <= h,
            "{what}: {rw} by {rh} at {x}, {y}"
        );
        for row in y..y + rh {
            let row = &mut told[row * w + x..row * w + x + rw];
            assert!(row.iter().all(|t| !t), "{what}: a pixel told twice");
            row.fill(true);
        }
    }
    let (old, new) = (before.pixels.as_chunks::<4>().0, after.pixels.as_chunks::<4>().0);
    if let Some(i) = (0..w * h).find(|&i| old[i] != new[i] && !told[i]) {
        panic!("{what}: pixel ({}, {}) changed and wasn't told", i % w, i / w);
    }
}

/// A 200 by 200 page: a box in the corner, another across the page from it, `open` around the first.
fn two_boxes(open: Option<(Cmd, Cmd)>) -> DisplayList {
    let fill = |x: f32, y: f32| Cmd::Fill {
        shape: RRect::new(Rect::new(x, y, 20.0, 20.0), [0.0; 4]),
        paint: Paint::Solid(Color::rgba(0.2, 0.4, 0.8, 1.0)),
        joins: [false; 4],
    };
    let (first, last) = (fill(10.0, 10.0), fill(170.0, 170.0));
    let cmds = match open {
        Some((open, close)) => vec![open, first, close, last],
        None => vec![first, last],
    };
    DisplayList {
        size: (200.0, 200.0),
        cmds,
        ..DisplayList::default()
    }
}

fn recolor(list: &mut DisplayList, i: usize) {
    let Cmd::Fill { paint, .. } = &mut list.cmds[i] else {
        panic!("a box")
    };
    *paint = Paint::Solid(Color::rgba(0.9, 0.1, 0.1, 1.0));
}

/// A new list, or one of another size, is written whole; a list nothing changed in, nowhere; and boxes that change
/// far apart, each where it is, not all they span.
#[test]
fn a_drawing_tells_what_it_wrote() {
    let mut engine = TextEngine::new();
    let mut list = two_boxes(None);
    let mut renderer = cpu::Renderer::new();
    assert_eq!(renderer.redrawn().len(), 0, "nothing drawn yet");
    renderer.render(&list, &mut engine, None);
    assert_eq!(renderer.redrawn().collect::<Vec<_>>(), [(0, 0, 200, 200)]);
    renderer.render(&list, &mut engine, Some(&[]));
    assert_eq!(renderer.redrawn().len(), 0);

    recolor(&mut list, 0);
    recolor(&mut list, 1);
    let before = renderer.image().clone();
    renderer.render(&list, &mut engine, Some(&[0..1, 1..2]));
    assert_told(&before, &renderer, "two boxes");
    let area: u32 = renderer.redrawn().map(|(.., w, h)| w * h).sum();
    assert!((800..=1200).contains(&area), "{area} pixels for two boxes of 400");

    list.size = (210.0, 200.0);
    renderer.render(&list, &mut engine, Some(&[]));
    assert_eq!(renderer.redrawn().collect::<Vec<_>>(), [(0, 0, 210, 200)]);
}

/// What changes inside a layer is told too, though it's drawn another way.
#[test]
fn a_change_in_a_layer_is_told() {
    let mut engine = TextEngine::new();
    let layer = Cmd::PushLayer {
        opacity: 0.5,
        blend: BlendMode::Normal,
    };
    let mut list = two_boxes(Some((layer, Cmd::PopLayer)));
    let mut renderer = cpu::Renderer::new();
    renderer.render(&list, &mut engine, None);
    recolor(&mut list, 1);
    let before = renderer.image().clone();
    renderer.render(&list, &mut engine, Some(std::slice::from_ref(&(1..2))));
    assert!(renderer.redrawn().len() > 0);
    assert_told(&before, &renderer, "a box in a layer");
}
