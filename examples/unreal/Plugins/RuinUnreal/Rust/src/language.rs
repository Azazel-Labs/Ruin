//! The page in the player's language. Its words are Unreal's to translate, as any other text of the game's: `RuinLanguage`,
//! in the C++, looks each up in the game's localization, and `RuinGather` has Unreal gather them.

use ruin::bind::{Message, Model, Translation, Value};
use ruin::{Document, NodeId};
use serde_json::{Map, Value as Json};

use crate::ViewBase;

ferreal::cpp_include!("RuinLanguage.h");

/// What Unreal says for a message of the page's: in the player's language, or the page's own words with the values in them.
pub(crate) fn from_unreal(asked: Translation<'_>) -> Option<String> {
    let key = named(asked.key, asked.attribute);
    let source = pattern(asked.source.unwrap_or_default(), asked.plural);
    let values = values(&asked);
    Some(ferreal::cpp!([key: String, source: String, values: String] -> String {
        return RuinLanguage::Message(key, source, values);
    }))
}

/// The page's words as `FText::Format` reads them, with both in one text where a count picks: `RuinLanguage` in the C++ has
/// the same for pages bound to an object, and both have to match what's gathered.
fn pattern(source: &str, plural: Option<&str>) -> String {
    let Some(plural) = plural else { return source.to_owned() };
    format!("{{count}}|plural(one={},other={})", quoted(source), quoted(plural))
}

/// What a message is called in the game's localization: its key, with the attribute it's for after a dot.
fn named(key: &str, attribute: Option<&str>) -> String {
    match attribute {
        Some(attribute) => format!("{key}.{attribute}"),
        None => key.to_owned(),
    }
}

/// A message's values as a JSON object.
fn values(asked: &Translation<'_>) -> String {
    let each = asked.args.iter().map(|arg| {
        let value = match &arg.value {
            Value::Bool(b) => Json::from(*b),
            Value::Num(n) => Json::from(*n),
            Value::Str(s) => Json::from(&**s),
        };
        (arg.name.to_owned(), value)
    });
    Json::Object(each.collect::<Map<_, _>>()).to_string()
}

/// The language a page is in.
#[derive(Default)]
pub(crate) struct Language {
    /// The game's words as they were when the page was last told of them: Unreal counts their changes.
    revision: Option<u32>,
    /// The elements that say which language the page is in, with what they said themselves, once the player's is there instead.
    own: Vec<(NodeId, [Option<String>; 2])>,
}

const SAID_BY: [&str; 2] = ["lang", "dir"];

impl Language {
    /// Puts Ruin's own words in the player's language when that changed since the last call, or the page is new, and says
    /// which language it is on a page that `asks` for its words. Returns whether it changed.
    pub fn follow(&mut self, view: &impl ViewBase, doc: &mut Document, asks: bool) -> bool {
        let revision = Some(view.text_revision());
        if self.revision == revision {
            return false;
        }
        self.revision = revision;
        for word in Document::words() {
            // Each is one of Ruin's, so it's never refused.
            _ = doc.set_word(word, &view.word(word));
        }
        if !asks {
            return true;
        }
        for (node, own) in self.own.drain(..) {
            for (name, was) in SAID_BY.into_iter().zip(own) {
                doc.set_attr(node, name, was.as_deref());
            }
        }
        // Nothing while the game isn't translated to it: the page is still in the language it's written in.
        let language = view.language();
        if language.is_empty() {
            return true;
        }
        let dir = if view.reads_right_to_left() { "rtl" } else { "ltr" };
        for node in outermost(doc) {
            let own = SAID_BY.map(|name| doc.attr(node, name).map(str::to_owned));
            self.own.push((node, own));
            for (name, now) in SAID_BY.into_iter().zip([language.as_str(), dir]) {
                doc.set_attr(node, name, Some(now));
            }
        }
        true
    }
}

/// The page's `html` element, or all its outermost ones when it's written without one.
fn outermost(doc: &Document) -> Vec<NodeId> {
    let tree = doc.tree();
    let elements = tree.children(tree.root()).filter(|&n| tree.element(n).is_some());
    let all: Vec<_> = elements.collect();
    let html = (all.iter()).find(|&&n| tree.element(n).is_some_and(|e| doc.atoms().name(e.tag) == "html"));
    html.map_or_else(|| all.clone(), |&html| vec![html])
}

