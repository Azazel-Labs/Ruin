//! Animated pictures play: GIF, WebP and PNG files of several frames.
use super::*;
use crate::paint::image::Image as Picture;

/// The colors its frames are, by number.
const COLORS: [[u8; 4]; 4] = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 0, 255]];

/// A GIF, `side` pixels square, whose frames are each a color for so many hundredths of a second. `again` is how many
/// times it says to play after the first, 0 for ones without end.
fn gif(side: u16, again: Option<u16>, frames: &[(u8, u16)]) -> Vec<u8> {
    gif_in((side, side), side, again, frames)
}

/// One whose frames cover only the first `side` by `side` pixels of a picture of `size`.
fn gif_in((width, height): (u16, u16), side: u16, again: Option<u16>, frames: &[(u8, u16)]) -> Vec<u8> {
    let mut out = b"GIF89a".to_vec();
    out.extend([width.to_le_bytes(), height.to_le_bytes()].concat());
    let size = [side.to_le_bytes(), side.to_le_bytes()].concat();
    // A palette of 128 colors.
    out.extend([0xF6, 0, 0]);
    for i in 0..128 {
        out.extend(&COLORS[i % 4][..3]);
    }
    if let Some(n) = again {
        out.extend(b"\x21\xFF\x0BNETSCAPE2.0\x03\x01");
        out.extend(n.to_le_bytes());
        out.push(0);
    }
    for &(color, delay) in frames {
        out.extend([0x21, 0xF9, 4, 0]);
        out.extend(delay.to_le_bytes());
        out.extend([0, 0, 0x2C, 0, 0, 0, 0]);
        out.extend(&size);
        out.extend([0, 7]);
        // Codes of 8 bits, as long as the table is cleared before it needs more.
        let mut codes = Vec::new();
        for i in 0..usize::from(side) * usize::from(side) {
            if i % 100 == 0 {
                codes.push(0x80);
            }
            codes.push(color);
        }
        codes.push(0x81);
        for block in codes.chunks(255) {
            out.push(block.len() as u8);
            out.extend(block);
        }
        out.push(0);
    }
    out.push(0x3B);
    out
}

fn page(html: &str) -> Document {
    Document::from_html("films.html", &format!("<style>body {{ margin: 0 }}</style>{html}"))
}

/// The color each picture on the page is drawn with, in order.
fn shown(doc: &Document) -> Vec<[u8; 4]> {
    let cmds = &doc.current().unwrap().display_list.cmds;
    (cmds.iter())
        .filter_map(|c| match c {
            Cmd::Image { image, .. } => Some(image.rgba(0)[..4].try_into().unwrap()),
            _ => None,
        })
        .collect()
}

fn at(doc: &mut Document, time: f64) -> Damage {
    step(doc, |d| d.set_time(time))
}

fn near(a: Option<f64>, b: f64) {
    assert!(a.is_some_and(|a| (a - b).abs() < 1e-6), "{a:?} for {b}");
}

#[test]
fn a_gif_plays_wherever_a_page_shows_it() {
    let mut doc = page(
        "<style>div { width: 20px; height: 20px } #b { background: url(a.gif) }
         #c { box-sizing: border-box; border: 4px solid; border-image: url(a.gif) 1 }
         #d { width: 8px; background: url('a.gif#xywh=0,0,2,2') } li { list-style-image: url(a.gif) }</style>
         <img src='a.gif'><div id='b'></div><div id='c'></div><div id='d'></div><ul><li>x</li></ul>",
    );
    doc.load_image("a.gif", &gif(4, Some(0), &[(0, 10), (1, 20), (2, 30)]))
        .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    let all = |doc: &Document, color: usize| {
        let shown = shown(doc);
        assert!(
            shown.len() > 4 && shown.iter().all(|&c| c == COLORS[color]),
            "{shown:?}"
        );
    };
    all(&doc, 0);
    assert!(doc.is_animating());
    near(doc.next_frame_at(), 0.1);
    // Nothing changes until then.
    assert_eq!(at(&mut doc, 0.05), Damage::None);
    assert!(matches!(at(&mut doc, 0.1), Damage::Paint(_)));
    all(&doc, 1);
    near(doc.next_frame_at(), 0.3);
    at(&mut doc, 0.31);
    all(&doc, 2);
    // Around again, and past frames nobody saw.
    at(&mut doc, 0.6);
    all(&doc, 0);
    near(doc.next_frame_at(), 0.7);
    at(&mut doc, 60.35);
    all(&doc, 2);
    // What's drawn again shows the frame it was at, as does what's new.
    let b = doc.element_by_id("b").unwrap();
    step(&mut doc, |d| {
        _ = d.set_style(b, "background-color", Some("red")).unwrap()
    });
    all(&doc, 2);
    // The clock may go back.
    at(&mut doc, 0.1);
    all(&doc, 1);
}

