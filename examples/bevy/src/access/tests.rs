//! A page as Bevy's entities for a screen reader, in an app without a window system.

use bevy::a11y::{AccessibilityNode, AccessibilityRequested, ActionRequest};
use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use crate::input::tests::{Game, game};
use crate::{EventKind, RuinAccessNode, RuinEvent, RuinPage, RuinPlugin};

const PAGE: &str = "<title>Shop</title><style>body { margin: 0 } button { display: block; width: 100px; height: 40px }</style>\
     <h1>Swords</h1><button id='buy'>Buy</button><input id='name' aria-label='Name'>\
     <ul id='list'><li id='one'>One</li><li>Two</li></ul><p id='said' role='status'>Ready</p>";

fn read(scale: f32) -> Game {
    let mut game = game(scale, RuinPlugin::default(), RuinPage::from_html("shop.html", PAGE));
    let world = game.app.world_mut();
    world.init_resource::<InputFocus>();
    let requested = AccessibilityRequested::default();
    world.insert_resource(requested.clone());
    game.app.update();
    assert!(written(&mut game).is_empty(), "nothing is made before a reader asks");
    requested.set(true);
    game.app.update();
    game
}

/// The nodes Bevy gives a reader, those in one further in, in order: its roots are the entities whose parent has no node.
fn written(game: &mut Game) -> String {
    fn write(world: &World, entity: Entity, depth: usize, out: &mut String) {
        let node = world.get::<AccessibilityNode>(entity).expect("a node");
        let name = node.label().or(node.value()).unwrap_or("");
        let line = format!("{}{:?} {name}", "  ".repeat(depth), node.role());
        *out += line.trim_end();
        out.push('\n');
        for &child in world.get::<Children>(entity).into_iter().flatten() {
            write(world, child, depth + 1, out);
        }
    }
    let world = game.app.world_mut();
    let roots: Vec<Entity> = world
        .query_filtered::<(Entity, Option<&ChildOf>), With<AccessibilityNode>>()
        .iter(world)
        .filter(|(_, up)| up.is_none_or(|up| world.get::<AccessibilityNode>(up.parent()).is_none()))
        .map(|(e, _)| e)
        .collect();
    let mut out = String::new();
    for root in roots {
        write(world, root, 0, &mut out);
    }
    out
}

fn entity(game: &mut Game, id: &str) -> Entity {
    let page = game.page;
    let world = game.app.world_mut();
    let mut ruin = world.get_mut::<RuinPage>(page).expect("the page");
    let node = ruin.doc_mut().and_then(|d| d.element_by_id(id)).expect("an element");
    let mut nodes = world.query::<(Entity, &RuinAccessNode)>();
    let found = nodes.iter(world).find(|(_, n)| **n == RuinAccessNode { page, node });
    found.expect("its entity").0
}

fn page(game: &mut Game) -> Mut<'_, RuinPage> {
    let page = game.page;
    game.app.world_mut().get_mut::<RuinPage>(page).expect("the page")
}

fn ask(game: &mut Game, id: &str, action: accesskit::Action) {
    let target = entity(game, id);
    game.app
        .world_mut()
        .write_message(ActionRequest(accesskit::ActionRequest {
            action,
            target_tree: accesskit::TreeId::ROOT,
            target_node: accesskit::NodeId(target.to_bits()),
            data: None,
        }));
    game.app.update();
}

const WHOLE: &str = "\
Document Shop
  Heading Swords
    Label Swords
  Button Buy
  TextInput Name
    TextRun
  List
    ListItem
      Label One
    ListItem
      Label Two
  Status
    Label Ready
";

#[test]
fn a_page_is_entities_that_follow_it() {
    let mut game = read(1.0);
    assert_eq!(written(&mut game), WHOLE);
    let (buy, said) = (entity(&mut game, "buy"), entity(&mut game, "said"));

    page(&mut game).set_text("buy", "Sell");
    page(&mut game).set_attr("one", "hidden", Some(""));
    game.app.update();
    let now = WHOLE
        .replace("Buy", "Sell")
        .replace("    ListItem\n      Label One\n", "");
    assert_eq!(written(&mut game), now);
    assert_eq!((entity(&mut game, "buy"), entity(&mut game, "said")), (buy, said));

    // It comes back in its place.
    page(&mut game).set_attr("one", "hidden", None);
    page(&mut game).set_text("buy", "Buy");
    game.app.update();
    assert_eq!(written(&mut game), WHOLE);

    page(&mut game).visible = false;
    game.app.update();
    assert_eq!(written(&mut game), "", "a hidden page isn't read");
    page(&mut game).visible = true;
    game.app.update();
    assert_eq!(written(&mut game), WHOLE);
    let shop = game.page;
    game.app.world_mut().despawn(shop);
    game.app.update();
    assert_eq!(written(&mut game), "", "nor one that's gone");
}

