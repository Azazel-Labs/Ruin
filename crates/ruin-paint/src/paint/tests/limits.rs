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
