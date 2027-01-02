//! The sample as a player has it: its own files, in a page without a window. Each step also fails when Ruin has
//! something to say of the page.

mod common;

use common::Player;
use ruin::Role;
use ruin_rune::game::Game;

/// A player whose harbour is open already.
fn ada() -> Player {
    let mut p = Player::new();
    p.type_text("Ada\n");
    p
}

/// [`ada`], with what one trip found in the store.
fn ada_with_finds() -> Player {
    let mut p = ada();
    p.click("Send out");
    p.click("Marguerite 8 m, 14 left, 1 h");
    p.wait(30.0);
    p
}

#[test]
fn a_harbour_needs_a_name() {
    let mut p = Player::new();
    p.type_text("\n");
    assert!(p.has("It needs a name"), "{}", p.page.snapshot());
    // The field has had the focus from the start.
    p.type_text("Ada");
    p.click("Take the keys");
    assert!(p.has("Your boats"), "{}", p.page.snapshot());
    p.click("Settings");
    p.click("Back to the title");
    p.click("Back to Ada’s harbour");
}

#[test]
fn a_boat_goes_out_and_what_it_brings_is_sold() {
    let mut p = ada();
    p.click("Marguerite 8 m, 14 left");
    assert!(
        p.has("A tea clipper"),
        "a wreck tells its story:\n{}",
        p.page.snapshot()
    );
    p.click("Send out");
    p.click("Halcyon 22 m, 12 left, 2 h");
    assert!(
        p.has("Halcyon is 22 m down, and the divers of Tern go to 15 m"),
        "{}",
        p.page.snapshot()
    );
    p.click("Marguerite 8 m, 14 left, 1 h");
    p.wait(2.0);
    assert!(p.has("Sailing to Marguerite"), "{}", p.page.snapshot());
    p.wait(28.0);
    assert!(!p.has("Halcyon is"), "what was said is gone: {}", p.page.snapshot());
    p.click("Store 2");
    p.click("Sell for 35");
    // The money counts up to it.
    assert!(!p.has("275 crowns"), "{}", p.page.snapshot());
    p.wait(1.0);
    assert!(
        p.has("Sold for 35 crowns") && p.has("275 crowns"),
        "{}",
        p.page.snapshot()
    );
    p.click("Sell these for 29 crowns");
    assert!(p.has("There's nothing here yet"), "{}", p.page.snapshot());
    p.click("Logbook");
    assert!(p.has("Sold a brass porthole for 35 crowns."), "{}", p.page.snapshot());
}

#[test]
fn the_store_is_searched_and_filtered() {
    let mut p = ada_with_finds();
    p.click("Store 2");
    let search = p.page.get(Role::SearchInput, "Search");
    p.page.click(search);
    p.type_text("PORT");
    assert!(
        p.has("1 of 2") && p.has("Brass porthole") && !p.has("Bronze cleat"),
        "{}",
        p.page.snapshot()
    );
    p.type_text("x");
    assert!(p.has("Nothing like that"), "{}", p.page.snapshot());
    p.click("show everything");
    assert!(p.has("2 of 2"), "{}", p.page.snapshot());
    assert_eq!(p.page.document().value(search), Some(""));
    p.click("Curios");
    assert!(p.has("0 of 2"), "{}", p.page.snapshot());
}

#[test]
fn a_boat_is_bought_and_another_gets_a_new_name() {
    let mut p = ada();
    p.click("Boatyard");
    p.click("Buy a skiff");
    p.type_text("Tern\n");
    assert!(p.has("There's a Tern in the harbour already"), "{}", p.page.snapshot());
    for _ in 0..4 {
        p.page.press("Backspace");
    }
    p.type_text("Gannet\n");
    assert!(
        p.has("Gannet is in the harbour") && p.has("60 crowns"),
        "{}",
        p.page.snapshot()
    );

    let name = p.page.get_by_label("Name of Tern");
    p.page.click(name);
    p.page.press("End");
    p.type_text(" II");
    // The game's clock goes on, and what's typed stays.
    p.wait(1.0);
    p.click("Paint it");
    p.page.click(name);
    p.page.press("End");
    p.type_text("x");
    assert_eq!(p.page.document().value(name), Some("Tern IIx"));
    p.page.press("Escape");
    p.follow();
    assert_eq!(p.page.document().value(name), Some("Tern II"));
    p.page.press_with("1", ruin::Modifiers::ALT);
    p.follow();
    assert!(
        p.has("Your boats") && p.has("Tern II") && p.has("Gannet"),
        "{}",
        p.page.snapshot()
    );
}

