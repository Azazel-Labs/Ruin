//! `ruin messages`: what a game's pages ask a translator for, as a template that translation tools read.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ruin::Document;
use ruin::bind::{Message, Model};

use crate::{Args, help};

/// A message, with every place it's asked for.
#[derive(Debug, PartialEq)]
struct Entry {
    /// `key`, or `key.attribute`.
    name: String,
    source: Option<String>,
    plural: Option<String>,
    args: Vec<String>,
    places: Vec<String>,
}

/// `ruin messages`.
pub(crate) fn run(args: &Args) -> Result<ExitCode, String> {
    let from = args
        .page
        .as_ref()
        .ok_or_else(|| help::mistake("messages", "messages needs a page, or a folder of them"))?;
    let entries = gather(from).map_err(|e| format!("can't read {}: {e}", from.display()))?;
    for problem in said_twice(&entries) {
        eprintln!("ruin: {problem}");
    }
    let text = if args.json { json(&entries) } else { pot(&entries) };
    match &args.out {
        Some(out) => {
            std::fs::write(out, text).map_err(|e| format!("can't write {}: {e}", out.display()))?;
            println!("wrote {} ({} messages)", out.display(), entries.len());
        }
        None => print!("{text}"),
    }
    Ok(ExitCode::SUCCESS)
}

/// The messages of the page `from`, or of the pages in it and its folders, each once, in the pages' order.
fn gather(from: &Path) -> std::io::Result<Vec<Entry>> {
    let mut pages = Vec::new();
    if from.is_dir() {
        find(from, &mut pages)?;
        pages.sort();
    } else {
        pages.push(from.to_owned());
    }
    let mut entries = Vec::new();
    for page in pages {
        let doc = Document::open(&page)?;
        // The same on every computer: from the folder, with `/`.
        let name = match page.strip_prefix(from) {
            Ok(inside) if !inside.as_os_str().is_empty() => inside.to_string_lossy().replace('\\', "/"),
            _ => page.file_name().unwrap_or_default().to_string_lossy().into_owned(),
        };
        for m in Model::messages(&doc, doc.tree().root()) {
            add(&mut entries, m, &name);
        }
    }
    Ok(entries)
}

fn find(dir: &Path, pages: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            find(&path, pages)?;
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("html")) {
            pages.push(path);
        }
    }
    Ok(())
}

fn add(entries: &mut Vec<Entry>, m: Message, page: &str) {
    let mut at = m.place.rsplitn(3, ':');
    let (_, line) = (at.next(), at.next());
    let place = match line {
        Some(line) => format!("{page}:{line}"),
        None => page.to_owned(),
    };
    let name = match m.attribute {
        Some(attribute) => format!("{}.{attribute}", m.key),
        None => m.key,
    };
    // One that has no words of its own is the one that has.
    let same = entries.iter_mut().find(|e| {
        e.name == name && ((&e.source, &e.plural) == (&m.source, &m.plural) || e.source.is_none() || m.source.is_none())
    });
    let Some(e) = same else {
        entries.push(Entry {
            name,
            source: m.source,
            plural: m.plural,
            args: m.args,
            places: vec![place],
        });
        return;
    };
    if e.source.is_none() {
        (e.source, e.plural) = (m.source, m.plural);
    }
    for arg in m.args {
        if !e.args.contains(&arg) {
            e.args.push(arg);
        }
    }
    if !e.places.contains(&place) {
        e.places.push(place);
    }
}

/// The messages whose pages say them in different words, of which a translator can only give one.
fn said_twice(entries: &[Entry]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        if let Some(first) = entries[..i].iter().find(|f| f.name == e.name) {
            out.push(format!(
                "`{}` is \"{}\" at {} and \"{}\" at {}: give one of them another key",
                e.name,
                first.source.as_deref().unwrap_or_default(),
                first.places[0],
                e.source.as_deref().unwrap_or_default(),
                e.places[0]
            ));
        }
    }
    out
}

