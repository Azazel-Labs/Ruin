//! `ruin upgrade`: changes a project's files where a release gave something another name. It shows what it would do, does
//! it when it's told to, and lists what it can't be sure of. What each release changed is in `rules.txt`, which
//! `scripts/changes.py` makes of the breaking notes. None of it is in the library.

use std::fmt::Write as _;
use std::path::Path;
use std::process::ExitCode;

mod addresses;
mod answers;
mod bindings;
mod cargo;
mod code;
mod controls;
mod css;
pub(crate) mod files;
mod markup;
mod old_names;
mod rules;
#[cfg(test)]
mod tests;

pub(crate) use old_names::old_names;

use cargo::shown;
use code::Language;
use controls::Controls;
use css::{Css, Found, What};
use files::{File, Holds, Project};
use rules::{Kind, Rule, Version, version};

const RULES: &str = include_str!("rules.txt");

/// This command's Ruin.
fn this() -> Version {
    let v = env!("CARGO_PKG_VERSION");
    version(v.split('-').next().unwrap_or(v)).expect("Ruin's own version")
}

/// `text` with the changes made.
fn apply(text: &str, found: &[Found]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (span, new) in changes(found) {
        out += &text[at..span.start];
        out += new;
        at = span.end;
    }
    out + &text[at..]
}

/// The changes in `found`, in order. Where two are on one place only the first is, and the next run finds the other.
fn changes(found: &[Found]) -> Vec<(std::ops::Range<usize>, &str)> {
    let mut all: Vec<_> = (found.iter())
        .filter_map(|f| match &f.what {
            What::Change(new) => Some((f.span.clone(), &**new)),
            What::Left(_) | What::Note(_) => None,
        })
        .collect();
    all.sort_by_key(|(span, _)| span.start);
    let mut end = 0;
    all.retain(|(span, _)| {
        let free = span.start >= end;
        if free {
            end = span.end;
        }
        free
    });
    all
}

/// What there is to do in one file.
struct Edit<'a> {
    file: &'a File,
    found: Vec<Found>,
}

/// Looks through all of `project` for what `rules` change, to go from it to the Ruin `ruin`.
fn look<'a>(project: &'a Project, rules: &[Rule], ruin: Version) -> Vec<Edit<'a>> {
    let mut controls = Controls::default();
    let mut links = addresses::Links::default();
    for File { path, holds, text, .. } in &project.files {
        controls.mentions(text);
        match holds {
            Holds::Html => {
                links.add(path, text);
                markup::controls(text, &mut controls);
            }
            Holds::Code(lang) => {
                // `ui!` is written as markup.
                if *lang == Language::Rust {
                    markup::controls(text, &mut controls);
                }
                code::markup_in(text, *lang, |t| markup::controls(t, &mut controls));
            }
            Holds::Css | Holds::Cargo | Holds::Nothing => {}
        }
    }
    let moved = rules
        .iter()
        .any(|r| r.kind == Kind::With && r.old == rules::LINKED_ADDRESSES);
    let mut out = Vec::new();
    for file in &project.files {
        let (text, mut found) = (&*file.text, Vec::new());
        match file.holds {
            Holds::Html => {
                markup::find(text, 0, rules, &controls, &mut found);
                if bindings::enabled(rules) {
                    bindings::find(text, text, 0, None, &mut found);
                }
            }
            Holds::Css => {
                let css = Css {
                    rules,
                    controls: &controls,
                    at: 0,
                    in_code: false,
                };
                css.find(text, &mut found);
                if moved {
                    links.find(&file.path, text, Path::is_file, &mut found);
                }
            }
            Holds::Code(lang) => code::find(text, 0, lang, rules, &controls, &mut found),
            Holds::Cargo => cargo::find(text, ruin, &mut found),
            Holds::Nothing => {}
        }
        if !found.is_empty() {
            found.sort_by_key(|f| f.span.start);
            out.push(Edit { file, found });
        }
    }
    out
}

fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

/// The lines that an edit changes, before and after.
fn show(edit: &Edit<'_>, out: &mut String) {
    let (name, old) = (&edit.file.name, &*edit.file.text);
    let all = changes(&edit.found);
    let mut i = 0;
    while i < all.len() {
        let from = old[..all[i].0.start].rfind('\n').map_or(0, |k| k + 1);
        // The changes that share this line, or lines that a change runs over.
        let (mut to, mut j) = (from, i);
        while j < all.len() && (j == i || all[j].0.start < to) {
            let end = all[j].0.end;
            to = to.max(old[end..].find('\n').map_or(old.len(), |k| end + k));
            j += 1;
        }
        let these: Vec<Found> = (all[i..j].iter())
            .map(|(span, new)| Found {
                span: span.start - from..span.end - from,
                what: What::Change((*new).into()),
            })
            .collect();
        _ = writeln!(out, "{name}:{}", line_of(old, from));
        for l in old[from..to].lines() {
            _ = writeln!(out, "  - {}", l.trim());
        }
        for l in apply(&old[from..to], &these).lines() {
            _ = writeln!(out, "  + {}", l.trim());
        }
        out.push('\n');
        i = j;
    }
}

/// Things to say, each once, with the places it's about.
#[derive(Default)]
struct Said(Vec<(String, Vec<String>)>);

impl Said {
    fn add(&mut self, what: &str, place: String) {
        let at = self.0.iter().position(|(w, _)| w == what).unwrap_or_else(|| {
            self.0.push((what.into(), Vec::new()));
            self.0.len() - 1
        });
        let places = &mut self.0[at].1;
        // Two selectors of one list, for the same reason.
        if !places.contains(&place) {
            places.push(place);
        }
    }

    fn places(&self) -> usize {
        self.0.iter().map(|(_, places)| places.len()).sum()
    }

