//! What a page can ask for too much of is drawn as far as there's room for.

use super::*;

fn count(list: &DisplayList, of: impl Fn(&Cmd) -> bool) -> usize {
    list.cmds.iter().filter(|i| of(i)).count()
}

#[test]
fn shadows_as_far_or_many_as_there_are_leave_the_page_drawn() {
    let green = |css: &str| {
        let css = format!("{BASE} #a {{ width: 20px; height: 20px; background: #0f0; {css} }}");
        let (_, image) = draw("<div id='a'></div>", &css, 40.0, 40.0);
        assert_eq!(image.pixel(10, 10), [0, 255, 0, 255], "{css}");
    };
    green("filter: drop-shadow(1e9px 1e9px 0 red)");
    green("filter: drop-shadow(-1e9px 0 1e9px red)");
    green(&format!("filter: {}", "drop-shadow(9px 0 2px red) ".repeat(500)));
    green("filter: drop-shadow(1e30px 0 0 red)");
    green("mask: linear-gradient(#000, #000); width: 1e7px; height: 1e7px");
}

#[test]
fn layers_nest_so_deep_and_no_deeper() {
    let page = "<div class='f'>".repeat(100) + "<p id='a'></p>" + &"</div>".repeat(100);
    for css in ["filter: blur(1px)", "mix-blend-mode: multiply"] {
        let css = format!("{BASE} .f {{ {css} }} #a {{ margin: 0; width: 20px; height: 20px; background: red }}");
        let (list, _) = draw(&page, &css, 40.0, 40.0);
        let (mut open, mut most) = (0i32, 0);
        for item in &list.cmds {
            match item {
                Cmd::PushFilter(_) | Cmd::PushLayer { .. } => open += 1,
                Cmd::PopFilter | Cmd::PopLayer => open -= 1,
                _ => {}
            }
            most = most.max(open);
        }
        assert_eq!((open, most), (0, 32), "{css}");
    }
}

#[test]
fn a_wavy_line_ends_straight() {
    let css = format!(
        "{BASE} p {{ margin: 0; font: 4px sans-serif; text-decoration: underline wavy red; white-space: pre }}"
    );
    let (list, _) = draw(&format!("<p>{}</p>", "n".repeat(60_000)), &css, 100.0, 20.0);
    assert!(count(&list, |i| matches!(i, Cmd::Path { .. })) >= 1);
}

/// An icon in the color of its shadow: it's off the page, and its shadow is on it.
#[test]
fn a_shadow_is_drawn_from_however_far() {
    let icon = "position: absolute; width: 20px; height: 20px; border-radius: 6px; background: linear-gradient(90deg, #000 60%, #0006)";
    // How it's in the page, what its filter has, and a filter around it.
    for (name, more, before, after, around) in [
        ("alone", "", "", "", ""),
        ("faded", "opacity: 0.5;", "brightness(3)", "", ""),
        ("shaded", "", "", "drop-shadow(2px 3px 1px #00f8)", ""),
        (
            "blurred",
            "",
            "blur(1px)",
            "blur(1px)",
            "filter: hue-rotate(40deg) blur(1px);",
        ),
        ("turned", "rotate: 20deg;", "", "", "scale: 1.3; transform-origin: 0 0;"),
        ("clipped", "", "", "", "overflow: hidden; border-radius: 9px;"),
        ("tilted", "", "", "", "transform: perspective(200px) rotateY(25deg);"),
        (
            "tilted twice",
            "",
            "",
            "drop-shadow(2px 3px 1px #00f8)",
            "transform: perspective(200px) rotateY(25deg); filter: blur(1px);",
        ),
        ("glass", "backdrop-filter: blur(2px);", "", "", ""),
    ] {
        let at = |scale: f32, far: f32, only: bool| {
            let shadow = match only {
                // The same, close by: its shadow is just past the page's edge from it.
                true => 60.0,
                false => far,
            };
            let css = format!(
                "{BASE} .g {{ position: absolute; left: 5px; top: 5px; width: 40px; height: 40px; {around} }} \
                 #a {{ {icon}; left: {}px; top: {}px; {more} filter: {before} drop-shadow({shadow}px {}px 0 red) {after} }}",
                8.0 - shadow,
                8.0 - shadow * 0.5,
                shadow * 0.5
            );
            let (list, _) = draw("<div class='g'><div id='a'></div></div>", &css, 50.0, 50.0);
            cpu::render(&list.scaled(scale), &mut TextEngine::new())
        };
        for scale in [1.0, 2.0] {
            let near = at(scale, 0.0, true);
            assert!(
                near.pixels.chunks(4).any(|p| p[3] > 0 && p != &near.pixels[..4]),
                "{name} shows"
            );
            for far in [5000.0, 10_000.0, 50_000.0] {
                let image = at(scale, far, false);
                let most = image.pixels.iter().zip(&near.pixels).map(|(a, b)| a.abs_diff(*b)).max();
                // So far off, a number has less of a pixel to say where something is.
                assert!(most <= Some(8), "{name} at {scale} from {far}: {most:?}");
            }
        }
    }
}

