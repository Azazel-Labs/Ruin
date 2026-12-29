//! The game's values for the page's markup, `{{gold}}` and `data-for="item in shop"`, set by name, and the handlers its
//! elements call: `data-on-activated="buy(item.id)"`. They cross to and from the C++ as JSON.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ruin::bind::{BindError, Bindings, Data, Model, Translation, Var};
use ruin::{Document, EventCursor};
use serde_json::Value as Json;

/// A handler an event called, and its arguments as a JSON array.
pub type Called = (String, String);

/// The values the game gave the view, and the open page's bindings to them. The values stay when another page opens.
pub struct PageData {
    binds: Bindings,
    model: Model,
    given: HashMap<String, Var<Data>>,
    /// Whether the game has named anything: a page it named nothing for stays as it's written.
    named: bool,
    /// The handlers events called, for the game once the page is let go of.
    called: Rc<RefCell<Vec<Called>>>,
    /// Whether the open page has messages for a translator, which bind it without a value of the game's too.
    asks: bool,
    /// The open page's bindings, once it's bound: when there's first a value for it.
    bound: Option<Vec<ruin::bind::Binding>>,
    /// Where the page's events were read to.
    seen: EventCursor,
}

impl Default for PageData {
    fn default() -> Self {
        let binds = Bindings::new();
        let model = Model::new(&binds);
        model.set_accepts_late_names(true);
        PageData {
            binds,
            model,
            given: HashMap::new(),
            named: false,
            asks: false,
            called: Rc::default(),
            bound: None,
            seen: EventCursor::default(),
        }
    }
}

impl PageData {
    /// Gives `name` the value `json` says. An error says why it can't.
    pub fn set(&mut self, name: &str, json: &str) -> Result<(), String> {
        let value: Json = serde_json::from_str(json).map_err(|e| format!("`{name}`: {e}"))?;
        let value = to_data(value);
        if let Some(var) = self.given.get(name) {
            if var.with(|old| *old != value) {
                var.set(value);
            }
            return Ok(());
        }
        if !Model::is_name(name) {
            return Err(format!(
                "`{name}` isn't a name markup can read: use letters, digits and _"
            ));
        }
        let var = self.binds.var(value);
        self.named = true;
        self.model.data(name, &var);
        self.given.insert(name.to_owned(), var);
        Ok(())
    }

    /// The value of `name` as JSON, with what the user made of it in a control of `doc`, the open page, up to now; empty
    /// when the game never set it.
    pub fn get(&mut self, name: &str, doc: Option<&Document>) -> String {
        if let Some(doc) = doc {
            self.read_events(doc);
        }
        self.given
            .get(name)
            .map_or_else(String::new, |v| v.with(|d| to_json(d).to_string()))
    }

    /// Lets markup call `name`, `data-on-activated="buy(item.id)"` say. False for a name it can't.
    pub fn handler(&mut self, name: &str) -> bool {
        if !Model::is_function_name(name) {
            return false;
        }
        let called = self.called.clone();
        let own = name.to_owned();
        self.named = true;
        self.model.handler_with(name, None, move |args| {
            let args = Json::Array(args.iter().map(to_json).collect());
            called.borrow_mut().push((own.clone(), args.to_string()));
            Ok(())
        });
        true
    }

