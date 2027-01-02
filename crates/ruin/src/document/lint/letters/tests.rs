use super::*;

fn told(file: &str, text: &str) -> Option<(String, String)> {
    let mut doc = Document::from_html("t.html", "<p>x</p>");
    let mut found = doc.letter_lints(file, text);
    assert!(found.len() <= 1);
    let d = found.pop()?;
    assert_eq!(d.code, "no-glyph");
    assert!(doc.render_diagnostics(std::slice::from_ref(&d)).contains(file));
    Some((text[d.span.start as usize..d.span.end as usize].to_owned(), d.message))
}

#[test]
fn letters_no_font_has_are_counted_and_the_first_is_shown() {
    assert_eq!(told("fr.json", r#"{"quit": "Quitter à l’écran d’accueil…"}"#), None);
    let (first, said) = told("ja.json", r#"{"quit": "Ø 終了終"}"#).unwrap();
    assert_eq!(first, "終");
    assert_eq!(
        said,
        "no font here has 2 letters of this translation, `終了`: they're drawn as empty boxes"
    );
    let (_, said) = told("ja.ftl", "quit = ゲームを終了してもよろしいですか").unwrap();
    assert!(
        said.contains("15 letters") && said.contains("`ゲームを終了して...`"),
        "{said}"
    );
}

#[test]
fn escaped_letters_are_letters() {
    let (first, said) = told("ja.json", r#"{"quit": "\u7d42"}"#).unwrap();
    assert_eq!((first.as_str(), said.contains("`終`")), (r"\u7d42", true), "{said}");
    // One of two units, and a backslash that is itself.
    let (first, said) = told("zh.json", r#"{"a": "\ud842\udfb7"}"#).unwrap();
    assert_eq!((first.len(), said.contains('\u{20bb7}')), (12, true), "{said}");
    for fine in [
        r#"{"a": "\\u7d42"}"#,
        r#"{"a": "\ud842"}"#,
        r#"{"a": "\u"}"#,
        r#"{"a": "\u7dé"}"#,
    ] {
        assert_eq!(told("a.json", fine), None, "{fine}");
    }
}

#[test]
fn only_what_a_gettext_file_translates_counts() {
    let po = |last: &str| {
        format!(
            "# 翻訳者\nmsgid \"\"\nmsgstr \"\"\n\"Last-Translator: 山田\\n\"\n\n#: 頁.html\nmsgctxt \"鍵\"\nmsgid \"\"\n\"語\"\n\
             msgstr \"\"\n\"{last}\"\n\n#~ msgid \"古\"\n#~ msgstr \"古\"\n"
        )
    };
    assert_eq!(told("ja.po", &po("Fin")), None);
    assert_eq!(told("ja.PO", &po("終")).unwrap().0, "終");
    assert_eq!(told("ja.po", "msgid \"a\"\nmsgstr[0] \"終\"").unwrap().0, "終");
}