/// The page's messages as a C++ file that Unreal's own gathering reads, each on the line it's on in the page, so that a
/// translator sees where it's from. Empty when the page has none with words of its own.
pub(crate) fn gathered(doc: &Document, page: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for m in Model::messages(doc, doc.tree().root()) {
        let Some(source) = m.source.as_deref().filter(|s| !s.is_empty()) else {
            continue;
        };
        let line = line(&m);
        if lines.len() < line {
            lines.resize(line, String::new());
        }
        let key = named(&m.key, m.attribute.as_deref());
        let said = format!(
            "NSLOCTEXT(\"Ruin\", {}, {});",
            quoted(&key),
            quoted(&pattern(source, m.plural.as_deref()))
        );
        let here = &mut lines[line - 1];
        if !here.contains(&said) {
            if !here.is_empty() {
                here.push(' ');
            }
            here.push_str(&said);
        }
    }
    if lines.is_empty() {
        return String::new();
    }
    lines.push(format!(
        "// The words of {page}, for Unreal to gather. Ruin writes this again each time."
    ));
    lines.join("\n") + "\n"
}

/// Ruin's own words, as [`gathered`] has a page's.
pub(crate) fn gathered_words() -> String {
    let mut out = String::from("// What Ruin says itself, for Unreal to gather. Ruin writes this again each time.\n");
    for word in Document::words() {
        let word = quoted(word);
        out += &format!("NSLOCTEXT(\"RuinWords\", {word}, {word});\n");
    }
    out
}

/// The line a message is on, from 1. One that no file has is on the first.
fn line(m: &Message) -> usize {
    let line = m.place.rsplit(':').nth(1).and_then(|line| line.parse().ok());
    line.unwrap_or(1).max(1)
}

/// `text` as C++ writes it.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::PageData;
    use crate::host::Host;
    use ruin::bind::TranslationArg;

    const HUD: &str = "<html lang=\"en\"><body>\n<p data-t=\"hello\">Hello</p><p data-t=\"gold\">{{gold}} \
                       \"g\"</p>\n\n<input placeholder=\"Search\" data-attr-placeholder=\"t('search')\"></body></html>";

    #[test]
    fn a_pages_words_are_gathered_on_their_lines() {
        let doc = Document::from_html("Pages/hud.html", HUD);
        let text = gathered(&doc, "Pages/hud.html");
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines[0], "");
        assert!(
            lines[1].starts_with(r#"NSLOCTEXT("Ruin", "hello", "Hello"); NSLOCTEXT("Ruin", "gold", "#),
            "{text}"
        );
        assert!(lines[1].ends_with(r#""gold", "{gold} \"g\"");"#), "{text}");
        assert_eq!(lines[3], r#"NSLOCTEXT("Ruin", "search", "Search");"#);
        assert!(gathered(&Document::from_html("p", "<p>Hello</p>"), "p").is_empty());
        assert!(gathered_words().contains("\nNSLOCTEXT(\"RuinWords\", \"Close\", \"Close\");\n"));
        let coins = Document::from_html("p", "{{t('c', 'a coin', plural: '{count} \"c\"', count: n)}}");
        assert!(
            gathered(&coins, "p").contains(r#""{count}|plural(one=\"a coin\",other=\"{count} \\\"c\\\"\")""#),
            "{}",
            gathered(&coins, "p")
        );
        assert_eq!(quoted("a\\b\n\"c\""), r#""a\\b\n\"c\"""#);
    }

    #[test]
    fn a_page_follows_the_players_language() {
        let host = Host::default();
        let mut doc = Document::from_html("hud", HUD);
        let html = outermost(&doc)[0];
        let mut data = PageData::default();
        data.open(&doc);
        assert!(data.asks());
        let mut language = Language::default();
        assert!(language.follow(&host, &mut doc, true));
        assert!(!language.follow(&host, &mut doc, true));
        assert_eq!((doc.attr(html, "lang"), doc.attr(html, "dir")), (Some("en"), None));

        host.speak("ar", true);
        assert!(language.follow(&host, &mut doc, true));
        assert_eq!(
            (doc.attr(html, "lang"), doc.attr(html, "dir")),
            (Some("ar"), Some("rtl"))
        );
        assert_eq!(doc.set_word("Close", "ar:Close"), ruin::Change::Unchanged);
        host.speak("de", false);
        assert!(language.follow(&host, &mut doc, true));
        assert_eq!(
            (doc.attr(html, "lang"), doc.attr(html, "dir")),
            (Some("de"), Some("ltr"))
        );
        // One the game has no words in.
        host.speak("", false);
        assert!(language.follow(&host, &mut doc, true));
        assert_eq!((doc.attr(html, "lang"), doc.attr(html, "dir")), (Some("en"), None));
    }

    #[test]
    fn values_go_to_unreal_as_what_they_are() {
        let arg = |name, value| TranslationArg { name, value };
        let args = [
            arg("n", Value::Num(3.0)),
            arg("on", Value::Bool(true)),
            arg("who", Value::Str("\"Al\"".into())),
        ];
        let asked = Translation {
            key: "k",
            attribute: Some("title"),
            source: None,
            plural: None,
            args: &args,
        };
        assert_eq!(values(&asked), r#"{"n":3.0,"on":true,"who":"\"Al\""}"#);
        assert_eq!(named(asked.key, asked.attribute), "k.title");
    }
}
