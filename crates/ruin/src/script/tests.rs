use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use crate::document::{Document, FocusFrom, Input, Key, User, Viewport};

use super::*;

mod values;

/// What a handler does.
#[derive(Clone, Debug)]
enum Action {
    Bump(String),
    Say(String, String),
}

/// A runtime for `text/x-steps`, a language of one command a line:
///
/// - `say <id> <words>` sets an element's text as the block loads;
/// - `on <id> <event> bump <target>` counts the event, showing the count in `target`;
/// - `on <id> <event> say <target> <words>` sets `target`'s text on the event.
///
/// Its state across reloads is the count.
#[derive(Default)]
struct Steps {
    count: HashMap<BlockKey, i64>,
    handlers: HashMap<ListenerId, Action>,
    log: Rc<RefCell<Vec<String>>>,
}

enum Line<'a> {
    Say(&'a str, String),
    On(&'a str, &'a str, Action),
}

fn parse(text: &str) -> Result<Vec<Line<'_>>, ScriptError> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let at = |m: &str| ScriptError::at(m, i as u32 + 1, 1);
        match words.as_slice() {
            [] => {}
            ["say", id, rest @ ..] => out.push(Line::Say(id, rest.join(" "))),
            ["on", id, event, "bump", target] => out.push(Line::On(id, event, Action::Bump(target.to_string()))),
            ["on", id, event, "say", target, rest @ ..] => {
                out.push(Line::On(id, event, Action::Say(target.to_string(), rest.join(" "))))
            }
            _ => return Err(at(&format!("can't read `{line}`"))),
        }
    }
    Ok(out)
}

fn set(doc: &mut Document, id: &str, text: &str) {
    if let Some(n) = doc.element_by_id(id) {
        doc.set_text(n, text);
    }
}

impl Runtime for Steps {
    fn check(&mut self, block: &Block) -> Result<(), ScriptError> {
        parse(&block.text).map(|_| ())
    }