/// More far shadows than one in a filter: what shows is the last one's of the others', or of the icon itself.
#[test]
fn one_filter_has_some_far_shadows() {
    let at = |left: f32, filter: &str| {
        let css = format!(
            "{BASE} #a {{ position: absolute; left: {left}px; top: 5px; width: 20px; height: 20px; background: #00f; filter: {filter} }}"
        );
        let (list, _) = draw("<div id='a'></div>", &css, 60.0, 40.0);
        cpu::render(&list.scaled(2.0), &mut TextEngine::new()).pixels
    };
    let red = at(20.0, "drop-shadow(0 0 0 red)");
    assert!(red.chunks(4).any(|p| p != &red[..4]));
    let red = at(-60.0, "drop-shadow(80px 0 0 red)");
    for (left, filter) in [
        (-10_000.0, "drop-shadow(5000px 0 0 lime) drop-shadow(5020px 0 0 red)"),
        (
            -20_000.0,
            "drop-shadow(5000px 0 0 lime) drop-shadow(6000px 0 0 #000) drop-shadow(9020px 0 0 red)",
        ),
        (
            -9000.0,
            "drop-shadow(9000px 9000px 0 lime) drop-shadow(20px -9000px 0 red)",
        ),
        // Two of these leave the third too little room to look on every side of them, so all three are moved.
        (
            -2000.0,
            "drop-shadow(1000px 0 0 lime) drop-shadow(1020px 1000px 0 lime) drop-shadow(0 -1000px 0 red)",
        ),
        (
            -1780.0,
            "drop-shadow(900px 0 0 lime) drop-shadow(0 900px 0 lime) drop-shadow(900px 450px 0 lime) drop-shadow(0 -1350px 0 red)",
        ),
    ] {
        assert!(at(left, filter) == red, "{filter}");
    }
    // The first shows too, so it stays where it is.
    let both = at(-5000.0, "drop-shadow(5020px 0 0 lime) drop-shadow(5020px 0 0 red)");
    assert!(both != red);
}

/// What a tilted box shows of what's in it isn't where it's drawn in there, before it's tilted.
#[test]
fn what_shows_only_when_tilted_stays() {
    let of = |filter: &str| {
        let css = format!(
            "{BASE} #b {{ position: absolute; left: 10px; top: 5px; width: 30px; height: 30px; transform: perspective(60px) \
             translateZ(-240px) }} #a {{ position: absolute; left: -60px; top: 0; width: 30px; height: 30px; background: #0f0; filter: {filter} }}"
        );
        draw("<div id='b'><div id='a'></div></div>", &css, 40.0, 40.0).1.pixels
    };
    let green = of("brightness(1)");
    assert!(green.chunks(4).any(|p| p[1] == 255 && p[0] == 0), "it shows");
    assert!(of("drop-shadow(30000px 0 0 red)") == green);
}

/// Drawn again as it changes, by a renderer that keeps its pixels: the icon, its color, and its filter to one that isn't far.
#[test]
fn a_far_shadow_changes_as_a_fresh_one_is() {
    let list = |color: &str, y: f32, far: f32| {
        let css = format!(
            "{BASE} #b {{ position: absolute; width: 10px; height: 9px; background: #00f }} #a {{ position: absolute; \
             left: {}px; top: {y}px; width: 20px; height: 20px; background: #000; filter: drop-shadow({far}px 0 0 {color}) }}",
            10.0 - far
        );
        draw("<div id='a'></div><div id='b'></div>", &css, 40.0, 40.0).0
    };
    let (mut live, mut engine) = (cpu::Renderer::new(), TextEngine::new());
    for (color, y, far) in [
        ("red", 5.0, 9000.0),
        ("lime", 5.0, 9000.0),
        ("lime", 12.0, 9000.0),
        ("lime", 12.0, 0.0),
        ("lime", 3.0, 0.0),
        ("red", 3.0, 20_000.0),
    ] {
        let list = list(color, y, far);
        let all = 0..list.cmds.len();
        let drawn = live
            .render(&list, &mut engine, Some(std::slice::from_ref(&all)))
            .clone();
        assert!(
            drawn.pixels == cpu::render(&list, &mut engine).pixels,
            "{color} at {y} from {far}"
        );
        assert_eq!(drawn.pixel(20, 14)[2], 0, "it shows: {color} at {y} from {far}");
    }
}

/// What casts a shadow far away and shows too is drawn where it is.
#[test]
fn what_shows_and_casts_a_far_shadow_stays() {
    for css in ["", "opacity: 0.5;"] {
        let of = |filter: &str| {
            let css = format!("{BASE} #a {{ {css} width: 20px; height: 20px; background: #0f0; filter: {filter} }}");
            draw("<div id='a'></div>", &css, 40.0, 40.0).1.pixels
        };
        assert!(of("drop-shadow(30000px 0 0 red)") == of("brightness(1)"), "{css}");
    }
}
