//! What goes to the clipboard, and what comes from it.

use super::Editor;
use super::operation::{Deed, Doing, Stops};
use super::text::{Edit, Place, Selection, Side, plain};

/// What was copied: the text for the clipboard, and what pasting it in an editor goes by.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Copied {
    /// All of it, its lines ending as the document's do.
    pub text: String,
    /// What each of several cursors had, so that as many cursors get one each.
    pub pieces: Vec<String>,
    /// It's the line of a cursor with nothing selected, which is pasted above the line that the cursor is then on.
    pub line: bool,
}

/// Text from somewhere else.
impl From<&str> for Copied {
    fn from(text: &str) -> Copied {
        Copied {
            text: text.to_owned(),
            ..Copied::default()
        }
    }
}

impl Editor {
    /// What the cursors have selected and, for those with nothing selected, their lines.
    pub fn copy(&self) -> Copied {
        let selections = self.in_order();
        let lines = selections.iter().any(Selection::is_empty);
        let end = self.text.line_end().text();
        let mut pieces = Vec::with_capacity(selections.len());
        for (i, selection) in selections.iter().enumerate() {
            let line = selection.start().line;
            if !selection.is_empty() {
                pieces.push(self.text.slice(selection.range()).replace('\n', end));
            } else if !(i > 0 && selections[i - 1].start().line == line) {
                pieces.push(format!("{}{end}", self.text.line(line)));
            }
        }
        Copied {
            // A line has its end already, but VS Code ends it once more when there are several.
            text: pieces.join(end),
            pieces: if pieces.len() > 1 { pieces } else { Vec::new() },
            line: lines && selections.len() == 1,
        }
    }

    /// Takes out what [`copy`](Self::copy) gives.
    pub fn cut(&mut self) -> Copied {
        self.check_suggestions();
        let copied = self.copy();
        // The line that the last cursor with nothing selected took.
        let mut taken = None;
        let deeds = self.each_in_order(|editor, selection| {
            if !selection.is_empty() {
                return Deed::replace(selection.range(), "");
            }
            let line = selection.caret.line;
            let (start, end) = (Place::new(line, 0), editor.text.end_of(line));
            let range = if line + 1 < editor.text.line_count() {
                start..Place::new(line + 1, 0)
            } else if line > 0 && taken != Some(line) {
                editor.text.end_of(line - 1)..end
            } else {
                start..end
            };
            taken = Some(range.end.line);
            Deed::replace(range, "")
        });
        let before = self.cursors[0].selection();
        self.perform(deeds, Doing::Other, Stops::Both);
        self.settle();
        self.suggest_after(before, "");
        copied
    }

    /// Puts in what was copied, here or elsewhere (`"text".into()`).
    pub fn paste(&mut self, copied: &Copied) {
        let text = plain(&copied.text);
        let count = self.cursors.len();
        let each: Vec<String> = if count < 2 || copied.line {
            Vec::new()
        } else if copied.pieces.len() == count {
            copied.pieces.iter().map(|piece| plain(piece).into_owned()).collect()
        } else {
            text.strip_suffix('\n')
                .unwrap_or(&text)
                .split('\n')
                .map(str::to_owned)
                .collect()
        };
        let mut starts = Vec::new();
        let deeds = if each.len() == count {
            let mut each = each.into_iter();
            self.each_in_order(|_, selection| Deed::replace(selection.range(), each.next().unwrap_or_default()))
        } else {
            // Above the line, when it is one and nothing is selected.
            let mut above = copied.line && text.find('\n') == text.len().checked_sub(1);
            self.each(|_, selection| {
                above &= selection.is_empty();
                if above {
                    let start = Place::new(selection.caret.line, 0);
                    starts.push(start);
                    let edits = vec![Edit::insert(start, text.clone())];
                    return Deed::around(selection, edits).keep(selection, Some(Side::After));
                }
                Deed::replace(selection.range(), text.clone())
            })
        };
        self.above_snippet(&starts, |editor| {
            editor.perform(deeds, Doing::Other, Stops::Both);
        });
        self.settle();
        self.close_suggestions();
        self.offer_choice();
    }
}
