//! The page in the player's language. Its words are Godot's to translate, as any other text of the game's: each is looked up
//! in the project's translations, and the editor puts a page's in the POT file it generates.

use godot::classes::node::AutoTranslateMode;
use godot::classes::{
    EditorTranslationParserPlugin, IEditorTranslationParserPlugin, Node, ProjectSettings, TranslationServer,
};
use godot::prelude::*;
use ruin::bind::{Message, Model, Translation, Value};
use ruin::{Document, PageFiles};

use crate::files;

/// The context that Ruin's own words have in a PO file, such as the "Copy" of a text field's menu.
const RUINS: &str = "Ruin";

/// What the project's translations say for a message of the page's, with its values in it: by its key, as a CSV file has it,
/// or else by the page's own words with the key as their context, as the POT file does. `None` when they don't have it.
/// `node` is who asks: its `auto_translate_mode` and translation domain count, as for a Label.
pub fn from_godot(node: &Gd<Node>, asked: Translation<'_>) -> Option<String> {
    let key = named(asked.key, asked.attribute);
    let count = asked.plural.and_then(|_| count(&asked));
    let mut found = node.atr(&key).to_string();
    if found != key {
        // It's in there, so asking for its plurals can't be a mistake.
        if let Some(n) = count {
            found = node.atr_n(&key, &key, n).to_string();
        }
    } else {
        let source = asked.source?;
        found = match asked.plural.zip(count) {
            Some((plural, n)) => node.atr_n_ex(source, plural, n).context(&key).done(),
            None => node.atr_ex(source).context(&key).done(),
        }
        .to_string();
    }
    let said = Translation {
        source: Some(&found),
        plural: None,
        ..asked
    };
    Some(said.fallback())
}

/// What a message is called: its key, with the attribute it's for after a dot.
fn named(key: &str, attribute: Option<&str>) -> String {
    match attribute {
        Some(attribute) => format!("{key}.{attribute}"),
        None => key.to_owned(),
    }
}

/// How many of something a message is about. A part of one counts as more than what's below it, so 1.5 isn't "one".
fn count(asked: &Translation<'_>) -> Option<i32> {
    match asked.arg("count")? {
        Value::Num(n) => Some(n.ceil() as i32),
        Value::Str(s) => s.trim().parse().ok(),
        Value::Bool(_) => None,
    }
}

/// Puts Ruin's own words on `doc` in the player's language, and says which language the page is in when it `asks` for its
/// words.
pub fn follow(node: &Gd<Node>, doc: &mut Document, asks: bool) {
    for word in Document::words() {
        let ours = node.atr_ex(word).context(RUINS).done().to_string();
        let said = if ours == word { node.atr(word).to_string() } else { ours };
        // Each is one of Ruin's, so it's never refused.
        _ = doc.set_word(word, &said);
    }
    if asks {
        let language = if translates(node) { shown() } else { None };
        doc.set_language(&language.unwrap_or_default().replace('_', "-"));
    }
}

/// Whether `node` is one whose text Godot translates.
fn translates(node: &Gd<Node>) -> bool {
    let mut at = Some(node.clone());
    while let Some(node) = at {
        match node.get_auto_translate_mode() {
            AutoTranslateMode::INHERIT => at = node.get_parent(),
            mode => return mode != AutoTranslateMode::DISABLED,
        }
    }
    true
}

/// The language the game's words come in: the player's, or the project's fallback when it isn't translated to theirs. `None`
/// when it's translated to neither, and shows what it's written in.
fn shown() -> Option<String> {
    let server = TranslationServer::singleton();
    let setting = "internationalization/locale/fallback";
    let fallback = ProjectSettings::singleton().get_setting(setting).to_string();
    let locale = [server.get_locale().to_string(), fallback]
        .into_iter()
        .find(|l| server.get_translation_object(l).is_some())?;
    // Without a variant or a list of keywords: `ca_ES@valencia`.
    Some(locale.split('@').next().unwrap_or_default().to_owned())
}

/// Has the editor list the words of the pages among those to translate: Project Settings, Localization, POT Generation takes
/// a page as it takes a scene.
#[derive(GodotClass)]
#[class(tool, internal, init, base = EditorTranslationParserPlugin)]
pub struct RuinPageWords {
    base: Base<EditorTranslationParserPlugin>,
}

#[godot_api]
impl IEditorTranslationParserPlugin for RuinPageWords {
    fn get_recognized_extensions(&self) -> PackedStringArray {
        PackedStringArray::from([GString::from("html")])
    }

    fn parse_file(&mut self, path: GString) -> Array<PackedStringArray> {
        let path = path.to_string();
        let page = match PageFiles::open(&path, files::read) {
            Ok((page, _)) => page,
            Err(why) => {
                godot_error!("Ruin can't read the words of {path}: {why}");
                return Array::new();
            }
        };
        let own = Document::words().map(|word| said([word, RUINS, "", "What Ruin says itself"]));
        let messages = Model::messages(&page, page.tree().root());
        messages.iter().filter_map(listed).chain(own).collect()
    }
}

/// A message as the editor takes it: its text, context, plural and a comment for translators.
fn listed(m: &Message) -> Option<PackedStringArray> {
    let source = m.source.as_deref().filter(|s| !s.is_empty())?;
    let key = named(&m.key, m.attribute.as_deref());
    Some(said([source, &key, m.plural.as_deref().unwrap_or_default(), ""]))
}

fn said(parts: [&str; 4]) -> PackedStringArray {
    parts.into_iter().map(GString::from).collect()
}
