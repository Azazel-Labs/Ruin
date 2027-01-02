use super::*;
use crate::jobs::{Pool, Scoped};
use crate::paint::vector::{FillRule, IDENTITY, PathStyle, parse_path_data};

/// Shapes of a few kinds: in place, moved by fractions, made bigger (drawn from their edges), turned, and flattened.
fn shapes(step: f32) -> DisplayList {
    let mut list = DisplayList {
        size: (320.0, 200.0),
        ..DisplayList::default()
    };
    for i in 0..24 {
        let k = i as f32;
        let through = match i % 4 {
            0 => IDENTITY,
            1 => [1.0, 0.0, 0.0, 1.0, k * 3.3 + step, 1.25],
            _ if i == 7 => [0.0; 6],
            2 => [3.0, 0.0, 0.0, 2.5, step - k, k],
            _ => [0.8, 0.3, -0.3, 0.8, 40.0 + step, k],
        };
        let d = format!("M{k} 10C90 {} 100 190 {} 150L20 90Z", 5.0 + k, 30.0 + k * 2.0);
        list.cmds.push(Cmd::PushTransform(through));
        list.cmds.push(Cmd::Path {
            path: Arc::new(parse_path_data(&d).0),
            transform: [1.0, 0.0, 0.0, 1.0, step * 0.5, 0.0],
            style: PathStyle::Fill(FillRule::NonZero),
            brush: Brush::Solid(Color::rgba(k / 24.0, 0.4, 0.9, 0.5)),
        });
        list.cmds.push(Cmd::PopTransform);
    }
    list
}

/// Paths made ready on several threads draw what one thread draws, whether all of a list is new or some of it changed.
#[test]
fn paths_made_ready_on_several_threads_draw_as_on_one() {
    let mut engine = TextEngine::new();
    let mut alone = cpu::Renderer::new();
    alone.set_jobs(Pool::serial());
    let mut many = cpu::Renderer::new();
    many.set_jobs(Pool::new(Scoped(4)));
    let mut list = shapes(0.0);
    for (step, changed) in [
        (0, None),
        (1, Some(0..72)),
        (2, Some(0..21)),
        (3, Some(30..54)),
        (4, None),
    ] {
        let next = shapes(step as f32 * 1.3);
        let range = changed.clone().unwrap_or(0..next.cmds.len());
        list.cmds[range.clone()].clone_from_slice(&next.cmds[range]);
        let fresh = cpu::render(&list, &mut engine);
        let changed = changed.as_ref().map(std::slice::from_ref);
        for (name, renderer) in [("one thread", &mut alone), ("four threads", &mut many)] {
            let drawn = renderer.render(&list, &mut engine, changed);
            assert!(drawn.pixels == fresh.pixels, "{name}, step {step}");
        }
    }
}
