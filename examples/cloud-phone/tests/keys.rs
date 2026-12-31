//! The till worked by its keys alone.

use market_stall::{Screen, Stall};
use ruin::NodeId;
use ruin::dom::NodeKind;

fn text(stall: &Stall, id: &str) -> String {
    fn of(stall: &Stall, node: NodeId) -> String {
        let tree = stall.doc.tree();
        match &tree.node(node).kind {
            NodeKind::Text(text) => text.to_string(),
            _ => tree.children(node).map(|n| of(stall, n)).collect(),
        }
    }
    of(stall, stall.doc.element_by_id(id).unwrap())
}

fn press(stall: &mut Stall, keys: &str) {
    for key in keys.split(' ') {
        assert!(stall.key(key), "{key} isn't taken");
        stall.update(240.0, 320.0);
    }
}

fn open() -> Stall {
    let mut stall = Stall::new();
    stall.update(240.0, 320.0);
    stall
}

#[test]
fn a_sale() {
    let mut stall = open();
    press(&mut stall, "3 3 6");
    assert_eq!((stall.total(), text(&stall, "total")), (150, "150".into()));
    assert_eq!(text(&stall, "said"), "Fish \u{d7} 1");
    assert_eq!(text(&stall, "good-3"), "3302", "its key, its price and how many");
    press(&mut stall, "0 1 0 0");
    assert_eq!(text(&stall, "left"), "Still short");
    // It isn't sold for less.
    press(&mut stall, "Enter");
    assert_eq!(stall.screen(), Screen::Pay);
    press(&mut stall, "* * * 2 0 0");
    assert_eq!(
        (text(&stall, "left"), text(&stall, "change")),
        ("Change".into(), "50".into())
    );
    press(&mut stall, "Enter");
    assert_eq!((stall.screen(), stall.total()), (Screen::Shop, 0));
    assert_eq!(text(&stall, "today"), "1 sale today: 150");
}

#[test]
fn arrows_go_where_the_keys_are() {
    let mut stall = open();
    press(&mut stall, "ArrowRight ArrowDown");
    assert_eq!(text(&stall, "said"), "Egg");
    press(&mut stall, "ArrowDown ArrowLeft Enter");
    assert_eq!(text(&stall, "said"), "Bread \u{d7} 1");
    // There's nothing past the edge.
    press(&mut stall, "ArrowLeft ArrowDown");
    assert_eq!(text(&stall, "said"), "Bread \u{d7} 1");
}

#[test]
fn the_bill_changes_line_by_line() {
    let mut stall = open();
    press(&mut stall, "1 2 2 3 #");
    assert_eq!(stall.screen(), Screen::Bill);
    press(&mut stall, "ArrowDown *");
    assert_eq!(text(&stall, "line-2"), "Onions1 \u{d7} 1515");
    // The last of them goes, and the focus goes on to the next line.
    press(&mut stall, "* Enter");
    assert_eq!(text(&stall, "line-3"), "Mango2 \u{d7} 3060");
    press(&mut stall, "* * *");
    assert_eq!(stall.total(), 0);
    assert!(stall.back());
    assert!(!stall.back());
}

#[test]
fn other_keys_are_the_phones() {
    let mut stall = open();
    for key in ["Call", "a", "10", "", "F5"] {
        assert!(!stall.key(key), "{key}");
    }
    press(&mut stall, "0");
    assert_eq!(text(&stall, "said"), "Nothing to pay");
}
