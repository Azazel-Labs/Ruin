use super::*;
use crate::bind::{Bindings, Model};
use crate::document::Viewport;

#[test]
fn words_get_longer_and_values_stay() {
    assert_eq!(pseudo("New game", &[]), "[Ñééééŵ ğááámééé]");
    assert_eq!(pseudo(" {n} of {{m}} ", &["n"]), " [{n} ööööf {{m}}] ");
    assert_eq!(pseudo("  ", &[]), "  ");
    assert_eq!(pseudo("設定", &[]), "[設定設定]", "writing with no vowels of ours");
    let long = "Press any key to go on with the game you left at the river";
    let grown = pseudo(long, &[]).chars().count() as f32 / long.len() as f32;
    assert!((1.2..1.5).contains(&grown), "{grown}");
}

/// A game can show itself so while it runs, with its values in place.
#[test]
fn a_running_page_is_shown_in_it() {
    let mut doc = Document::from_html(
        "p.html",
        "<p>{{t('coins', '{count} coin', plural: '{count} coins', count: gold)}}</p><b>{{t('quit')}}</b>",
    );
    let mut binds = Bindings::new();
    let gold = binds.var(3);
    let model = Model::new(&binds);
    model.value("gold", &gold);
    model.translate(|asked| Some(asked.pseudo()));
    let root = doc.tree().root();
    assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
    let mut texts = || {
        binds.flush(&mut doc);
        _ = doc.update(Viewport {
            width: 300.0,
            height: 200.0,
            auto_height: false,
        });
        let tree = doc.tree();
        let all = tree.descendants(tree.root());
        all.filter_map(|n| Some(tree.node(n).text()?.to_owned()))
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(), ["[3 çööööîîîñš]", "[qûûûîîîţ]"]);
    gold.set(1);
    assert_eq!(texts()[0], "[1 çöööîîîñ]");
}

#[test]
fn only_words_are_to_translate() {
    for (text, words) in [
        ("Play", true),
        ("{{gold}}", false),
        ("40 x 3", false),
        ("設定", true),
        ("A", false),
    ] {
        assert_eq!(has_words(text), words, "{text}");
    }
}
