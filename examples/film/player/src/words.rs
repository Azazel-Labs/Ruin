//! The film in other languages. `words/LANG.txt` has, scene by scene, what the English page says and what stands there
//! instead, and `words/words.css` how the scenes look with it. The narrator speaks English in all of them.
//!
//! A language is where it is in [`LANGS`], and 0 is English. A part is a scene's name, or `player`.

use std::sync::OnceLock;

use crate::film::{FILES, SCENES};

include!(concat!(env!("OUT_DIR"), "/words.rs"));

/// Each English text and its translation.
type Words = Vec<(&'static str, &'static str)>;

/// What stands in `part` for this English, or the English when there's nothing.
pub fn translated(part: &str, lang: usize, english: &'static str) -> &'static str {
    let mut words = words(part, lang).iter();
    words.find(|w| w.0 == english).map_or(english, |w| w.1)
}

/// The first of `wanted`, languages as a browser names them (`pt`, `zh-TW`), that the film is in.
pub fn choose<'a>(wanted: impl IntoIterator<Item = &'a str>) -> Option<usize> {
    wanted.into_iter().find_map(|tag| {
        let tag = tag.to_ascii_lowercase().replace('_', "-");
        let mut parts = tag.split('-');
        let base = parts.next()?;
        // Chinese is written two ways, which a browser may name by where it's read.
        let code = match base {
            "zh" if parts.any(|p| ["hant", "tw", "hk", "mo"].contains(&p)) => "zh-hant",
            "zh" => "zh-hans",
            _ => base,
        };
        LANGS.iter().position(|(own, _)| {
            let own = own.to_ascii_lowercase();
            own == code || base != "zh" && own.split('-').next() == Some(code)
        })
    })
}

/// What `part` says in this language, for each English text. English has none.
fn words(part: &str, lang: usize) -> &'static [(&'static str, &'static str)] {
    static READ: [OnceLock<Vec<(&str, Words)>>; LANGS.len()] = [const { OnceLock::new() }; LANGS.len()];
    let parts = READ[lang].get_or_init(|| {
        let mut parts = Vec::<(&str, Words)>::new();
        for line in WORDS[lang].lines() {
            if let Some(part) = line.strip_prefix("# ") {
                parts.push((part, Vec::new()));
            } else if let (Some(words), Some((_, part))) = (line.split_once(" => "), parts.last_mut()) {
                part.push(words);
            }
        }
        parts
    });
    parts.iter().find(|p| p.0 == part).map_or(&[], |p| &p.1)
}

/// Scene `scene` in this language, as a page. Its title stays as it is.
pub fn page(scene: usize, lang: usize) -> String {
    let (name, _, html) = SCENES[scene];
    if lang == 0 {
        return html.to_string();
    }
    let code = LANGS[lang].0;
    let page = swap(html, words(name, lang));
    let page = page.replacen("<html lang=\"en\">", &format!("<html lang=\"{code}\">"), 1);
    page.replacen("</head>", &format!("<style>{}</style>\n</head>", css(name, lang)), 1)
}

/// The rules of `words.css` for `part` in this language, its font among them.
pub fn css(part: &str, lang: usize) -> String {
    let mut out = String::new();
    if lang == 0 {
        return out;
    }
    let css = FILES.iter().find(|f| f.0 == "words/words.css").expect("it's packed");
    let css = std::str::from_utf8(css.1.get().expect("it's packed")).expect("it's text");
    let code = LANGS[lang].0;
    for section in css.split("/* == ").skip(1) {
        let (what, rules) = section.split_once(" == */").expect("each part says what it's for");
        let ours = match what.split_once(' ') {
            None => what.split(',').any(|l| l == code) || what == "scenes" && part != "player",
            Some((l, p)) => (l == "*" || l.split(',').any(|l| l == code)) && p == part,
        };
        if ours {
            out += rules;
        }
    }
    out
}

