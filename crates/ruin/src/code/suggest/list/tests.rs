//! Most are VS Code's own, from `completionModel.test.ts`.

use super::*;
use crate::code::{Place, SuggestionKind};

/// Something that replaces so many of the four letters before the cursor.
fn item(label: &str, replaced: usize) -> Item {
    made(Suggestion::new(label, SuggestionKind::Property), replaced)
}

fn made(suggestion: Suggestion, replaced: usize) -> Item {
    let asked = Asked {
        line: 0,
        text: "1234".into(),
        at: 4,
        word: 4 - replaced..4,
    };
    Item::new(suggestion, Source::App, &asked).unwrap()
}

fn list(items: Vec<Item>, before: &str) -> List {
    List::new(items, 4, before, 0)
}

fn labels(list: &List) -> Vec<&str> {
    let rows = (0..list.len()).filter_map(|row| list.get(row));
    rows.map(|item| item.suggestion.label.as_str()).collect()
}

#[test]
fn leaves_out_what_doesnt_fit() {
    let mut narrow = list(
        ["console", "co_new", "bar", "car", "foo"].map(|l| item(l, 0)).into(),
        "",
    );
    assert_eq!(narrow.len(), 5);
    narrow.set_line("c", 1);
    assert_eq!(narrow.len(), 3);
    narrow.set_line("cn", 2);
    assert_eq!(narrow.len(), 2);
    narrow.set_line("", 0);
    assert_eq!(narrow.len(), 5);

    let snippets = [
        "foobar1", "foobar2", "foobar3", "foobar4", "foobar5", "foofoo1",
    ];
    assert_eq!(list(snippets.map(|l| item(l, 1)).into(), "f").len(), 6);
}

#[test]
fn has_the_best_first() {
    let words = ["result", "replyToUser", "randomLolut", "car", "foo"];
    let mut slips = list(words.map(|l| item(l, 0)).into(), "");
    slips.set_line("rlut", 4);
    assert_eq!(labels(&slips), ["result", "replyToUser", "randomLolut"]);

    let words = ["from", "form", "form:get", "testForeignMeasure", "fooRoom"];
    let mut form = list(words.map(|l| item(l, 0)).into(), "");
    form.set_line("form", 4);
    assert_eq!(form.len(), 5);
    assert_eq!(labels(&form)[..3], ["form", "form:get", "from"]);

    let cases = ["snippet1", "tnippet2", "Semver"];
    assert_eq!(
        labels(&list(cases.map(|l| item(l, 1)).into(), "s")),
        ["snippet1", "Semver"]
    );
}

#[test]
fn compares_what_each_replaces() {
    let tags = vec![
        item("    </div", 4),
        item("a", 0),
        item("p", 0),
        item("    </tag", 4),
        item("    XYZ", 4),
    ];
    assert_eq!(labels(&list(tags, "   <")), ["    </div", "    </tag", "a", "p"]);
}

#[test]
fn goes_by_the_filter() {
    let named = Suggestion::new("Map - java.util", SuggestionKind::Class);
    let filtered = Suggestion {
        filter: Some("Map".into()),
        ..named.clone()
    };
    let mut map = list(vec![made(filtered, 1), made(named, 1)], "M");
    assert_eq!(map.len(), 2);
    map.set_line("Map ", 3);
    assert_eq!(map.len(), 1);
}

#[test]
fn sorts_by_what_it_says_and_by_label() {
    let sorted = |label, sort: &str, filter: &str, replaced| {
        let suggestion = Suggestion {
            sort: Some(sort.into()),
            filter: Some(filter.into()),
            ..Suggestion::new(label, SuggestionKind::Property)
        };
        made(suggestion, replaced)
    };
    let mut items = vec![
        sorted("<- groups", "00002", "  groups", 2),
        sorted("source", "00001", "source", 0),
    ];
    sort(&mut items);
    assert_eq!(labels(&list(items, "  ")), ["source", "<- groups"]);

    let mut items = ["ZZZ", "aaa", "III"].map(|l| item(l, 0));
    sort(&mut items);
    assert_eq!(labels(&list(items.into(), "")), ["aaa", "III", "ZZZ"]);
}

#[test]
fn says_which_letters_are_typed() {
    let mut words = list(vec![item("größeTest", 2)], "gt");
    assert_eq!(words.found(0), [0..1, 7..8]);
    let other = Suggestion {
        filter: Some("gt".into()),
        ..Suggestion::new("the 🦀gt", SuggestionKind::Text)
    };
    assert_eq!(list(vec![made(other, 2)], "gt").found(0), [8..10]);
    assert!(list(vec![item("word", 0)], "").found(0).is_empty());
}

#[test]
fn chooses_the_best_that_says_so() {
    let first = |label: &str| Suggestion {
        preselect: true,
        ..Suggestion::new(label, SuggestionKind::Value)
    };
    let mut all = list(vec![item("one", 0), made(first("two"), 0), made(first("out"), 0)], "");
    assert_eq!(all.first_choice(), 1);
    all.set_line("o", 1);
    assert_eq!(labels(&all), ["one", "out", "two"][..all.len()]);
    assert_eq!(all.first_choice(), 1);
}

#[test]
fn leaves_out_what_cant_be_put_in() {
    let asked = Asked {
        line: 3,
        text: "a word".into(),
        at: 4,
        word: 2..6,
    };
    let make = |label: &str, range: Option<(usize, usize, usize)>, wide: Option<(usize, usize)>| {
        let suggestion = Suggestion {
            range: range.map(|(line, from, to)| Place::new(3, from)..Place::new(line, to)),
            wide_range: wide.map(|(from, to)| Place::new(3, from)..Place::new(3, to)),
            ..Suggestion::new(label, SuggestionKind::Text)
        };
        Item::new(suggestion, Source::App, &asked).map(|item| (item.start, item.ends))
    };
    assert_eq!(make("words", None, None), Some((2, [4, 6])));
    assert_eq!(make("words", Some((3, 0, 4)), None), Some((0, [4, 4])));
    assert_eq!(make("words", Some((3, 0, 4)), Some((0, 6))), Some((0, [4, 6])));
    assert_eq!(make("", None, None), None);
    assert_eq!(make("words", Some((3, 0, 4)), Some((2, 6))), None);
    assert_eq!(make("words", Some((4, 0, 0)), None), None);
    assert_eq!(make("words", Some((3, 5, 6)), None), None);
}