#[test]
fn a_tip_is_there_while_the_pointer_is() {
    let mut p = ada();
    p.click("Boatyard");
    let tips = |p: &Player| -> Vec<_> {
        let tree = p.page.document().tree();
        let all = tree.descendants(tree.root());
        all.filter(|&n| p.page.document().attr(n, "role") == Some("tooltip"))
            .collect()
    };
    assert!(tips(&p).is_empty());
    let item = p.page.get_by_text("14 knots");
    let speed = p.page.document().tree().node(item).first_child().unwrap();
    p.page.hover(speed);
    p.follow();
    let doc = p.page.document();
    let [tip] = tips(&p)[..] else {
        panic!("{}", p.page.snapshot())
    };
    assert_eq!(doc.attr(speed, "aria-describedby"), doc.attr(tip, "id"));
    assert!(p.has("How soon she's at a wreck"), "{}", p.page.snapshot());
    let (at, below) = (doc.element_rect(tip).unwrap(), doc.element_rect(speed).unwrap());
    // Its own style then moves it up by its height.
    assert_eq!((at.x, at.y), (below.x, below.y - 6.0));
    let heading = p.page.get(Role::Heading, "Low Tide");
    p.page.hover(heading);
    p.follow();
    assert!(tips(&p).is_empty());
}

#[test]
fn what_is_said_goes_by_itself() {
    let mut p = ada();
    p.click("Send out");
    for _ in 0..2 {
        p.click("Halcyon 22 m, 12 left, 2 h");
    }
    let said = |p: &Player| p.page.snapshot().matches("Halcyon is 22 m down").count();
    assert_eq!(said(&p), 2, "{}", p.page.snapshot());
    p.wait(4.2);
    assert_eq!(said(&p), 0, "{}", p.page.snapshot());
}

#[test]
fn time_stops_and_goes_as_fast_as_the_settings_say() {
    let mut p = ada();
    p.click("Pause");
    p.wait(1.0);
    assert!(p.has("Day 1, 07:00"), "{}", p.page.snapshot());
    p.click("Resume");
    p.click("Settings");
    let speed = p.page.get(Role::Slider, "How fast time goes 1.0×");
    p.page.focus(speed);
    p.page.press("End");
    p.follow();
    assert_eq!(p.game.borrow_ref::<Game>().unwrap().speed, 8.0);
    p.page.press("Escape");
    p.follow();
    p.wait(10.1);
    assert!(p.has("Day 1, 15:0"), "{}", p.page.snapshot());
}

#[test]
fn the_log_is_kept_in_a_file_while_the_boats_sail() {
    let mut p = ada();
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("log");
    std::fs::create_dir_all(&folder).unwrap();
    p.game.borrow_mut::<Game>().unwrap().folder = folder.clone();
    p.click("Send out");
    p.click("Marguerite 8 m, 14 left, 1 h");
    p.click("Logbook");
    p.click("Keep a copy");
    for _ in 0..100 {
        if p.has("It's all in logbook.txt") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        p.wait(0.1);
    }
    assert!(p.has("It's all in logbook.txt"), "{}", p.page.snapshot());
    let kept = std::fs::read_to_string(folder.join("logbook.txt")).unwrap();
    assert!(
        kept.starts_with("Day 1, 07:00  Ada took over the harbour") && kept.ends_with("Tern left for Marguerite.\n"),
        "{kept}"
    );
    // A folder that isn't there.
    p.game.borrow_mut::<Game>().unwrap().folder = folder.join("none");
    p.click("Keep a copy");
    std::thread::sleep(std::time::Duration::from_millis(200));
    p.wait(0.1);
    assert!(p.has("The log couldn't be kept"), "{}", p.page.snapshot());
}

/// As `ruin fmt ui` does it.
#[test]
fn the_files_are_laid_out() {
    for file in std::fs::read_dir("ui").unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|e| e == "rnx") {
            let text = std::fs::read_to_string(&path).unwrap();
            let new = ruin::rnx::format(&path.display().to_string(), &text, ruin::rnx::WIDTH);
            assert!(
                new == Ok(text),
                "run `ruin fmt ui`: {} isn't as it lays it out",
                path.display()
            );
        }
    }
}
