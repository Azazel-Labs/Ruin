use super::*;

fn lints(html: &str) -> Vec<String> {
    let mut doc = Document::from_html("p.html", html);
    let found = doc.translation_lints(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: true,
    });
    found.iter().map(|d| format!("{}: {}", d.code, d.message)).collect()
}

#[test]
fn text_nobody_asks_a_translator_for_is_found() {
    let found = lints(
        r#"<style>b { color: red }</style><title>Menu</title>
        <h1>{{t('title', 'Settings')}}</h1>
        <p>Sound and music</p>
        <p>{{gold}} / 40 x</p>
        <p>Level {{n}} {{t('left', '{n} left', n: n)}}</p>
        <p translate="no">Ruin <b translate="yes">by Azazel</b><i translate="false">M42</i></p>
        <input placeholder="{{t('search', 'Search')}}">
        <input placeholder="Your name" aria-label="{{label}}" title="Find {{t('it', 'it')}}">
        {{if on}}Loud{{else}}{{t('quiet', 'Quiet')}}{{/if}}<template name="the-row"><b>A row</b></template>
        <img alt="A sword" src="">"#,
    );
    assert_eq!(
        found,
        [
            "untranslated: no translator is asked for \"Sound and music\"",
            "untranslated: no translator is asked for \"Level {{n}} {{t('left', '{n} left', n: n…\"",
            "untranslated: no translator is asked for \"by Azazel\"",
            "untranslated: `translate=\"false\"` isn't a value Ruin knows; the text is to translate as what's around it is",
            "untranslated: no translator is asked for the `placeholder` \"Your name\"",
            "untranslated: no translator is asked for the `title` \"Find {{t('it', 'it')}}\"",
            "untranslated: no translator is asked for \"{{if on}}Loud{{else}}{{t('quiet', 'Quiet…\"",
            "untranslated: no translator is asked for \"A row\"",
            "untranslated: no translator is asked for the `alt` \"A sword\"",
        ]
    );
}

#[test]
fn text_with_no_room_for_a_longer_language_is_found() {
    let one = |style: &str| {
        lints(&format!(
            "<style>button {{ font-size: 16px; {style} }}</style><button>{{{{t('play', 'Play now')}}}}</button>"
        ))
    };
    assert_eq!(one(""), [""; 0]);
    assert_eq!(one("width: 90px"), [""; 0], "it wraps");
    let out = one("width: 90px; white-space: nowrap; padding: 0");
    assert_eq!(out.len(), 1, "{out:?}");
    assert!(
        out[0].contains("`play` runs") && out[0].contains("`<button>`"),
        "{out:?}"
    );
    let cut = one("width: 90px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis");
    assert!(
        cut.len() == 1 && cut[0].contains("cut off by its `<button>`"),
        "{cut:?}"
    );
    assert_eq!(
        one("width: 90px; white-space: nowrap; overflow: auto"),
        [""; 0],
        "it scrolls"
    );
    assert_eq!(
        one("width: 20px; white-space: nowrap; padding: 0"),
        [""; 0],
        "nor did it fit before"
    );
    let low = one("width: 90px; height: 24px; overflow: hidden");
    assert_eq!(low.len(), 1, "{low:?}");
}

#[test]
fn a_row_with_no_room_is_found() {
    let row = |style: &str| {
        lints(&format!(
            "<style>.row {{ display: flex; width: 260px; {style} }} b {{ flex: none }}</style><div class='row'>\
             <b>{{{{t('a', 'Continue')}}}}</b><b>{{{{t('b', 'New game')}}}}</b><b>{{{{t('c', 'Quit')}}}}</b></div>"
        ))
    };
    assert_eq!(row("flex-wrap: wrap"), [""; 0]);
    let found = row("");
    assert!(
        found.iter().any(|d| d.contains("out of its `<div class=\"row\">`")),
        "{found:?}"
    );
    // At the page's edge, and a clamp.
    let edge = lints(
        "<p style='white-space: nowrap; width: max-content'>{{t('long', 'Press any key to go on with the game you left')}}</p>",
    );
    assert!(edge.len() == 1 && edge[0].contains("at the page's edge"), "{edge:?}");
    let clamp = lints("<p style='width: 200px; line-clamp: 1; overflow: hidden'>{{t('c', 'Press any key now')}}</p>");
    assert_eq!(clamp.len(), 1, "{clamp:?}");
}

/// The page is left in the made-up language, attributes included.
#[test]
fn the_page_is_shown_in_a_made_up_language() {
    let mut doc = Document::from_html(
        "p.html",
        r#"<p id="a"> {{t('gold', 'Gold: {gold}', gold: gold)}} </p><p id="b">{{on ? t('on', 'On') : t('off', 'Off')}}!</p>
        <input id="c" placeholder="{{t('find', 'Find')}}"><p id="d">{{gold}}</p>"#,
    );
    doc.show_pseudo();
    let text = |id: &str| {
        let first = doc.tree.children(doc.element_by_id(id).unwrap()).next().unwrap();
        doc.tree.node(first).text().unwrap()
    };
    assert_eq!(text("a").trim(), "[Ğöööööļď: {gold}]");
    assert_eq!(text("b"), "[Ööööff]!", "the longer of the two");
    assert_eq!(text("d"), "{{gold}}");
    let c = doc.element_by_id("c").unwrap();
    assert_eq!(doc.attr(c, "placeholder"), Some("[Fîîîîîñď]"));
}