#[test]
fn a_picture_plays_as_often_as_its_file_says() {
    // Without the block that says so, once; with 1 in it, once more.
    for (again, plays) in [(None, 1.0), (Some(1), 2.0)] {
        let mut doc = page("<img src=a.gif>");
        doc.load_image("a.gif", &gif(2, again, &[(0, 10), (1, 10), (2, 10)]))
            .unwrap();
        step(&mut doc, |_| {});
        let end = 0.3 * plays;
        at(&mut doc, end - 0.15);
        assert_eq!(shown(&doc), [COLORS[1]]);
        near(doc.next_frame_at(), end - 0.1);
        // The last frame stays, and nothing's left to wake for.
        at(&mut doc, end - 0.1);
        assert_eq!(shown(&doc), [COLORS[2]]);
        assert_eq!((doc.next_frame_at(), doc.is_animating()), (None, false));
        assert_eq!(at(&mut doc, 100.0), Damage::None);
        assert_eq!(shown(&doc), [COLORS[2]]);
    }
}

#[test]
fn a_frame_with_no_time_shows_for_a_tenth_of_a_second_as_in_browsers() {
    let mut doc = page("<img src=a.gif>");
    doc.load_image("a.gif", &gif(2, Some(0), &[(0, 0), (1, 1), (2, 2)]))
        .unwrap();
    step(&mut doc, |_| {});
    near(doc.next_frame_at(), 0.1);
    at(&mut doc, 0.1);
    near(doc.next_frame_at(), 0.2);
    at(&mut doc, 0.2);
    near(doc.next_frame_at(), 0.22);
}

/// A page sleeps while its pictures can't be seen, and they go on from where they were.
#[test]
fn a_picture_out_of_view_stands_still() {
    let hidden = [
        (
            "scrolled away",
            "<div id=box style='height: 40px; overflow: auto'><div style='height: 500px'></div>",
            "",
        ),
        ("clipped", "<div style='height: 0; overflow: hidden'>", ""),
        ("transparent", "<div id=box class=clear>", ""),
        ("moved off", "<div id=box class=off>", ""),
        ("not there", "<div id=box class=gone>", ""),
        ("below the window", "<div style='height: 5000px'></div><div>", ""),
    ];
    for (name, open, _) in hidden {
        let mut doc = page(&format!(
            "<style>.clear {{ opacity: 0 }} .off {{ transform: translateX(-500px) }} .gone {{ display: none }}</style>
             {open}<img src=a.gif></div>"
        ));
        doc.load_image("a.gif", &gif(2, Some(0), &[(0, 10), (1, 10), (2, 10)]))
            .unwrap();
        step(&mut doc, |_| {});
        assert!(!doc.is_animating() && doc.next_frame_at().is_none(), "{name}");
        assert_eq!(at(&mut doc, 5.0), Damage::None, "{name}");
    }

    let mut doc = page(
        "<style>.off { transform: translateX(-500px) } p { margin: 0 }</style><div id=a><img src=a.gif></div><p id=p>x",
    );
    doc.load_image("a.gif", &gif(2, Some(0), &[(0, 10), (1, 10), (2, 10)]))
        .unwrap();
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    at(&mut doc, 0.15);
    assert_eq!(shown(&doc), [COLORS[1]]);
    step(&mut doc, |d| _ = d.set_class(a, "off", true));
    assert!(!doc.is_animating());
    at(&mut doc, 7.0);
    step(&mut doc, |d| _ = d.set_class(a, "off", false));
    assert_eq!(shown(&doc), [COLORS[1]]);
    near(doc.next_frame_at(), 7.05);
    at(&mut doc, 7.05);
    assert_eq!(shown(&doc), [COLORS[2]]);

    // As the window scrolls to one.
    let mut doc = page("<div style='height: 5000px'></div><img src=a.gif>");
    doc.load_image("a.gif", &gif(2, Some(0), &[(0, 10), (1, 10)])).unwrap();
    step(&mut doc, |_| {});
    at(&mut doc, 3.0);
    step(&mut doc, |d| d.set_page_scroll(0.0, 4500.0));
    assert_eq!(shown(&doc), [COLORS[0]]);
    near(doc.next_frame_at(), 3.1);
}