    fn write(&self, title: &str, out: &mut String) {
        if self.0.is_empty() {
            return;
        }
        _ = writeln!(out, "{title}\n");
        for (what, places) in &self.0 {
            let mut chars = what.chars();
            let first = chars.next().map(|c| c.to_ascii_uppercase());
            _ = writeln!(
                out,
                "- {}{}.",
                first.unwrap_or(' '),
                chars.as_str().trim_end_matches('.')
            );
            for place in places {
                _ = writeln!(out, "    {place}");
            }
        }
        out.push('\n');
    }
}

/// What `edits` do, and what's left, as text; and how many changes there are.
fn report(project: &Project, edits: &[Edit<'_>], rules: &[Rule], out: &mut String) -> usize {
    let (mut left, mut notes) = (Said::default(), Said::default());
    let (mut count, mut files) = (0, 0);
    for edit in edits {
        show(edit, out);
        let n = changes(&edit.found).len();
        count += n;
        files += usize::from(n > 0);
        for f in &edit.found {
            let place = || format!("{}:{}", edit.file.name, line_of(&edit.file.text, f.span.start));
            match &f.what {
                What::Change(_) => {}
                What::Note(what) => notes.add(what, place()),
                What::Left(why) => left.add(why, place()),
            }
        }
    }
    for r in rules.iter().filter(|r| r.kind == Kind::Files) {
        let ending = format!(".{}", r.old);
        let mut there = project.files.iter().filter(|f| f.name.ends_with(&ending));
        if let Some(first) = there.next() {
            let more = match there.count() {
                0 => first.name.clone(),
                n => format!("{} and {n} more", first.name),
            };
            left.add(r.new, more);
        }
    }
    notes.write("Look at these once they're changed:", out);
    left.write("Left for you:", out);
    if !project.own.is_empty() {
        _ = writeln!(out, "Ruin's own, so take the new release's in place of them:\n");
        for own in &project.own {
            _ = writeln!(out, "    {own}");
        }
        out.push('\n');
    }
    if !project.unread.is_empty() {
        _ = writeln!(out, "Not read, as they aren't UTF-8 text:\n");
        for name in &project.unread {
            _ = writeln!(out, "    {name}");
        }
        out.push('\n');
    }
    let s = crate::s;
    _ = write!(
        out,
        "{count} change{} in {files} file{}, and {} place{} left for you. ",
        s(count),
        s(files),
        left.places(),
        s(left.places())
    );
    count
}

/// Writes the changed files, and returns what went wrong with each that couldn't be.
fn write(edits: &[Edit<'_>]) -> Vec<String> {
    let mut wrong = Vec::new();
    for Edit { file, found } in edits.iter().filter(|e| !changes(&e.found).is_empty()) {
        // Someone may have saved it since it was read.
        match std::fs::read(&file.path) {
            Ok(now) if now == file.text.as_bytes() => {
                if let Err(e) = std::fs::write(&file.path, apply(&file.text, found)) {
                    wrong.push(format!("{}: {e}", file.name));
                }
            }
            Ok(_) => wrong.push(format!("{}: it changed while this ran", file.name)),
            Err(e) => wrong.push(format!("{}: {e}", file.name)),
        }
    }
    wrong
}

/// `ruin upgrade [folder] [--from VERSION] [--write]`.
pub(crate) fn run(root: Option<&Path>, from: Option<&str>, writes: bool) -> Result<ExitCode, String> {
    let root = root.unwrap_or(Path::new("."));
    let from = match from {
        Some(v) => {
            Some(version(v).ok_or_else(|| format!("bad --from `{v}`: expected a version of Ruin, such as 0.220"))?)
        }
        None => None,
    };
    if !root.is_dir() {
        return Err(format!("{} isn't a folder: give upgrade a project's", root.display()));
    }
    let ruin = this();
    let project = Project::read(root);
    let mut out = String::new();
    // A project that asks for this one already may have been moved to it by hand, with its old names in it.
    let known = from.or(project.version.filter(|v| *v < ruin));
    let rules = rules::rules(RULES, known)?;
    _ = match (known, project.version) {
        (Some(v), _) => writeln!(out, "From Ruin {} to {}\n", shown(v), shown(ruin)),
        (None, Some(v)) => writeln!(
            out,
            "This project asks for Ruin {}, so this looks for what any release changed. `--from 0.220` would look from there on.\n",
            shown(v)
        ),
        (None, None) => writeln!(
            out,
            "To Ruin {}. Nothing here says which Ruin this project uses, so this looks for what any release changed. `--from \
             0.220` would look from there on.\n",
            shown(ruin)
        ),
    };
    let edits = look(&project, &rules, ruin);
    let count = report(&project, &edits, &rules, &mut out);
    print!("{out}");
    let code = project
        .files
        .iter()
        .any(|f| matches!(f.holds, Holds::Code(_) | Holds::Cargo));
    let mut done = ExitCode::SUCCESS;
    if count == 0 {
        println!();
    } else if writes {
        let wrong = write(&edits);
        if wrong.is_empty() {
            println!("They're written.");
        } else {
            println!(
                "These couldn't be written, and the rest are:\n\n    {}\n",
                wrong.join("\n    ")
            );
            done = ExitCode::FAILURE;
        }
    } else {
        println!("Nothing is written yet.");
        println!("\nTo make the changes, run it again with --write.");
        if !project.git {
            println!("There's no git here to take them back with, so copy the folder first.");
        }
    }
    if code {
        println!(
            "\nThis changes names. What else is different in code, your compiler finds, and the changelog explains:\n\
             https://github.com/Azazel-Labs/Ruin/blob/v{}/CHANGELOG.md",
            shown(ruin)
        );
    }
    Ok(done)
}