/// A gettext template, which Poedit, Weblate, Crowdin, Godot and Unreal's own tools read: the key is the context, and the
/// page's own words are what's translated.
fn pot(entries: &[Entry]) -> String {
    let mut out = String::from(
        "msgid \"\"\nmsgstr \"\"\n\"MIME-Version: 1.0\\n\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\
         \"Content-Transfer-Encoding: 8bit\\n\"\n",
    );
    for e in entries {
        out.push('\n');
        if !e.args.is_empty() {
            let names: Vec<_> = e.args.iter().map(|a| format!("{{{a}}}")).collect();
            _ = writeln!(out, "#. Values: {}", names.join(", "));
        }
        for place in &e.places {
            _ = writeln!(out, "#: {place}");
        }
        if !e.args.is_empty() {
            out.push_str("#, python-brace-format\n");
        }
        _ = writeln!(out, "msgctxt {}", quoted(&e.name));
        _ = writeln!(out, "msgid {}", quoted(e.source.as_deref().unwrap_or(&e.name)));
        match &e.plural {
            Some(plural) => _ = writeln!(out, "msgid_plural {}\nmsgstr[0] \"\"\nmsgstr[1] \"\"", quoted(plural)),
            None => out.push_str("msgstr \"\"\n"),
        }
    }
    out
}

fn json(entries: &[Entry]) -> String {
    let list = |items: &[String]| items.iter().map(|s| quoted(s)).collect::<Vec<_>>().join(", ");
    let entries: Vec<_> = entries
        .iter()
        .map(|e| {
            format!(
                "  {{ \"key\": {}, \"source\": {}, \"plural\": {}, \"args\": [{}], \"places\": [{}] }}",
                quoted(&e.name),
                e.source.as_deref().map_or("null".into(), quoted),
                e.plural.as_deref().map_or("null".into(), quoted),
                list(&e.args),
                list(&e.places)
            )
        })
        .collect();
    match entries.is_empty() {
        true => "[]\n".into(),
        false => format!("[\n{}\n]\n", entries.join(",\n")),
    }
}

/// `text` in quotes, as both gettext and JSON have it.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c < ' ' => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(pages: &[(&str, &str)]) -> Vec<Entry> {
        let mut entries = Vec::new();
        for (name, html) in pages {
            let doc = Document::from_html(name, html);
            for m in Model::messages(&doc, doc.tree().root()) {
                add(&mut entries, m, name);
            }
        }
        entries
    }

    #[test]
    fn a_folders_messages_are_a_template_for_translators() {
        let entries = entries(&[
            (
                "menu.html",
                "<h1 data-t=hold>Hold {{used}} of {{size}}</h1>\n<p data-t=quit>Say \"quit\"</p>",
            ),
            (
                "ui/pause.html",
                "<p data-t=quit>Say \"quit\"</p><input title=Find data-attr-title=\"t_attr('find', 'title')\">\
                 <p>{{t('bare')}}</p>{{t('coins', '{count} coin', plural: '{count} coins', count: gold)}}",
            ),
        ]);
        assert!(said_twice(&entries).is_empty());
        let pot = pot(&entries);
        let (_, body) = pot.split_once("8bit\\n\"\n").unwrap();
        assert_eq!(
            body,
            r##"
#. Values: {used}, {size}
#: menu.html:1
#, python-brace-format
msgctxt "hold"
msgid "Hold {used} of {size}"
msgstr ""

#: menu.html:2
#: ui/pause.html:1
msgctxt "quit"
msgid "Say \"quit\""
msgstr ""

#: ui/pause.html:1
msgctxt "find.title"
msgid "Find"
msgstr ""

#: ui/pause.html:1
msgctxt "bare"
msgid "bare"
msgstr ""

#. Values: {count}
#: ui/pause.html:1
#, python-brace-format
msgctxt "coins"
msgid "{count} coin"
msgid_plural "{count} coins"
msgstr[0] ""
msgstr[1] ""
"##
        );
        assert!(json(&entries).contains(
            r#"{ "key": "quit", "source": "Say \"quit\"", "plural": null, "args": [], "places": ["menu.html:2", "ui/pause.html:1"] },"#
        ));
        assert!(json(&entries).contains(r#"{ "key": "bare", "source": null,"#));
    }

    #[test]
    fn a_key_said_two_ways_is_told_of() {
        let entries = entries(&[(
            "a.html",
            "<p>{{t('go')}}</p><p data-t=go>Go</p>\n<p data-t=go>Start</p>",
        )]);
        assert_eq!(entries.len(), 2, "one without words is one with them: {entries:?}");
        assert_eq!(
            said_twice(&entries),
            ["`go` is \"Go\" at a.html:1 and \"Start\" at a.html:2: give one of them another key"]
        );
    }
}