    fn load(&mut self, cx: &mut Cx<'_>, block: &Block) -> Result<(), ScriptError> {
        self.log
            .borrow_mut()
            .push(format!("load {:?} {}", block.key, block.generation));
        // Everything but the saved state starts over.
        self.count.entry(block.key.clone()).or_insert(0);
        let mut first_error = None;
        for (i, line) in block.text.lines().enumerate() {
            match parse(line) {
                Ok(lines) => {
                    for l in lines {
                        match l {
                            Line::Say(id, words) => set(cx.doc, id, &words),
                            Line::On(id, event, action) => {
                                let node = cx.doc.element_by_id(id).ok_or_else(|| ScriptError::new("no element"))?;
                                let listener = cx.on(node, event).ok_or_else(|| ScriptError::new("bad event"))?;
                                self.handlers.insert(listener, action);
                            }
                        }
                    }
                }
                Err(_) => {
                    first_error = Some(ScriptError::at(format!("can't read `{line}`"), i as u32 + 1, 1));
                    break;
                }
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    fn event(&mut self, cx: &mut Cx<'_>, block: &Block, listener: ListenerId, _: &Event) -> Result<(), ScriptError> {
        match self.handlers.get(&listener).cloned() {
            Some(Action::Bump(target)) => {
                let n = self.count.entry(block.key.clone()).or_default();
                *n += 1;
                let shown = n.to_string();
                set(cx.doc, &target, &shown);
            }
            Some(Action::Say(target, words)) => set(cx.doc, &target, &words),
            None => panic!("an event reached a listener the runtime doesn't know"),
        }
        Ok(())
    }

    fn save(&mut self, block: &Block) -> Option<Value> {
        Some(Value::Num(*self.count.get(&block.key)? as f64))
    }

    fn restore(&mut self, block: &Block, state: Value) {
        if let Value::Num(n) = state {
            self.count.insert(block.key.clone(), n as i64);
        }
    }

    fn unload(&mut self, _: &mut Cx<'_>, block: &Block) {
        self.count.remove(&block.key);
        self.log.borrow_mut().push(format!("unload {:?}", block.key));
    }
}

fn scripts() -> (Scripts, Rc<RefCell<Vec<String>>>) {
    let steps = Steps::default();
    let log = steps.log.clone();
    let mut s = Scripts::new();
    s.register(&["text/x-steps"], steps);
    (s, log)
}

pub(super) fn page(html: &str) -> Document {
    let mut doc = Document::from_html("page.html", html);
    doc.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    doc
}

pub(super) fn text(doc: &Document, id: &str) -> String {
    let n = doc.element_by_id(id).unwrap();
    doc.tree()
        .descendants(n)
        .filter_map(|c| doc.tree().get(c)?.text())
        .collect()
}

/// Presses `id` with Enter, gives the frame's events to the scripts, and updates.
pub(super) fn press(doc: &mut Document, scripts: &mut Scripts, id: &str) {
    let b = doc.element_by_id(id).unwrap();
    doc.focus(User::FIRST, Some(b), FocusFrom::Keyboard);
    doc.input(
        User::FIRST,
        Input::Nav {
            key: Key::Enter,
            down: true,
            shift: false,
        },
    );
    doc.input(
        User::FIRST,
        Input::Nav {
            key: Key::Enter,
            down: false,
            shift: false,
        },
    );
    scripts.dispatch(doc);
    doc.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
}

/// A directory of its own for a test's files.
fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ruin-script-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Writes a file, and moves its time on so a watcher sees the change however coarse the file system's clock.
fn write(path: &Path, text: &str, later: u64) {
    std::fs::write(path, text).unwrap();
    let t = SystemTime::now() + Duration::from_secs(later);
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(t)
        .unwrap();
}

#[test]
fn blocks_go_to_the_runtime_for_their_type() {
    let mut doc = page(
        "<p id=a>-</p><p id=b>-</p>\
         <script type='text/x-steps'>say a hello</script>\
         <script type='TEXT/X-Steps; version=2'>say b there</script>\
         <script type='text/lua'>print('no')</script>\
         <script type='text/lua'>print('still no')</script>\
         <script type='application/json' id=items>{\"sword\": 3}</script>",
    );
    let (mut s, _) = scripts();
    s.start(&mut doc, Path::new("."));
    assert_eq!((text(&doc, "a").as_str(), text(&doc, "b").as_str()), ("hello", "there"));
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].code, "script-no-runtime");
    assert!(problems[0].message.contains("text/lua") && problems[0].message.contains("text/x-steps"));
    let keys: Vec<&BlockKey> = s.blocks().map(|b| &b.key).collect();
    assert_eq!(
        keys,
        [
            &BlockKey::Nth {
                kind: "text/x-steps".into(),
                n: 0
            },
            &BlockKey::Nth {
                kind: "text/x-steps".into(),
                n: 1
            },
            &BlockKey::Nth {
                kind: "text/lua".into(),
                n: 0
            },
            &BlockKey::Nth {
                kind: "text/lua".into(),
                n: 1
            },
            &BlockKey::Id("items".into()),
        ]
    );
    assert_eq!(s.blocks().last().unwrap().text, "{\"sword\": 3}");
    assert!(!s.is_loaded(&BlockKey::Id("items".into())));
}

#[test]
fn types_compare_without_case_or_parameters() {
    assert_eq!(normalize(" Text/Lua ; version=5.4"), "text/lua");
    assert_eq!(normalize(""), "text/javascript");
    assert!(is_data("application/ld+json") && is_data("application/json") && !is_data("text/lua"));
    let (s, _) = scripts();
    assert!(s.runs("TEXT/x-steps;v=1") && !s.runs("text/lua"));
}

#[test]
fn events_reach_listeners_on_what_holds_their_element() {
    let mut doc = page(
        "<ul id=list><li><button id=go>Go</button></li></ul><p id=out>0</p>\
         <script type=text/x-steps>on list activated bump out</script>",
    );
    let (mut s, _) = scripts();
    s.start(&mut doc, Path::new("."));
    assert_eq!(s.listener_count(), 1);
    press(&mut doc, &mut s, "go");
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "2");
}

