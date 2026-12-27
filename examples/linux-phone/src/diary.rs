//! What the app keeps, and the page that shows it.

use ruin::Document;
use ruin::bind::{Bindings, Model, Record, Value, Var};
use ruin::document::EventKind;

/// The app's id, which its `.desktop` file is named after.
pub const APP_ID: &str = "org.example.Plot14";

const BEDS: [&str; 3] = ["beans", "squash", "beets"];

struct Note {
    text: String,
    day: String,
}

impl Record for Note {
    fn field(&self, name: &str) -> Option<Value> {
        match name {
            "text" => Some(self.text.as_str().into()),
            "day" => Some(self.day.as_str().into()),
            _ => None,
        }
    }
}

/// The page, with the phone's own look.
pub fn page() -> Document {
    let mut doc = Document::from_html("page.html", include_str!("../page.html"));
    // The page's one link is `ruin:native`, which Ruin has.
    doc.load_links_with(|href| Err(format!("{href} isn't in the app")));
    doc.set_event_log(true);
    doc
}

pub struct Diary {
    binds: Bindings,
    done: Var<usize>,
    code: Var<String>,
    hint: Var<String>,
}

impl Diary {
    pub fn new(doc: &mut Document) -> Diary {
        let mut binds = Bindings::new();
        let done = binds.var(1);
        let (code, note) = (binds.var(String::new()), binds.var(String::new()));
        let hint = binds.var(String::new());
        let entry = |text: &str, day: &str| Note {
            text: text.to_owned(),
            day: day.to_owned(),
        };
        let notes = binds.var(vec![
            entry("The first beans are up. Slugs found two of them.", "Tuesday"),
            entry("Swapped a tray of leeks for Imre's spare netting.", "Sunday"),
            entry("Dug over the bottom bed. Four buckets of stones!", "Saturday"),
        ]);
        let model = Model::new(&binds);
        model
            .value("done", &done)
            .value("code", &code)
            .value("hint", &hint)
            .value("note", &note);
        model.list("notes", &notes);
        model.handler("add", {
            let (note, notes) = (note.clone(), notes.clone());
            move || {
                let text = note.get().trim().to_owned();
                if !text.is_empty() {
                    notes.update(|n| {
                        n.insert(
                            0,
                            Note {
                                text,
                                day: "Today".to_owned(),
                            },
                        )
                    });
                    note.set(String::new());
                }
            }
        });
        let root = doc.tree().root();
        for problem in model.bind(&mut binds, doc, root).errors {
            eprintln!("{problem}");
        }
        let mut diary = Diary {
            binds,
            done,
            code,
            hint,
        };
        diary.update(doc);
        diary
    }

    /// Takes in what was tapped and typed since the last call.
    pub fn update(&mut self, doc: &mut Document) {
        self.binds.take_events(doc, doc.events());
        if doc.events().iter().any(|e| e.kind == EventKind::Edited) {
            let on = |id: &str| doc.element_by_id(id).and_then(|n| doc.checked(n)) == Some(true);
            self.done.set(BEDS.into_iter().filter(|id| on(id)).count());
        }
        let digits = self.code.get().chars().filter(char::is_ascii_digit).count();
        self.hint.set(match digits {
            0 => "Kept on this phone alone.".to_owned(),
            4 if self.code.get().len() == 4 => "That's a whole code.".to_owned(),
            _ => "A padlock has 4 digits.".to_owned(),
        });
        self.binds.flush(doc);
    }
}
