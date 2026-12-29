//! The language that a page is shown in, which isn't always the one it was written in.

use super::Document;
use crate::dom::NodeId;
use crate::{Change, SetError};

/// What says the language of an element, and which way it reads.
const SAID_BY: [&str; 2] = ["lang", "dir"];

/// The language a page was put in, if it was.
#[derive(Default)]
pub(super) struct Shown {
    language: String,
    /// The elements that say so, each with what it said itself.
    own: Vec<(NodeId, [Option<String>; 2])>,
}

impl Shown {
    fn says(&self) -> [&str; 2] {
        let dir = if reads_right_to_left(&self.language) {
            "rtl"
        } else {
            "ltr"
        };
        [&self.language, dir]
    }
}

impl Document {
    /// Says that the page is in `language` now, whatever its markup says: `"de"`, `"pt-BR"` or `"zh-Hant"`, or with an
    /// underscore, as many engines write one. `:lang()`, quotation marks, line breaks, the shapes of letters and the voice a
    /// screen reader picks go by it, and a page in Arabic, Hebrew or another language that reads from the right is laid out from
    /// the right. `""` gives the page back what it says itself.
    ///
    /// Call it with the language of the words you give the page: `Model::translate` has the
    /// page's own, and [`Document::set_word`] Ruin's.
    ///
    /// ```
    /// use ruin::Document;
    ///
    /// let mut doc = Document::from_html("page.html", "<html lang=en><p>Hello</p></html>");
    /// doc.set_language("ar");
    /// let html = doc.tree().children(doc.tree().root()).next().unwrap();
    /// assert_eq!((doc.attr(html, "lang"), doc.attr(html, "dir")), (Some("ar"), Some("rtl")));
    /// doc.set_language("");
    /// assert_eq!((doc.attr(html, "lang"), doc.attr(html, "dir")), (Some("en"), None));
    /// ```
    ///
    /// It sets `lang` and `dir` on the `html` element, or on every outermost element of a page without one: call it again when
    /// you add another. A part of the page with a `lang` or `dir` of its own keeps it. What isn't a language's name is
    /// [`SetError::Invalid`].
    pub fn set_language(&mut self, language: &str) -> Change {
        let language = language.replace('_', "-");
        let named = |part: &str| (1..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric());
        if !language.is_empty() && !language.split('-').all(named) {
            return Change::Failed(SetError::Invalid);
        }
        let on = if language.is_empty() {
            Vec::new()
        } else {
            self.outermost()
        };
        let shown = &self.language_shown;
        if shown.language == language && shown.own.iter().map(|o| o.0).eq(on.iter().copied()) {
            return Change::Unchanged;
        }
        let was = std::mem::take(&mut self.language_shown);
        for (node, own) in &was.own {
            for ((name, own), said) in SAID_BY.iter().zip(own).zip(was.says()) {
                // One the page has changed since is the page's own.
                if self.attr(*node, name) == Some(said) {
                    self.set_attr(*node, name, own.as_deref());
                }
            }
        }
        let mut now = Shown {
            language,
            own: Vec::new(),
        };
        for node in on {
            let own = SAID_BY.map(|name| self.attr(node, name).map(str::to_owned));
            for (name, says) in SAID_BY.iter().zip(now.says()) {
                self.set_attr(node, name, Some(says));
            }
            now.own.push((node, own));
        }
        self.language_shown = now;
        Change::Changed
    }

    /// The page's `html` element, or all its outermost ones when it's written without one.
    fn outermost(&self) -> Vec<NodeId> {
        let elements = self.tree.children(self.tree.root());
        let all: Vec<_> = elements.filter(|&n| self.tree.element(n).is_some()).collect();
        let html = |&n: &NodeId| (self.tree.element(n)).is_some_and(|e| self.atoms.name(e.tag) == "html");
        match all.iter().copied().find(html) {
            Some(html) => vec![html],
            None => all,
        }
    }
}