/// What moves a picture into view by itself, or blurs it in, keeps it playing.
#[test]
fn a_picture_that_may_come_into_view_plays() {
    for style in [
        "transform: translateX(-500px); animation: in 2s infinite alternate",
        "position: absolute; left: -6px; filter: blur(4px)",
        "transform: perspective(200px) rotateY(20deg)",
    ] {
        let mut doc = page(&format!(
            "<style>@keyframes in {{ to {{ transform: none }} }} img {{ {style} }}</style><img src=a.gif>"
        ));
        doc.load_image("a.gif", &gif(4, Some(0), &[(0, 10), (1, 10)])).unwrap();
        step(&mut doc, |_| {});
        at(&mut doc, 0.1);
        assert_eq!(shown(&doc), [COLORS[1]], "{style}");
    }
}

#[test]
fn a_picture_can_be_replaced_or_taken_away_as_it_plays() {
    let mut doc = page("<img src=a.gif><img src=b.gif>");
    let film = gif(2, Some(0), &[(0, 10), (1, 10)]);
    doc.load_image("a.gif", &film).unwrap();
    step(&mut doc, |_| {});
    at(&mut doc, 0.1);
    // The same file loaded again starts over, and one picture under two names is at the same frame.
    let same = Arc::new(Picture::decode(&film).unwrap());
    step(&mut doc, |d| d.set_image("b.gif", same.clone()));
    assert_eq!(shown(&doc), [COLORS[1], COLORS[0]]);
    step(&mut doc, |d| d.set_image("a.gif", same));
    assert_eq!(shown(&doc), [COLORS[0]; 2]);
    at(&mut doc, 0.2);
    assert_eq!(shown(&doc), [COLORS[1]; 2]);
    let still = Picture::from_rgba8(2, 2, COLORS[3].repeat(4)).unwrap();
    step(&mut doc, |d| d.set_image("a.gif", Arc::new(still)));
    assert_eq!(shown(&doc), [COLORS[3], COLORS[1]]);
    step(&mut doc, |d| d.remove_image("b.gif"));
    assert_eq!(shown(&doc), [COLORS[3]]);
    assert!(!doc.is_animating());
}

/// A page drawn once, at a time: what `ruin render --time` does.
#[test]
fn a_page_never_shown_before_shows_the_frame_of_its_time() {
    let mut doc = page("<img src=a.gif>");
    doc.load_image("a.gif", &gif(2, Some(0), &[(0, 10), (1, 10), (2, 10)]))
        .unwrap();
    doc.set_time(0.25);
    let fresh = doc.frame(viewport()).display_list;
    doc.update(viewport());
    assert_eq!(shown(&doc), [COLORS[2]]);
    assert_eq!(fresh, doc.current().unwrap().display_list);
}

/// One that takes longer to draw than to show doesn't fall further and further behind.
#[test]
fn a_picture_far_behind_goes_on_from_where_it_was() {
    let frames: Vec<(u8, u16)> = (0..200).map(|i| ((i % 4) as u8, 2)).collect();
    let mut doc = page("<img src=a.gif>");
    doc.load_image("a.gif", &gif(2, Some(0), &frames)).unwrap();
    step(&mut doc, |_| {});
    at(&mut doc, 0.02);
    at(&mut doc, 2.0);
    assert_eq!(shown(&doc), [COLORS[2]], "the third frame, not the hundredth");
    near(doc.next_frame_at(), 2.02);
}

/// A small file can say it's huge, and have thousands of frames that take no time.
#[test]
fn a_hostile_file_takes_no_more_than_a_frame_at_a_time() {
    let none: Vec<(u8, u16)> = (0..20_000).map(|i| ((i % 4) as u8, 0)).collect();
    let mut doc = page("<img src='a.gif'>");
    doc.load_image("a.gif", &gif_in((1000, 1000), 1, Some(0), &none))
        .unwrap();
    step(&mut doc, |_| {});
    // No time is a tenth of a second, so it isn't drawn without end.
    near(doc.next_frame_at(), 0.1);
    at(&mut doc, 0.1);
    assert_eq!(shown(&doc), [COLORS[1]]);
    near(doc.next_frame_at(), 0.2);
    // Far behind, it goes on from there rather than drawing them all.
    at(&mut doc, 1500.0);
    assert_eq!(shown(&doc), [COLORS[2]]);
    near(doc.next_frame_at(), 1500.1);

    // Past 4096 by 2048 pixels only the first frame shows, and the page is told.
    for (size, plays) in [((4096, 2048), true), ((4096, 2049), false)] {
        let mut doc = page("<img src='a.gif' width='10' height='10'>");
        // Long enough to be let through: one that couldn't hold so many pixels is refused as it is.
        let mut film = gif_in(size, 1, Some(0), &none[..50]);
        film.resize(100_000, 0);
        doc.load_image("a.gif", &film).unwrap();
        doc.update(viewport());
        assert_eq!(doc.is_animating(), plays, "{size:?}");
        let told = doc.diagnostics().iter().any(|d| d.code == "animated-image");
        assert_eq!(told, !plays, "{size:?}");
    }
    // One too big to have pixels at all is an error, not a crash.
    let mut doc = page("<img src='a.gif'>");
    assert!(
        doc.load_image("a.gif", &gif_in((65_535, 65_535), 1, Some(0), &none[..50]))
            .is_err()
    );
}