    /// Has `translate` say the page's messages: `None` is one it doesn't know.
    pub fn translate(&mut self, translate: impl Fn(Translation<'_>) -> Option<String> + 'static) {
        self.model.translate(translate);
    }

    /// The player's language may be another: the next [`PageData::flush`] asks for every message again.
    pub fn language_changed(&mut self) {
        self.model.locale_changed();
    }

    /// Takes the page `doc` for the one that's open, before anything fills in its markup.
    pub fn open(&mut self, doc: &Document) {
        self.close();
        self.asks = !Model::messages(doc, doc.tree().root()).is_empty();
    }

    /// Whether the open page asks for its words, with `data-t` or `t()`.
    pub fn asks(&self) -> bool {
        self.asks
    }

    /// Whether the open page's markup is filled in with these.
    pub fn is_bound(&self) -> bool {
        self.bound.is_some()
    }

    /// Lets go of the page, for the next one to be bound.
    fn close(&mut self) {
        for b in self.bound.take().into_iter().flatten() {
            self.binds.remove(b);
        }
        self.seen = EventCursor::default();
        self.asks = false;
    }

    /// Takes what the user changed in the page's controls, and gives the handlers its events called.
    pub fn take_events(&mut self, doc: &Document) -> Vec<Called> {
        self.read_events(doc);
        self.called.take()
    }

    /// Takes what the user changed. The handlers called wait for [`PageData::take_events`].
    fn read_events(&mut self, doc: &Document) {
        if self.bound.is_some() {
            let events = self.seen.read(doc);
            self.binds.take_events(doc, events);
        }
    }

    /// Writes what changed to the page, binding it first if it isn't yet, and returns whether it wrote anything and
    /// what's wrong.
    pub fn flush(&mut self, doc: &mut Document) -> (bool, Vec<BindError>) {
        if !self.named && !self.asks {
            return (false, Vec::new());
        }
        let mut wrong = Vec::new();
        // Binding a page writes every value it shows.
        let first = self.bound.is_none();
        if first {
            let root = doc.tree().root();
            let bound = self.model.bind(&mut self.binds, doc, root);
            self.bound = Some(bound.bindings);
            wrong = bound.errors;
        }
        let wrote = self.binds.flush(doc) > 0 || first;
        wrong.append(&mut self.model.take_problems());
        (wrote, wrong)
    }
}

fn to_data(json: Json) -> Data {
    match json {
        Json::Null => Data::Null,
        Json::Bool(b) => Data::Bool(b),
        Json::Number(n) => Data::Num(n.as_f64().unwrap_or(f64::NAN)),
        Json::String(s) => Data::Str(s),
        Json::Array(all) => Data::List(all.into_iter().map(to_data).collect()),
        Json::Object(fields) => Data::Map(fields.into_iter().map(|(n, v)| (n, to_data(v))).collect()),
    }
}

fn to_json(data: &Data) -> Json {
    match data {
        Data::Null => Json::Null,
        Data::Bool(b) => Json::Bool(*b),
        Data::Num(n) => serde_json::Number::from_f64(*n).map_or(Json::Null, Json::Number),
        Data::Str(s) => Json::String(s.clone()),
        Data::List(all) => Json::Array(all.iter().map(to_json).collect()),
        Data::Map(fields) => Json::Object(fields.iter().map(|(n, v)| (n.clone(), to_json(v))).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::document::Key;
    use ruin::dom::NodeKind;
    use ruin::{Input, NodeId, User, Viewport};

    const SHOP: &str = r#"<p id="gold">{{gold}} g</p>
        <ul><li data-for="item in shop">{{item.name}}<button data-on-activated="buy(item.id, item.name)">Buy</button></li></ul>"#;

    fn update(doc: &mut Document) {
        doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
    }

    fn shown(doc: &Document, node: NodeId) -> String {
        let tree = doc.tree();
        let texts = tree.children(node).filter_map(|n| match &tree.get(n)?.kind {
            NodeKind::Text(text) => Some(text.to_string()),
            _ => None,
        });
        texts.collect()
    }

    #[test]
    fn a_page_shows_the_games_values_and_calls_its_handler() {
        let mut doc = Document::from_html("shop", SHOP);
        let mut data = PageData::default();
        data.set("gold", "25").expect("a value");
        data.set("shop", r#"[{"id": 7, "name": "Lamp"}, {"id": 9, "name": "\"Map\""}]"#)
            .expect("a list");
        assert!(data.handler("buy"));
        let (wrote, problems) = data.flush(&mut doc);
        assert!(wrote && problems.is_empty());
        update(&mut doc);
        let gold = doc.element_by_id("gold").expect("#gold");
        assert_eq!(shown(&doc, gold), "25 g");

        // Tab to the second button, and press it.
        for key in [Key::Tab, Key::Tab, Key::Enter] {
            for down in [true, false] {
                doc.input(
                    User::FIRST,
                    Input::Nav {
                        key,
                        down,
                        shift: false,
                    },
                );
            }
        }
        assert_eq!(
            data.take_events(&doc),
            [("buy".to_owned(), r#"[9.0,"\"Map\""]"#.to_owned())]
        );
        assert!(data.take_events(&doc).is_empty());

        data.set("gold", "13").expect("a value");
        data.flush(&mut doc);
        assert_eq!(shown(&doc, gold), "13 g");
        assert_eq!(data.get("gold", Some(&doc)), "13.0");
        assert!(!data.flush(&mut doc).0);
    }

    #[test]
    fn a_value_the_user_changed_is_there_before_the_next_frame() {
        let mut doc = Document::from_html(
            "sound",
            r#"<input id="volume" type="range" min="0" max="100" data-value="volume" data-on-edited="heard()">
               <input type="range" data-value="nobody_set_this">"#,
        );
        let mut data = PageData::default();
        data.set("volume", "50").expect("a value");
        assert!(data.handler("heard"));
        data.flush(&mut doc);
        update(&mut doc);

        let volume = doc.element_by_id("volume").expect("#volume");
        let at = doc.drawn_rect(volume).expect("a slider");
        let pointer = ruin::Pointer::mouse(at.right() - 1.0, at.y + at.h / 2.0);
        let button = ruin::Button::Primary;
        doc.input(User::FIRST, Input::PointerDown { pointer, button });
        assert_eq!(data.get("volume", Some(&doc)), "100.0");
        // Its handler is still called, once, with the next frame's.
        assert_eq!(data.take_events(&doc), [("heard".to_owned(), "[]".to_owned())]);
        assert!(data.take_events(&doc).is_empty());

        assert_eq!(
            data.get("nobody_set_this", Some(&doc)),
            "",
            "a name is the game's to give"
        );
    }

    #[test]
    fn a_page_nothing_is_set_for_is_translated() {
        let mut doc = Document::from_html("menu", r#"<p id="hi" data-t="hi">Hello</p>"#);
        let hi = doc.element_by_id("hi").expect("#hi");
        let mut data = PageData::default();
        let language = Rc::new(RefCell::new("de"));
        let now = language.clone();
        data.translate(move |t| Some(format!("{}:{}", now.borrow(), t.source?)));
        data.open(&doc);
        assert!(data.asks() && data.flush(&mut doc).0);
        assert_eq!(shown(&doc, hi), "de:Hello");
        *language.borrow_mut() = "fr";
        assert!(!data.flush(&mut doc).0);
        data.language_changed();
        assert!(data.flush(&mut doc).0);
        assert_eq!(shown(&doc, hi), "fr:Hello");

        data.open(&Document::from_html("plain", "<p>Hello</p>"));
        assert!(!data.asks());
    }

    #[test]
    fn what_cant_be_set_says_why() {
        let mut data = PageData::default();
        assert!(data.set("gold", "{").is_err());
        assert!(data.set("my gold", "1").is_err());
        assert!(!data.handler("t"));
        assert_eq!(data.get("gold", None), "");
    }
}
