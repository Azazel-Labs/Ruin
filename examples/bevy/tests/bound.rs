//! A component that is what its page shows and calls.

use bevy::prelude::*;
use bevy_ruin::bind::{Bind, calls};
use bevy_ruin::ruin::document::{Input, Key};
use bevy_ruin::{RuinPage, RuinPageOf, RuinPanel, RuinPlugin, RuinSpoken, User};

#[derive(Component, Bind)]
struct Shop {
    gold: i32,
    items: Vec<Item>,
}

#[derive(Bind)]
struct Item {
    name: String,
    price: i32,
}

#[calls]
impl Shop {
    fn buy(&mut self, row: usize) {
        self.gold -= self.items.remove(row).price;
    }
}

/// How often the game's systems saw the shop change.
#[derive(Resource, Default)]
struct Changes(usize);

const PAGE: &str = "<body><p id='gold'>{{gold}} gold</p>\
    <p id='items'>{{for item, row in items}}<span>{{item.name}} <button on:activated='{{buy(row)}}'>Buy</button></span>{{/for}}</p></body>";

#[test]
fn a_component_is_what_its_page_shows_and_calls() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        RuinPlugin::default(),
        RuinPageOf::<Shop>::new(),
    ));
    app.init_resource::<Changes>();
    app.add_systems(Update, |shops: Query<(), Changed<Shop>>, mut seen: ResMut<Changes>| {
        seen.0 += shops.iter().count();
    });
    let items = [("Lamp", 12), ("Rope", 3)].map(|(name, price)| Item {
        name: name.into(),
        price,
    });
    // On a panel, a page is laid out without a camera.
    let page = app
        .world_mut()
        .spawn((
            RuinPage::from_html("shop.html", PAGE),
            RuinPanel::default(),
            Shop {
                gold: 25,
                items: items.into(),
            },
        ))
        .id();
    app.update();
    assert_eq!(text(&mut app, page), "25 gold Lamp Buy Rope Buy", "in its first frame");

    app.world_mut().get_mut::<Shop>(page).unwrap().gold = 20;
    app.update();
    assert_eq!(text(&mut app, page), "20 gold Lamp Buy Rope Buy");

    // Nothing changes while nothing happens.
    app.update();
    let before = app.world().resource::<Changes>().0;
    app.update();
    app.update();
    assert_eq!(app.world().resource::<Changes>().0, before);

    let mut there = app.world_mut().get_mut::<RuinPage>(page).unwrap();
    let doc = there.doc_mut().unwrap();
    for key in [Key::Tab, Key::Enter] {
        for down in [true, false] {
            doc.input(
                User::FIRST,
                Input::Nav {
                    key,
                    down,
                    shift: false,
                },
            );
        }
    }
    app.update();
    assert_eq!(app.world().get::<Shop>(page).unwrap().gold, 8);
    assert_eq!(text(&mut app, page), "8 gold Rope Buy");
    assert_eq!(app.world().resource::<Changes>().0, before + 1);
}

/// A page read aloud says its title, then what the focus comes to, and nothing in between.
#[test]
fn a_page_is_read_aloud() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), RuinPlugin::default()));
    let html = "<title>Pause</title><button>Resume</button>";
    let mut ruin = RuinPage::from_html("pause.html", html);
    ruin.read_aloud = true;
    let page = app.world_mut().spawn((ruin, RuinPanel::default())).id();
    let said = |app: &mut App| {
        app.update();
        let mut messages = app.world_mut().resource_mut::<Messages<RuinSpoken>>();
        let lines: Vec<_> = messages
            .drain()
            .map(|m| (m.page, m.said.text, m.said.interrupts))
            .collect();
        lines
    };
    assert_eq!(said(&mut app), [(page, "Pause".into(), true)]);
    assert_eq!(said(&mut app), []);

    let mut there = app.world_mut().get_mut::<RuinPage>(page).unwrap();
    let tab = Input::Nav {
        key: Key::Tab,
        down: true,
        shift: false,
    };
    there.doc_mut().unwrap().input(User::FIRST, tab);
    assert_eq!(said(&mut app), [(page, "Resume, button".into(), true)]);
}

fn text(app: &mut App, page: Entity) -> String {
    let mut page = app.world_mut().get_mut::<RuinPage>(page).unwrap();
    let tree = page.doc_mut().unwrap().tree();
    let texts = tree.descendants(tree.root()).filter_map(|n| tree.get(n)?.text());
    texts.flat_map(str::split_whitespace).collect::<Vec<_>>().join(" ")
}
