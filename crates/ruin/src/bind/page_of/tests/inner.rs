//! A list that's in an item of another: what's typed and pressed there, whatever the program does to either list meanwhile.

use ruin_macros::{Bind, calls};

use super::{VIEW, press, retype};
use crate::bind::PageOf;
use crate::document::Document;

#[derive(Bind, Clone, Debug, PartialEq)]
struct Thing {
    name: String,
    count: i32,
    note: Option<String>,
    worth: Option<f32>,
    grade: Option<char>,
}

#[derive(Bind, Clone)]
struct Hero {
    name: String,
    bag: Vec<Thing>,
}

#[derive(Bind)]
struct Party {
    heroes: Vec<Hero>,
    hit: String,
}

#[calls]
impl Party {
    fn hit(&mut self, thing: Thing, row: usize) {
        self.hit = format!("{} {} {row}", thing.name, thing.count);
    }
    fn hit_name(&mut self, name: String) {
        self.hit = name;
    }
}

fn thing(name: &str, count: i32) -> Thing {
    Thing {
        name: name.into(),
        count,
        note: None,
        worth: None,
        grade: None,
    }
}

/// Ada has an axe, a bow and a cup, and Bo a drum.
fn party() -> Party {
    let hero = |name: &str, bag: &[Thing]| Hero {
        name: name.into(),
        bag: bag.to_vec(),
    };
    Party {
        heroes: vec![
            hero("Ada", &[thing("Axe", 1), thing("Bow", 2), thing("Cup", 3)]),
            hero("Bo", &[thing("Drum", 4)]),
        ],
        hit: String::new(),
    }
}

fn counts(party: &Party) -> String {
    let bag = |h: &Hero| -> Vec<_> { h.bag.iter().map(|t| format!("{}{}", t.name, t.count)).collect() };
    party.heroes.iter().flat_map(bag).collect::<Vec<_>>().join(" ")
}

/// Does `act` to the page as drawn after the program has done `change`, and gives the party then.
fn late(keyed: bool, change: fn(&mut Party), act: fn(&mut Document)) -> Party {
    let (hero, item) = if keyed {
        (" key h.name", " key i.name")
    } else {
        ("", "")
    };
    let mut doc = Document::from_html(
        "party.html",
        &format!(
            r#"{{{{for h in heroes{hero}}}}}<div>{{{{for i, row in h.bag{item}}}}}<input id="n{{{{i.name}}}}" value="{{{{i.count}}}}"><button
            id="b{{{{i.name}}}}" on:activated="{{{{hit(i, row)}}}}">Hit</button><button id="t{{{{i.name}}}}"
            on:activated="{{{{hit_name(i.name)}}}}">Name</button>{{{{/for}}}}</div>{{{{/for}}}}"#
        ),
    );
    doc.set_event_log(true);
    let mut party = party();
    let mut page = PageOf::new(&mut doc, &party);
    doc.update(VIEW);
    change(&mut party);
    act(&mut doc);
    page.take_events(&doc, &mut party);
    assert_eq!(page.take_problems(), Vec::<String>::new());
    page.flush(&mut doc, &party);
    party
}

#[test]
fn whats_typed_in_an_inner_list_goes_to_the_item_it_was_typed_in() {
    let type_7 = |doc: &mut Document| retype(doc, "nAxe", "7");
    for keyed in [true, false] {
        let after = |change| counts(&late(keyed, change, type_7));
        assert_eq!(after(|_| ()), "Axe7 Bow2 Cup3 Drum4");
        assert_eq!(after(|p| p.heroes[0].bag.reverse()), "Cup3 Bow2 Axe7 Drum4");
        assert_eq!(after(|p| p.heroes.reverse()), "Drum4 Axe7 Bow2 Cup3");
        let both = |p: &mut Party| {
            p.heroes.reverse();
            p.heroes[1].bag.rotate_left(1);
        };
        // Only a key finds a hero who moved and isn't as they were.
        let is = if keyed {
            "Drum4 Bow2 Cup3 Axe7"
        } else {
            "Drum4 Bow2 Cup3 Axe1"
        };
        assert_eq!(after(both), is);
        // One that's gone takes nothing with it.
        assert_eq!(after(|p| _ = p.heroes[0].bag.remove(0)), "Bow2 Cup3 Drum4");
        assert_eq!(after(|p| p.heroes[0].bag.clear()), "Drum4");
        assert_eq!(after(|p| _ = p.heroes.remove(0)), "Drum4");
    }
}

#[test]
fn a_press_in_an_inner_list_is_of_the_item_that_was_drawn() {
    let hit = |doc: &mut Document| {
        let button = doc.element_by_id("bAxe").unwrap();
        press(doc, button);
    };
    for keyed in [true, false] {
        let after = |change| late(keyed, change, hit).hit;
        assert_eq!(after(|_| ()), "Axe 1 0");
        assert_eq!(after(|p| p.heroes[0].bag.reverse()), "Axe 1 2");
        assert_eq!(after(|p| p.heroes.reverse()), "Axe 1 0");
        assert_eq!(after(|p| _ = p.heroes[0].bag.remove(0)), "");
        assert_eq!(after(|p| p.heroes[0].bag.clear()), "");
        // A plain value is what it was.
        let name = |doc: &mut Document| {
            let button = doc.element_by_id("tAxe").unwrap();
            press(doc, button);
        };
        assert_eq!(late(keyed, |p| p.heroes[0].bag.clear(), name).hit, "Axe");
    }
}