#[test]
fn what_a_reader_asks_for_is_input() {
    let mut game = read(2.0);
    ask(&mut game, "buy", accesskit::Action::Click);
    let events = game.app.world().resource::<Messages<RuinEvent>>();
    let mut cursor = events.get_cursor();
    assert!(
        cursor
            .read(events)
            .any(|e| e.kind == EventKind::Activated && e.is("buy"))
    );

    ask(&mut game, "name", accesskit::Action::Focus);
    let name = entity(&mut game, "name");
    assert_eq!(game.app.world().resource::<InputFocus>().get(), Some(name));
    page(&mut game)
        .doc_mut()
        .expect("its document")
        .focus(ruin::User::FIRST, None, ruin::FocusFrom::Pointer);
    game.app.update();
    assert_eq!(game.app.world().resource::<InputFocus>().get(), None);

    // The page's pixels are the window's by the root's transform.
    let world = game.app.world_mut();
    let mut nodes = world.query::<&AccessibilityNode>();
    let root = nodes.iter(world).find(|n| n.role() == accesskit::Role::Document);
    let to_window = *root.expect("the page").transform().expect("a transform");
    assert_eq!(
        to_window * accesskit::Point::new(10.0, 5.0),
        accesskit::Point::new(20.0, 10.0)
    );
}

#[test]
fn a_reader_follows_a_fields_caret() {
    let mut game = read(1.0);
    // The field's own runs, by their text, and the user's selection as places in them.
    let text = |game: &mut Game| {
        let field = entity(game, "name");
        let world = game.app.world();
        let runs: Vec<Entity> = world.get::<Children>(field).expect("its runs").iter().collect();
        let place = |p: &accesskit::TextPosition| {
            let run = runs
                .iter()
                .position(|e| e.to_bits() == p.node.0)
                .expect("a run of its own");
            (run, p.character_index)
        };
        let node = |e| world.get::<AccessibilityNode>(e).expect("a node");
        let selection = node(field)
            .text_selection()
            .map(|s| (place(&s.anchor), place(&s.focus)));
        let said: Vec<String> = runs
            .iter()
            .map(|&r| node(r).value().expect("text").to_owned())
            .collect();
        (said, selection, runs)
    };
    let (said, selection, first) = text(&mut game);
    assert_eq!(
        (said, selection),
        (vec![String::new()], None),
        "an empty field has an empty run"
    );

    let long = "word ".repeat(50);
    let write = |game: &mut Game, text: &str| {
        let mut page = page(game);
        let doc = page.doc_mut().expect("its document");
        let name = doc.element_by_id("name").expect("the field");
        assert!(doc.set_value(name, text).changed());
    };
    write(&mut game, &long);
    game.app.update();
    let (said, _, runs) = text(&mut game);
    assert_eq!(said.concat(), long);
    assert_eq!((runs.len(), runs[0]), (2, first[0]));

    // A reader selects from the first run to the second.
    let place = |run: usize, character_index| accesskit::TextPosition {
        node: accesskit::NodeId(runs[run].to_bits()),
        character_index,
    };
    let target = entity(&mut game, "name");
    let to = accesskit::TextSelection {
        anchor: place(0, 5),
        focus: place(1, 10),
    };
    game.app
        .world_mut()
        .write_message(ActionRequest(accesskit::ActionRequest {
            action: accesskit::Action::SetTextSelection,
            target_tree: accesskit::TreeId::ROOT,
            target_node: accesskit::NodeId(target.to_bits()),
            data: Some(accesskit::ActionData::SetTextSelection(to)),
        }));
    game.app.update();
    assert_eq!(text(&mut game).1, Some(((0, 5), (1, 10))));

    write(&mut game, "Ann");
    game.app.update();
    let (said, _, now) = text(&mut game);
    assert_eq!((said, now), (vec!["Ann".to_owned()], first));
    assert!(
        game.app.world().get_entity(runs[1]).is_err(),
        "a run that's not needed goes"
    );
}