#[test]
fn an_edited_src_file_swaps_in_keeping_the_count() {
    let d = dir("src");
    let file = d.join("hud.steps");
    write(&file, "on go activated bump out\n", 0);
    let mut doc = page(
        "<h1 id=title>v1</h1><button id=go>Go</button><p id=out>0</p>\
         <script type=text/x-steps src=hud.steps></script>",
    );
    let (mut s, log) = scripts();
    s.start(&mut doc, &d);
    assert_eq!(s.files(), std::slice::from_ref(&file));
    press(&mut doc, &mut s, "go");
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "2");
    assert_eq!(s.poll_files(&mut doc), 0, "nothing changed yet");

    write(&file, "say title v2\non go activated bump out\n", 5);
    assert_eq!(s.poll_files(&mut doc), 1);
    assert_eq!(text(&doc, "title"), "v2");
    assert_eq!(s.listener_count(), 1, "the old code's listener went with it");
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "3", "the count carried over");
    assert_eq!(s.blocks().next().unwrap().generation, 2);
    let key = BlockKey::Src("hud.steps".into());
    assert_eq!(
        *log.borrow(),
        [
            format!("load {key:?} 1"),
            format!("unload {key:?}"),
            format!("load {key:?} 2")
        ]
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn code_the_runtime_refuses_leaves_the_old_running() {
    let mut doc = page(
        "<button id=go>Go</button><p id=out>0</p><script type=text/x-steps id=hud>on go activated bump out</script>",
    );
    let (mut s, _) = scripts();
    s.start(&mut doc, Path::new("."));
    press(&mut doc, &mut s, "go");
    let key = BlockKey::Id("hud".into());
    assert!(!s.reload(&mut doc, &key, "on go activated bump out\nfly to the moon"));
    let problems = s.take_problems();
    assert_eq!((problems[0].code, problems[0].line), ("script-error", Some(2)));
    assert!(s.is_loaded(&key));
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "2");

    assert!(s.reload(&mut doc, &key, "on go activated say out pushed"));
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "pushed");
}

#[test]
fn a_load_that_fails_drops_what_it_added_and_a_fix_loads() {
    let d = dir("fix");
    let file = d.join("menu.steps");
    write(&file, "on go activated bump out\nsay out\nbroken line here\n", 0);
    let mut doc = page("<button id=go>Go</button><p id=out>0</p><script type=text/x-steps src=menu.steps></script>");
    let (mut s, _) = scripts();
    s.start(&mut doc, &d);
    let key = BlockKey::Src("menu.steps".into());
    assert!(!s.is_loaded(&key));
    assert_eq!(s.listener_count(), 0);
    assert_eq!(s.take_problems()[0].line, Some(3));

    write(&file, "on go activated bump out\n", 5);
    assert_eq!(s.poll_files(&mut doc), 1);
    assert!(s.is_loaded(&key));
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "1");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_src_file_that_appears_later_loads() {
    let d = dir("late");
    let mut doc = page("<p id=out>0</p><script type=text/x-steps src=late.steps></script>");
    let (mut s, _) = scripts();
    s.start(&mut doc, &d);
    assert_eq!(s.take_problems()[0].code, "script-src");
    write(&d.join("late.steps"), "say out here", 5);
    assert_eq!(s.poll_files(&mut doc), 1);
    assert_eq!(text(&doc, "out"), "here");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_reopened_page_gets_its_blocks_state_by_key() {
    let html = |extra: &str| {
        format!(
            "<button id=go>Go</button><p id=out>0</p>{extra}\
             <script type=text/x-steps id=hud>on go activated bump out</script>\
             <script type=text/x-steps id=gone>say out ignored-later</script>"
        )
    };
    let mut old = page(&html(""));
    let (mut s, log) = scripts();
    s.start(&mut old, Path::new("."));
    press(&mut old, &mut s, "go");
    press(&mut old, &mut s, "go");

    // The page changed: a new heading, and the second block taken out.
    let mut new = page(
        "<h1>New</h1><button id=go>Go</button><p id=out>0</p>\
         <script type=text/x-steps id=hud>on go activated bump out</script>",
    );
    new.keep_state_from(&old);
    s.reopen(&mut old, &mut new, Path::new("."));
    assert_eq!(s.blocks().count(), 1);
    press(&mut new, &mut s, "go");
    assert_eq!(text(&new, "out"), "3");
    let log = log.borrow();
    assert!(
        log.contains(&format!("unload {:?}", BlockKey::Id("gone".into()))),
        "{log:?}"
    );
}

#[test]
fn a_game_keeps_script_state_in_its_own_saves() {
    let html =
        "<button id=go>Go</button><p id=out>0</p><script type=text/x-steps id=hud>on go activated bump out</script>";
    let mut doc = page(html);
    let (mut s, _) = scripts();
    s.start(&mut doc, Path::new("."));
    press(&mut doc, &mut s, "go");
    press(&mut doc, &mut s, "go");
    let saved = s.save_all();
    assert_eq!(saved, [(BlockKey::Id("hud".into()), Value::Num(2.0))]);

    // The game quits and starts again, then loads its save.
    let mut doc = page(html);
    let (mut s, _) = scripts();
    s.start(&mut doc, Path::new("."));
    s.restore_all(&mut doc, saved);
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "3");
}
