//! The table in docs/design.md, written from the same list the tests build.

use std::fmt::Write;
use std::path::Path;

use super::{Row, Way, rows};

const START: &str = "<!-- controls: written by `RUIN_PARITY_WRITE=1 cargo test -p ruin-capi parity` -->\n";
const END: &str = "<!-- controls end -->\n";

/// The functions a front end has a row's controls in, as a cell.
fn cell<'a, F: 'a>(ways: impl Iterator<Item = &'a Way<F>>) -> String {
    let mut names: Vec<&str> = Vec::new();
    let mut written = false;
    for way in ways {
        if let Way::Has(all, _) | Way::Off(all) = way {
            written |= all.is_empty();
            for name in *all {
                if !names.contains(name) {
                    names.push(name);
                }
            }
        }
    }
    if names.is_empty() {
        // `ui!` needs no word for what's a tag already.
        return if written { "a tag, as it is" } else { "—" }.to_owned();
    }
    names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ")
}

/// Whether no front end has any of `row` yet.
fn planned(row: &Row) -> bool {
    row.parts.iter().all(|p| {
        matches!(
            (&p.im, &p.widgets, &p.markup, &p.c),
            (Way::No(_), Way::No(_), Way::No(_), Way::No(_))
        )
    })
}

fn table(rows: &[Row]) -> String {
    let mut out = String::from("| Control | `ruin::im` | `ruin::widgets` | `ui!` | C | What it does | Next |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | --- |\n");
    for row in rows {
        let im = cell(row.parts.iter().map(|p| &p.im));
        let widgets = cell(row.parts.iter().map(|p| &p.widgets));
        let markup = cell(row.parts.iter().map(|p| &p.markup));
        let c = cell(row.parts.iter().map(|p| &p.c));
        let line = [row.name, &im, &widgets, &markup, &c, row.about, row.next].join(" | ");
        assert_eq!(line.matches(" | ").count(), 6, "a cell has a bar in it: {line}");
        _ = writeln!(out, "| {line} |");
    }
    out.push_str("\nWhat one of them lacks, and why:\n\n");
    for row in rows.iter().filter(|r| !planned(r)) {
        for part in &row.parts {
            let mut lacks = String::new();
            let mut note = |front: &str, why: Option<&str>| {
                if let Some(why) = why {
                    let sep = if lacks.is_empty() { "" } else { "; " };
                    _ = write!(lacks, "{sep}{front}, {why}");
                }
            };
            note("`ruin::im`", why(&part.im));
            note("`ruin::widgets`", why(&part.widgets));
            note("`ui!`", why(&part.markup));
            note("C", why(&part.c));
            if !lacks.is_empty() {
                _ = writeln!(out, "- **{}**: {lacks}.", part.what);
            }
        }
    }
    out
}

fn why<F>(way: &Way<F>) -> Option<&'static str> {
    match way {
        Way::Has(..) | Way::Off(_) => None,
        Way::No(why) => Some(why),
    }
}

#[test]
fn the_documents_table_is_this_list() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/design.md");
    let text = std::fs::read_to_string(&path).expect("docs/design.md");
    let text = text.replace("\r\n", "\n");
    let from = text.find(START).expect("where the table starts") + START.len();
    let to = from + text[from..].find(END).expect("where the table ends");
    let want = table(&rows::all());
    if text[from..to] == want {
        return;
    }
    if std::env::var_os("RUIN_PARITY_WRITE").is_some() {
        std::fs::write(&path, format!("{}{want}{}", &text[..from], &text[to..])).expect("docs/design.md");
        return;
    }
    panic!(
        "the table of controls in docs/design.md is out of date: run `RUIN_PARITY_WRITE=1 cargo test -p ruin-capi \
         parity` and commit it"
    );
}