/// A list of lists, with no record between them.
#[test]
fn whats_typed_in_a_list_of_lists_goes_to_its_place() {
    #[derive(Bind)]
    struct Board {
        rows: Vec<Vec<i32>>,
    }
    let after = |change: fn(&mut Board)| {
        let mut board = Board {
            rows: vec![vec![1, 2], vec![3, 4]],
        };
        let mut doc = Document::from_html(
            "board.html",
            r#"{{for row, y in rows}}{{for cell, x in row}}<input id="c{{y}}{{x}}" value="{{cell}}">{{/for}}{{/for}}"#,
        );
        doc.set_event_log(true);
        let mut page = PageOf::new(&mut doc, &board);
        doc.update(VIEW);
        change(&mut board);
        retype(&mut doc, "c01", "20");
        page.take_events(&doc, &mut board);
        assert_eq!(page.take_problems(), Vec::<String>::new());
        board.rows
    };
    assert_eq!(after(|b| b.rows.reverse()), [[3, 4], [1, 20]]);
    assert_eq!(after(|b| b.rows[0].reverse()), [[20, 1], [3, 4]]);
}

/// Both are of the item they were typed in, though after the first it looks less like what was drawn.
#[test]
fn two_fields_of_an_item_that_moved_are_both_written() {
    for inner in [true, false] {
        let fields = r#"<input id="n{{i.name}}" value="{{i.name}}"><input id="c{{i.name}}" value="{{i.count}}">"#;
        let list = if inner {
            "{{for h in heroes}}{{for i in h.bag}}"
        } else {
            "{{for i in heroes[0].bag}}"
        };
        let end = if inner { "{{/for}}{{/for}}" } else { "{{/for}}" };
        let mut party = party();
        let mut doc = Document::from_html("party.html", &format!("{list}{fields}{end}"));
        doc.set_event_log(true);
        let mut page = PageOf::new(&mut doc, &party);
        doc.update(VIEW);
        party.heroes[0].bag.reverse();
        retype(&mut doc, "nAxe", "Saw");
        retype(&mut doc, "cAxe", "7");
        page.take_events(&doc, &mut party);
        assert_eq!(page.take_problems(), Vec::<String>::new());
        assert_eq!(counts(&party), "Cup3 Bow2 Saw7 Drum4", "{inner}");
    }
}

/// An `Option` that has none is made of what's typed, where the field's type can be.
#[test]
fn whats_nothing_yet_can_be_typed_in() {
    let mut party = party();
    let mut doc = Document::from_html(
        "party.html",
        r#"{{for i in heroes[0].bag}}<input id="o{{i.name}}" value="{{i.note}}"><input id="w{{i.name}}" type="number" value="{{i.worth}}"><input id="g{{i.name}}" value="{{i.grade}}">{{/for}}"#,
    );
    doc.set_event_log(true);
    let mut page = PageOf::new(&mut doc, &party);
    let mut enter = |party: &mut Party, id: &str, text: &str| {
        doc.update(VIEW);
        retype(&mut doc, id, text);
        page.take_events(&doc, party);
        page.flush(&mut doc, party);
        assert_eq!(page.take_problems(), Vec::<String>::new());
    };
    enter(&mut party, "oAxe", "sharp");
    enter(&mut party, "wAxe", "2.5");
    enter(&mut party, "gAxe", "B");
    let axe = &party.heroes[0].bag[0];
    assert_eq!(
        (axe.note.as_deref(), axe.worth, axe.grade),
        (Some("sharp"), Some(2.5), Some('B'))
    );
    // Two letters aren't one, so it keeps what it had.
    doc.update(VIEW);
    retype(&mut doc, "gAxe", "BC");
    page.take_events(&doc, &mut party);
    page.flush(&mut doc, &party);
    assert_eq!(page.take_problems(), ["cannot write `heroes[0].bag[0].grade`"]);
    assert_eq!(party.heroes[0].bag[0].grade, Some('B'));
}

#[derive(Bind)]
struct Solo {
    hero: Hero,
    hit: String,
}

#[calls]
impl Solo {
    fn hit(&mut self, thing: Thing) {
        self.hit = thing.name;
    }
}

#[test]
fn one_place_of_an_inner_list_is_the_item_that_was_shown_there() {
    let late = |change: fn(&mut Vec<Thing>)| {
        let html = r#"<input id="n" value="{{hero.bag[0].count}}"><button id="b" on:activated="{{hit(hero.bag[0])}}">Hit</button>"#;
        let mut doc = Document::from_html("solo.html", html);
        doc.set_event_log(true);
        let mut solo = Solo {
            hero: party().heroes.remove(0),
            hit: String::new(),
        };
        let mut page = PageOf::new(&mut doc, &solo);
        doc.update(VIEW);
        change(&mut solo.hero.bag);
        let button = doc.element_by_id("b").unwrap();
        press(&mut doc, button);
        retype(&mut doc, "n", "8");
        page.take_events(&doc, &mut solo);
        assert_eq!(page.take_problems(), Vec::<String>::new());
        let bag = solo.hero.bag.iter().map(|t| format!("{}{}", t.name, t.count));
        format!("{} {}", bag.collect::<Vec<_>>().join(" "), solo.hit)
    };
    assert_eq!(late(|_| ()), "Axe8 Bow2 Cup3 Axe");
    assert_eq!(late(|bag| bag.reverse()), "Cup3 Bow2 Axe8 Axe");
    assert_eq!(late(|bag| _ = bag.remove(0)), "Bow2 Cup3 ");
    assert_eq!(late(Vec::clear), " ");
}
