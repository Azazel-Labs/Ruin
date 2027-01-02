//! The lines that stay at the top of an editor while what's in them scrolls past: the function and the block that what's on
//! screen is in. Which they are follows VS Code's `stickyScrollController.ts`, where they're called sticky scroll.

use super::Editor;
use super::folds::Source;

/// A line that stays at the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Heading {
    pub(crate) line: usize,
    /// The line after the last one that's in it, such as the one with its closing bracket.
    pub(crate) end: usize,
}

/// Those at a place that an editor is scrolled to, from the top.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Headings {
    pub(crate) lines: Vec<Heading>,
    /// How far up the last of them is pushed by the end of what it's for, in pixels.
    pub(crate) up: f32,
}

impl Editor {
    /// The lines that stay at the top, when an editor with lines `height` tall is scrolled down by `top`. There are `most` at
    /// most.
    pub(crate) fn headings(&self, top: f32, height: f32, most: usize) -> Headings {
        let mut out = Headings::default();
        if most == 0 || height <= 0.0 {
            return out;
        }
        let seen = self.folds.seen(&self.text);
        let first = self.line_on_row((top / height) as usize);
        // Where each of those that the next one is in ends.
        let mut within: Vec<usize> = Vec::new();
        let mut skipped = None;
        for region in &self.folds.regions {
            if region.source != Source::Found || region.last < first || skipped.is_some_and(|last| region.first <= last)
            {
                continue;
            }
            // It's as if what goes on to the end of the text had no end.
            if region.last + 1 >= self.text.line_count() {
                skipped = Some(region.last);
                continue;
            }
            while within.last().is_some_and(|&last| last < region.first) {
                within.pop();
            }
            let above = within.len() as f32 * height;
            within.push(region.last);
            if seen.is_hidden(region.first) {
                continue;
            }
            let begins = seen.row(region.first) as f32 * height - top;
            if begins >= most as f32 * height {
                break;
            }
            let ends = (seen.row(region.last) + 1) as f32 * height - top;
            if above > begins && above < ends {
                out.lines.push(Heading {
                    line: region.first,
                    end: region.last + 1,
                });
                if above + height > ends {
                    out.up = above + height - ends;
                }
                if out.lines.len() == most {
                    break;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::code::json::Json;
    use crate::code::{Editor, Extensions, FoldWith, Tabs};

    fn number(json: &Json) -> f64 {
        match json {
            Json::Number(n) => *n,
            other => panic!("not a number: {other:?}"),
        }
    }

    fn lines(json: &Json) -> Vec<usize> {
        json.list().iter().map(|n| number(n) as usize).collect()
    }

    /// All but the last of them.
    fn pop((mut lines, mut ends, _): (Vec<usize>, Vec<usize>, f64)) -> (Vec<usize>, Vec<usize>, f64) {
        lines.pop();
        ends.pop();
        (lines, ends, 0.0)
    }

    /// Scrolls to where `conform/code/monaco/record.mjs --what view` scrolled Monaco, and compares the lines at the top.
    /// `RUIN_MONACO_VIEW` names another recording, such as a longer one.
    #[test]
    fn they_are_those_that_monaco_has() {
        let recording = match std::env::var("RUIN_MONACO_VIEW") {
            Ok(path) => std::fs::read_to_string(path).unwrap(),
            Err(_) => include_str!("../../../../../conform/code/monaco/view.json").to_owned(),
        };
        let mut extensions = Extensions::new();
        let rules =
            r##"{"folding": {"markers": {"start": "^\\s*//\\s*#region\\b", "end": "^\\s*//\\s*#endregion\\b"}}}"##;
        extensions.add_rules("marked", rules).unwrap();
        let (mut count, mut wrong) = (0, Vec::new());
        for (i, case) in Json::read(&recording).unwrap().list().iter().enumerate() {
            let mut editor = Editor::new(case.text_of("text").unwrap());
            let tabs = Tabs {
                width: 2,
                ..editor.tabs()
            };
            editor.set_tabs(tabs);
            assert!(!editor.set_language(&extensions, "marked").failed());
            for line in lines(case.get("closed").unwrap()) {
                assert!(
                    editor.toggle_fold(line, FoldWith::Alone).changed(),
                    "case {i}: line {line}"
                );
            }
            let of = |name| number(case.get(name).unwrap());
            let most = (of("most") as usize).min((of("tall") / 20.0 * 0.25).round() as usize);
            for place in case.get("places").unwrap().list() {
                let [top, starts, ends, up] = place.list() else {
                    panic!("{place:?}")
                };
                let found = editor.headings(number(top) as f32, 20.0, most);
                let mut found: (Vec<usize>, Vec<usize>, f64) = (
                    found.lines.iter().map(|h| h.line).collect(),
                    found.lines.iter().map(|h| h.end).collect(),
                    found.up.into(),
                );
                let mut expected = (lines(starts), lines(ends), number(up));
                // Monaco also has one that was pushed up all the way, which nobody sees.
                if expected.2 == 20.0 {
                    expected = pop(expected);
                }
                // And it takes one away as the last line in it starts to leave, when the next one's begin right after it.
                if found.2 > 0.0
                    && found.0.len() > expected.0.len()
                    && editor.fold_at(*found.1.last().unwrap()).is_some()
                {
                    found = pop(found);
                }
                count += 1;
                // With room for none Monaco has no limit.
                if most > 0 && found != expected {
                    wrong.push(format!("case {i} at {top:?}: {found:?} and not {expected:?}"));
                }
            }
        }
        assert!(count > 0);
        assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    }
}
