//! Runs the dashboard with no chip and no panel: two days on a pretend panel, which is as strict as the real one's
//! datasheet and leaves ghosts as it does. `cargo test` puts pictures in `target/tmp`.
use dashboard::dashboard::{Dashboard, PANEL};
use dashboard::home::{self, DAY};
use dashboard::uc8179::{Error, Uc8179};
use embedded_hal::digital::{ErrorType, InputPin};
use panel::{H, Panel, W, Wire, Wires};
use ruin_small::epaper::{Planner, Refresh, Sheet};

fn save(name: &str, rgb: &[u8]) {
    let mut out = format!("P6 {W} {H} 255\n").into_bytes();
    out.extend(rgb);
    std::fs::write(format!("{}/{name}.ppm", env!("CARGO_TARGET_TMPDIR")), out).unwrap();
}

fn save_dots(name: &str, packed: &[u8]) {
    let dots = packed.iter().flat_map(|b| (0..8).map(move |i| b & 0x80 >> i != 0));
    save(name, &dots.flat_map(|on| [u8::from(on) * 255; 3]).collect::<Vec<_>>());
}

fn driver(panel: &Panel) -> Uc8179<Wire, Wire, Wire, Wire> {
    let Wires {
        spi,
        select,
        data,
        reset,
        ready,
        delay,
    } = panel.wires();
    Uc8179 {
        spi,
        select,
        data,
        reset,
        ready,
        delay,
    }
}

/// The page at a minute, drawn from nothing, as the chip does after each deep sleep.
fn page(minute: u32) -> Sheet {
    Dashboard::new().at(minute)
}

#[test]
fn the_page_is_ruins_own() {
    let plans = ["p0", "p1", "p2", "p3", "p4", "p5"];
    let icon = |name: &str| format!("icons/{name}.svg");
    let (snow, cloud, clearing, sun) = (icon("snow"), icon("cloud"), icon("clearing"), icon("sun"));
    let changes = [
        ("at", "at 8:20"),
        ("h1", "11:00"),
        ("i1", &cloud),
        ("t1", "0°"),
        ("i0", &snow),
        ("t0", "−2°"),
        ("i2", &clearing),
        ("t2", "2°"),
        ("i3", &sun),
        ("t3", "3°"),
        ("i4", &cloud),
        ("t4", "1°"),
        ("alt", plans[0]),
        ("focus", plans[1]),
        ("room", "20.0°"),
        ("bus", "8:32"),
    ];
    let ruin = ruin_small_bake::sheet(include_str!("../page.html"), W as u32, H as u32, &changes);
    let ours = page(500);
    save_dots("page", ours.bytes());
    save_dots("page-ruin", ruin.bytes());
    let off: u32 = ours
        .bytes()
        .iter()
        .zip(ruin.bytes())
        .map(|(a, b)| (a ^ b).count_ones())
        .sum();
    println!("{off} dots aren't Ruin's");
    // Letters are up to half a pixel off, as they're only placed at whole ones here.
    assert!(off < 7000, "{off} dots aren't Ruin's");
}

#[test]
fn laying_out_what_changed_is_laying_it_all_out() {
    let mut kept = Dashboard::new();
    let mut minute = 0;
    while minute < DAY {
        assert!(kept.at(minute) == page(minute), "minute {minute}");
        assert!(kept.layout_is_fresh(), "minute {minute}");
        minute = home::next(minute);
    }
}

#[test]
fn the_panel_shows_each_minute_for_two_days() {
    let panel = Panel::new();
    let mut planner = Planner::new(PANEL);
    let (mut minute, mut shown) = (420, None);
    let (mut full, mut quick, mut ghost) = (0, 0, 0f32);
    while minute < 420 + 2 * DAY {
        // All that the chip keeps through a deep sleep: these bytes, and which minute the panel shows.
        planner = Planner::from_bytes(PANEL, &planner.to_bytes());
        let before = page(shown.unwrap_or(minute));
        let wanted = page(minute);
        let how = planner.next(minute * 60, &before, &wanted);
        driver(&panel).refresh(how, &before, &wanted).unwrap();
        assert!(
            panel.reads() == wanted.bytes(),
            "minute {minute}: the panel shows something else"
        );
        assert!(panel.is_asleep());
        let done = panel.done();
        assert_eq!(done.len(), 1, "minute {minute}: {how:?}");
        match how {
            Refresh::Full => full += 1,
            Refresh::Part(area) => {
                quick += 1;
                assert!(done[0].is_quick);
                let [l, t, r, b] = done[0].window.map(|v| v as u32);
                assert_eq!([l, t, r - l, b - t], [area.x, area.y, area.width, area.height]);
            }
            _ => panic!("minute {minute}: {how:?}"),
        }
        ghost = ghost.max(panel.worst_ghost());
        if let 420 | 500 | 1060 | 1380 = minute {
            save(&format!("panel-{minute}"), &panel.picture());
        }
        // For wokwi.py to compare with.
        if let 500 | 505 | 510 = minute {
            save_dots(&format!("{minute}"), wanted.bytes());
        }
        shown = Some(minute);
        minute = home::next(minute);
    }
    println!(
        "{full} full refreshes and {quick} quick ones; the worst ghost was {:.0}%",
        ghost * 100.0
    );
    // About one an hour by day.
    assert!((25..50).contains(&full), "{full} full refreshes");
    assert!(ghost < 0.1);
}

#[test]
fn only_the_time_changes_in_most_minutes() {
    let (before, wanted) = (page(660), page(665));
    let mut planner = Planner::new(PANEL);
    planner.next(0, &before, &before);
    let Refresh::Part(area) = planner.next(300, &before, &wanted) else {
        panic!("a quick refresh");
    };
    assert!(area.y < 80 && area.height < 30 && area.width < 100, "{area:?}");
}

/// A wire from a panel that's never ready.
struct Unplugged;
impl ErrorType for Unplugged {
    type Error = std::convert::Infallible;
}
impl InputPin for Unplugged {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(false)
    }
    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

#[test]
fn a_panel_that_isnt_there_is_an_error() {
    let panel = Panel::new();
    let Uc8179 {
        spi,
        select,
        data,
        reset,
        delay,
        ..
    } = driver(&panel);
    let mut driver = Uc8179 {
        spi,
        select,
        data,
        reset,
        ready: Unplugged,
        delay,
    };
    let sheet = page(0);
    assert_eq!(driver.refresh(Refresh::Full, &sheet, &sheet), Err(Error::Stuck));
}

/// Not a check: it draws the README's animation in `target/film`, ten pictures a second, of a day in twelve refreshes.
#[test]
#[ignore = "it's for the README's animation"]
fn film() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("../film");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let panel = Panel::new();
    let mut frames = 0;
    let mut planner = Planner::new(PANEL);
    let day = [500, 505, 540, 570, 630, 750, 810, 945, 1050, 1060, 1100, 1140];
    let mut shown = 420;
    // The first day isn't in it, so that it starts with what it ends with.
    for (minute, is_filmed) in day.map(|m| (m, false)).into_iter().chain(day.map(|m| (m + DAY, true))) {
        let (before, wanted) = (page(shown), page(minute));
        let how = planner.next(minute * 60, &before, &wanted);
        driver(&panel).refresh(how, &before, &wanted).unwrap();
        println!("{}:{:02} {how:?}", minute / 60 % 24, minute % 60);
        shown = minute;
        let moving = panel.film(100_000);
        for picture in moving.into_iter().chain((0..8).map(|_| panel.picture())) {
            if is_filmed {
                save(&format!("../film/{frames:04}"), &picture);
                frames += 1;
            }
        }
    }
}