/// Whether `language` is written from the right: by the script it names, or else by the one it's mostly written in, which for
/// a few depends on the country.
fn reads_right_to_left(language: &str) -> bool {
    let lower = language.to_ascii_lowercase();
    let mut parts = lower.split('-');
    let primary = parts.next().unwrap_or_default();
    // What follows a single letter isn't about the script: `de-x-arab`.
    let parts: Vec<_> = parts.take_while(|p| p.len() > 1).collect();
    if let Some(script) = parts
        .iter()
        .find(|p| p.len() == 4 && p.bytes().all(|b| b.is_ascii_alphabetic()))
    {
        return matches!(
            *script,
            "adlm"
                | "arab"
                | "aran"
                | "hebr"
                | "mand"
                | "nkoo"
                | "rohg"
                | "samr"
                | "syrc"
                | "syre"
                | "syrj"
                | "syrn"
                | "thaa"
        );
    }
    match primary {
        "aii" | "ar" | "arc" | "arz" | "ary" | "azb" | "bal" | "bgn" | "bqi" | "ckb" | "dv" | "fa" | "glk" | "he"
        | "iw" | "ji" | "ks" | "lrc" | "luz" | "mzn" | "nqo" | "pes" | "pnb" | "prs" | "ps" | "rhg" | "sd" | "sdh"
        | "skr" | "syr" | "ug" | "ur" | "yi" => true,
        "az" => parts.contains(&"ir") || parts.contains(&"iq"),
        "kk" | "ky" => parts.contains(&"cn"),
        "pa" => parts.contains(&"pk"),
        "uz" => parts.contains(&"af"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says(doc: &Document, id: &str) -> (Option<String>, Option<String>) {
        let node = doc.element_by_id(id).unwrap();
        let [lang, dir] = SAID_BY.map(|name| doc.attr(node, name).map(str::to_owned));
        (lang, dir)
    }

    fn said(lang: &str, dir: &str) -> (Option<String>, Option<String>) {
        (Some(lang.into()), Some(dir.into()))
    }

    #[test]
    fn a_page_is_in_the_players_language_until_it_has_its_own_back() {
        let mut doc = Document::from_html("p", "<html id=h lang=en><body><p id=p dir=ltr>Hello</p></body></html>");
        assert_eq!(doc.set_language(""), Change::Unchanged);
        assert_eq!(doc.set_language("ar_EG"), Change::Changed);
        assert_eq!(says(&doc, "h"), said("ar-EG", "rtl"));
        assert_eq!(says(&doc, "p"), (None, Some("ltr".into())));
        assert_eq!(doc.set_language("ar-EG"), Change::Unchanged);
        assert_eq!(doc.set_language("not a language"), Change::Failed(SetError::Invalid));
        assert_eq!(says(&doc, "h"), said("ar-EG", "rtl"));
        doc.set_language("de");
        assert_eq!(says(&doc, "h"), said("de", "ltr"));
        doc.set_language("");
        assert_eq!(says(&doc, "h"), (Some("en".into()), None));

        // What the page says since is its own.
        doc.set_language("de");
        let html = doc.element_by_id("h").unwrap();
        doc.set_attr(html, "lang", Some("fr"));
        doc.set_language("");
        assert_eq!(says(&doc, "h"), (Some("fr".into()), None));
    }

    #[test]
    fn a_page_without_html_says_it_on_each_part() {
        let mut doc = Document::from_html("p", "<p id=a>One</p> text <p id=b lang=fr>Two</p>");
        doc.set_language("he");
        assert_eq!(
            [says(&doc, "a"), says(&doc, "b")],
            [said("he", "rtl"), said("he", "rtl")]
        );
        let a = doc.element_by_id("a").unwrap();
        doc.remove(a).unwrap();
        assert_eq!(doc.set_language("he"), Change::Changed);
        doc.set_language("");
        assert_eq!(says(&doc, "b"), (Some("fr".into()), None));
    }

    #[test]
    fn languages_read_their_way() {
        for l in [
            "ar",
            "ar-EG",
            "fa",
            "he-IL",
            "ur",
            "ckb",
            "pa-PK",
            "pa-Arab",
            "az-IR",
            "ff-Adlm",
            "AR",
            "uz-Arab-AF",
        ] {
            assert!(reads_right_to_left(l), "{l}");
        }
        for l in [
            "en",
            "ku",
            "pa",
            "az",
            "ar-Latn",
            "ks-Deva",
            "zh-Hant-TW",
            "de-x-arab",
            "ha",
            "ja",
            "",
        ] {
            assert!(!reads_right_to_left(l), "{l}");
        }
    }
}