/// `html` with each text that `words` has swapped for its other one. Most are all that's between two tags; one with a tag
/// or a quote in it is taken as it's written.
fn swap(html: &str, words: &[(&str, &str)]) -> String {
    let mut page = html.to_string();
    for (from, to) in words.iter().filter(|w| w.0.contains(['<', '"'])) {
        page = page.replace(from, to);
    }
    let mut out = String::with_capacity(page.len() * 5 / 4);
    let mut rest = page.as_str();
    while let Some(tag) = rest.find('>') {
        let (before, after) = rest.split_at(tag + 1);
        let (text, more) = after.split_at(after.find(['<', '>']).unwrap_or(after.len()));
        let said = text.trim();
        out += before;
        match words.iter().find(|w| w.0 == said).filter(|_| more.starts_with('<')) {
            Some((_, to)) => {
                let at = text.len() - text.trim_start().len();
                out += &text[..at];
                out += to;
                out += &text[at + said.len()..];
            }
            None => out += text,
        }
        rest = more;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::film;

    /// Every line the narrator says has its words in every language, and every line of the files is still in its scene.
    #[test]
    fn every_subtitle_is_translated() {
        for (lang, (code, _)) in LANGS.iter().enumerate().skip(1) {
            assert!(!words("player", lang).is_empty(), "{code} has the player's words");
            for &(name, _, html) in SCENES {
                let words = words(name, lang);
                for say in html.split("<div class=\"say\"").skip(1) {
                    let said = say.split_once("<span>").and_then(|s| s.1.split_once("</span>"));
                    let said = said.expect("a subtitle's words").0;
                    assert!(
                        words.iter().any(|w| w.0 == said),
                        "{code}: {name} has no words for {said:?}"
                    );
                }
                for (english, _) in words {
                    assert!(html.contains(english), "{code}: {name} no longer has {english:?}");
                }
            }
        }
    }

    #[test]
    fn a_browsers_languages_choose_one() {
        let chosen = |wanted: &[&str]| choose(wanted.iter().copied()).map(|l| LANGS[l].0);
        assert_eq!(chosen(&["en-US", "fr"]), Some("en"));
        if LANGS.len() == 1 {
            return;
        }
        assert_eq!(chosen(&["sv-SE", "fr-CA", "en"]), Some("fr"));
        assert_eq!(chosen(&["pt"]), Some("pt-BR"));
        assert_eq!(chosen(&["pt-PT"]), Some("pt-BR"));
        for (tag, code) in [
            ("zh", "zh-Hans"),
            ("zh-CN", "zh-Hans"),
            ("zh-TW", "zh-Hant"),
            ("zh-Hant-HK", "zh-Hant"),
        ] {
            assert_eq!(chosen(&[tag]), Some(code));
        }
        assert_eq!(chosen(&["sv", ""]), None);
        for (code, _) in LANGS {
            assert_eq!(chosen(&[code]), Some(*code));
        }
    }

    /// Every language has its rules and its font, and Ruin has nothing to say about them.
    #[test]
    fn a_translated_scene_opens() {
        for (lang, (code, _)) in LANGS.iter().enumerate() {
            let doc = film::open(0, lang);
            let said: Vec<_> = doc.diagnostics().iter().map(|d| format!("{d:?}")).collect();
            assert!(said.is_empty(), "{code}: {said:?}");
        }
    }

    #[test]
    fn words_are_swapped_whole_and_only_between_tags() {
        let words = [
            ("Quit", "Quitter"),
            ("One <i>page</i>", "Une <i>page</i>"),
            ("\"a\"", "\"b\""),
        ];
        assert_eq!(
            swap(
                "<p class=\"Quit\"> Quit </p><b>Quit it</b><p>One <i>page</i></p><q title=\"a\">a</q>",
                &words
            ),
            "<p class=\"Quit\"> Quitter </p><b>Quit it</b><p>Une <i>page</i></p><q title=\"b\">a</q>"
        );
    }
}