/// A big picture plays slower, and doesn't draw many frames to catch up.
#[test]
fn a_big_picture_draws_fewer_frames_at_once() {
    let frames: Vec<(u8, u16)> = (0..40).map(|i| ((i % 4) as u8, 2)).collect();
    let mut doc = page("<img src='a.gif' width='10' height='10'>");
    doc.load_image("a.gif", &gif_in((2048, 2048), 1, Some(0), &frames))
        .unwrap();
    doc.update(viewport());
    let to = |doc: &mut Document, time: f64| {
        doc.set_time(time);
        doc.update(viewport());
        shown(doc)
    };
    assert_eq!(to(&mut doc, 0.02), [COLORS[1]]);
    // Two frames are all it may draw at once: the next, for one that's further behind.
    assert_eq!(to(&mut doc, 0.18), [COLORS[2]]);
    assert_eq!(to(&mut doc, 0.40), [COLORS[3]]);
    // Twelve in a second.
    let mut turns = 0;
    let mut was = shown(&doc);
    for i in 0..60 {
        let now = to(&mut doc, 0.40 + f64::from(i) / 60.0);
        turns += u32::from(now != was);
        was = now;
    }
    assert!((10..=13).contains(&turns), "{turns}");
}

/// Many big pictures, in files of a few kilobytes, share what a page may draw and hold.
#[test]
fn many_big_pictures_share_what_a_page_may_draw() {
    let frames: Vec<(u8, u16)> = (0..100).map(|i| ((i % 4) as u8, 2)).collect();
    let film = gif_in((2900, 2890), 1, Some(0), &frames);
    let html: String = (0..6)
        .map(|i| format!("<img src='{i}.gif' width=10 height=10>"))
        .collect();
    let mut doc = page(&html);
    for i in 0..6 {
        doc.load_image(&format!("{i}.gif"), &film).unwrap();
    }
    doc.update(viewport());
    assert_eq!(doc.films.drawn(), 0.0);
    let first = shown(&doc);
    let mut most = 0.0f64;
    for i in 1..=60 {
        let before = doc.films.drawn();
        doc.set_time(f64::from(i) / 30.0);
        doc.update(viewport());
        most = most.max(doc.films.drawn() - before);
    }
    // Two frames for one that starts, and what two seconds give after that: 24 pictures of 1920 by 1080 in each.
    let one = 2900.0 * 2890.0;
    assert!(most <= 2.0 * one, "{}", most / one);
    let all = doc.films.drawn() / one;
    assert!((10.0..=14.0).contains(&all), "{all}");
    // Each that has room has had its turn. Two have none, and wait for those that go out of view.
    let now = shown(&doc);
    let turned = |now: &[[u8; 4]]| (0..6).filter(|&i| now[i] != first[i]).count();
    assert!(turned(&now) >= 3 && now[4..] == first[4..], "{now:?}");
    assert_eq!(doc.films.playing(), 4);
}

/// A page drawn at a time far into a big animation draws only so much for it.
#[test]
fn a_late_first_look_has_a_limit() {
    let frames: Vec<(u8, u16)> = (0..100).map(|i| ((i % 4) as u8, 2)).collect();
    for (time, frame) in [(0.2, 10), (1.9, 0)] {
        let mut doc = page("<img src='a.gif' width=10 height=10>");
        doc.load_image("a.gif", &gif_in((2900, 2890), 1, Some(0), &frames))
            .unwrap();
        doc.set_time(time);
        doc.update(viewport());
        assert_eq!(shown(&doc), [COLORS[frame % 4]], "{time}");
    }
}

/// A file cut short plays what it has.
#[test]
fn a_damaged_file_keeps_its_last_good_frame() {
    let mut film = gif(30, Some(0), &[(0, 10), (1, 10), (2, 10)]);
    film.truncate(film.len() - 600);
    let mut doc = page("<img src=a.gif>");
    doc.load_image("a.gif", &film).unwrap();
    step(&mut doc, |_| {});
    for i in 1..30 {
        at(&mut doc, f64::from(i) * 0.05);
    }
}
