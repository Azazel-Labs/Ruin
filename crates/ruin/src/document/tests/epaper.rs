use super::*;
use crate::epaper::{Inks, Panel, Planner, Refresh, Sheet};

fn sheet(doc: &mut Document) -> Sheet {
    let frame = doc.frame(viewport());
    let image = doc.render(&frame, 1.0);
    let mut sheet = Sheet::new(image.width, image.height, Inks::BLACK_AND_WHITE);
    sheet.draw(&image.pixels, Inks::BLACK_AND_WHITE, sheet.area());
    sheet
}

/// As the guide says to for a panel, which can't show anything move: the clock jumps past the end.
#[test]
fn a_clock_that_jumps_shows_a_transition_only_where_it_ends() {
    let html = |class: &str| {
        format!(
            "<style>#a {{width:60px;height:20px;background:#ddd;transition:all 2s}} #a.on {{width:180px;background:#000}}\
             </style><div id=a class='{class}'></div>"
        )
    };
    let mut doc = Document::from_html("panel.html", &html(""));
    doc.set_media_screen(MediaScreen {
        monochrome: 1,
        update: UpdateRate::Slow,
        ..MediaScreen::default()
    });
    doc.update(viewport());
    let off = sheet(&mut doc);
    let a = doc.element_by_id("a").unwrap();
    doc.set_class(a, "on", true);
    doc.update(viewport());
    assert!(doc.is_animating());
    doc.set_time(doc.time() + 60.0);
    doc.update(viewport());
    assert!(!doc.is_animating());
    let on = sheet(&mut Document::from_html("panel.html", &html("on")));
    assert!(sheet(&mut doc) == on && on != off);
}

/// The example in `ruin::epaper`'s documentation, whose crate can't run it.
#[test]
fn only_what_changed_on_a_page_is_refreshed() {
    let mut doc = Document::from_html("page.html", "<body style='font: 40px Inter'><p id=now>8:05</p></body>");
    let view = Viewport {
        width: 800.0,
        height: 480.0,
        auto_height: false,
    };
    let inks = Inks::BLACK_AND_WHITE;
    let mut planner = Planner::new(Panel {
        partials: 8,
        rest: 180,
        longest: 24 * 60 * 60,
    });
    let mut shown = Sheet::new(800, 480, inks);
    let picture = |doc: &mut Document| {
        let frame = doc.frame(view);
        let image = doc.render(&frame, 1.0);
        let mut sheet = Sheet::new(800, 480, inks);
        sheet.draw(&image.pixels, inks, sheet.area());
        sheet
    };
    let first = picture(&mut doc);
    assert_eq!(planner.next(0, &shown, &first), Refresh::Full);
    shown = first;
    let now = doc.element_by_id("now").unwrap();
    let text = doc.tree().node(now).first_child().unwrap();
    doc.set_text(text, "8:10");
    let next = picture(&mut doc);
    let Refresh::Part(area) = planner.next(300, &shown, &next) else {
        panic!("a quick refresh");
    };
    assert!(area.width < 200 && area.height < 60, "{area:?}");
}
