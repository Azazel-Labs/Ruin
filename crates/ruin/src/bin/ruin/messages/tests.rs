use super::*;

fn entries(pages: &[(&str, &str)]) -> Vec<Entry> {
    let mut entries = Vec::new();
    for (name, html) in pages {
        let doc = Document::from_html(name, html);
        for m in Model::messages(&doc, doc.tree().root()) {
            add(&mut entries, m, name);
        }
    }
    entries
}

#[test]
fn a_folders_messages_are_a_template_for_translators() {
    let entries = entries(&[
        (
            "menu.html",
            "<h1>{{t('hold', 'Hold {used} of {size}', used: used, size: size)}}</h1>\n<p>{{t('quit', 'Say \"quit\"')}}</p>",
        ),
        (
            "ui/pause.html",
            "<p>{{t('quit', 'Say \"quit\"')}}</p><input title=\"{{t_attr('find', 'title', 'Find')}}\">\
                 <p>{{t('bare')}}</p>{{t('coins', '{count} coin', plural: '{count} coins', count: gold)}}",
        ),
    ]);
    assert!(said_twice(&entries).is_empty());
    let pot = pot(&entries);
    let (_, body) = pot.split_once("8bit\\n\"\n").unwrap();
    assert_eq!(
        body,
        r##"
#. Values: {used}, {size}
#: menu.html:1
#, python-brace-format
msgctxt "hold"
msgid "Hold {used} of {size}"
msgstr ""

#: menu.html:2
#: ui/pause.html:1
msgctxt "quit"
msgid "Say \"quit\""
msgstr ""

#: ui/pause.html:1
msgctxt "find.title"
msgid "Find"
msgstr ""

#: ui/pause.html:1
msgctxt "bare"
msgid "bare"
msgstr ""

#. Values: {count}
#: ui/pause.html:1
#, python-brace-format
msgctxt "coins"
msgid "{count} coin"
msgid_plural "{count} coins"
msgstr[0] ""
msgstr[1] ""
"##
    );
    assert!(json(&entries).contains(
            r#"{ "key": "quit", "source": "Say \"quit\"", "plural": null, "args": [], "places": ["menu.html:2", "ui/pause.html:1"] },"#
        ));
    assert!(json(&entries).contains(r#"{ "key": "bare", "source": null,"#));
}

#[test]
fn a_key_said_two_ways_is_told_of() {
    let entries = entries(&[(
        "a.html",
        "<p>{{t('go')}}</p><p>{{t('go', 'Go')}}</p>\n<p>{{t('go', 'Start')}}</p>",
    )]);
    assert_eq!(entries.len(), 2, "one without words is one with them: {entries:?}");
    assert_eq!(
        said_twice(&entries),
        ["`go` is \"Go\" at a.html:1 and \"Start\" at a.html:2: give one of them another key"]
    );
}
