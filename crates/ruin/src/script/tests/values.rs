//! Values scripts give the page's markup.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

/// A runtime for `text/x-give`: each line of a block, `name value`, gives markup a number, and `name a,b` a list of
/// records with a `name`. `fn name 3` names a function that answers three times its argument, and `on name` a handler
/// that sets `n` to its argument. An `activated` anywhere adds one to `n`, and what the user edits is logged.
#[derive(Default)]
struct Give {
    log: Rc<RefCell<Vec<String>>>,
}

fn parse_value(text: &str) -> Value {
    match text.parse::<f64>() {
        Ok(n) => n.into(),
        Err(_) if text.contains(',') => {
            let row = |t: &str| Value::map([("name", t.into())]);
            Value::List(text.split(',').map(row).collect())
        }
        Err(_) => text.into(),
    }
}

impl Runtime for Give {
    fn load(&mut self, cx: &mut Cx<'_>, block: &Block) -> Result<(), ScriptError> {
        for line in block.text.lines() {
            let Some((name, value)) = line.trim().split_once(' ') else {
                continue;
            };
            let known = match (name, value.split_once(' ')) {
                ("fn", Some((name, _))) => cx.function(name, Some(1)),
                ("on", None) => cx.handler(value, None),
                _ => cx.set(name, parse_value(value)),
            };
            if !known {
                self.log.borrow_mut().push(format!("refused {name}"));
            }
        }
        let root = cx.doc.tree().root();
        cx.on(root, "activated");
        Ok(())
    }

    fn event(&mut self, cx: &mut Cx<'_>, _: &Block, _: ListenerId, _: &Event) -> Result<(), ScriptError> {
        let n = cx
            .value("n")
            .map_or(0.0, |n| n.with(|n| if let Value::Num(n) = n { *n } else { 0.0 }));
        cx.set("n", n + 1.0);
        self.log
            .borrow_mut()
            .push(format!("event, unread {}", cx.is_read("unread")));
        Ok(())
    }

    fn call(&mut self, block: &Block, name: &str, args: &[Value]) -> Result<Value, ScriptError> {
        self.log.borrow_mut().push(format!("{name} {args:?}"));
        let by = block
            .text
            .lines()
            .find_map(|l| l.strip_prefix("fn ")?.strip_prefix(name));
        match (args, by.and_then(|by| by.trim().parse::<f64>().ok())) {
            ([Value::Num(n)], Some(by)) => Ok((n * by).into()),
            ([Value::List(l)], _) => Ok((l.len() as f64).into()),
            _ => Err(ScriptError::at("no number", 2, 3)),
        }
    }

    fn handle(&mut self, cx: &mut Cx<'_>, _: &Block, name: &str, args: &[Value]) -> Result<(), ScriptError> {
        self.log.borrow_mut().push(format!("{name} {args:?}"));
        let Some(n) = args.first() else {
            return Err(ScriptError::at("nothing given", 4, 1));
        };
        cx.set("n", n.clone());
        Ok(())
    }

    fn edited(&mut self, _: &Block, name: &str, value: &Value) {
        self.log.borrow_mut().push(format!("{name} is {value:?}"));
    }
}

fn start(html: &str) -> (Document, Scripts, Rc<RefCell<Vec<String>>>) {
    let mut doc = Document::from_html("page.html", html);
    doc.update(VIEW);
    let mut scripts = Scripts::new();
    let give = Give::default();
    let log = give.log.clone();
    scripts.register(&["text/x-give"], give);
    scripts.start(&mut doc, Path::new("."));
    (doc, scripts, log)
}

fn shown(doc: &Document, id: &str) -> String {
    let n = doc.element_by_id(id).unwrap();
    let text = doc.tree().descendants(n).filter_map(|c| doc.tree().get(c)?.text());
    text.collect()
}

const PAGE: &str =
    "<button id=go>Go</button><p id=n>{{n}}</p><ul id=xs>{{for x in xs}}<li>{{x.name}};</li>{{/for}}</ul>
<script type=text/x-give id=b>
n 3
xs a,b
unread 1
</script>";

#[test]
fn a_page_shows_what_scripts_give_it() {
    let (mut doc, mut s, log) = start(PAGE);
    assert_eq!(s.take_problems(), []);
    assert_eq!((shown(&doc, "n"), shown(&doc, "xs")), ("3".into(), "a;b;".into()));

    let go = doc.element_by_id("go").unwrap();
    doc.focus(User::FIRST, Some(go), FocusFrom::Keyboard);
    for down in [true, false] {
        let key = Key::Enter;
        doc.input(
            User::FIRST,
            Input::Nav {
                key,
                down,
                shift: false,
            },
        );
    }
    s.dispatch(&mut doc);
    assert_eq!(shown(&doc, "n"), "4", "in the same frame");
    assert_eq!(*log.borrow(), ["event, unread false"]);
}

#[test]
fn new_code_takes_away_what_it_no_longer_gives() {
    let (mut doc, mut s, _) = start(PAGE);
    let key = BlockKey::Id("b".into());
    assert!(s.reload(&mut doc, &key, "n 7"));
    assert_eq!((shown(&doc, "n"), shown(&doc, "xs")), ("7".into(), "".into()));
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].code, "script-binding");
    assert!(problems[0].message.contains("`xs`"), "{problems:?}");

    assert!(s.reload(&mut doc, &key, "n 8\nxs c,d"));
    assert_eq!((shown(&doc, "n"), shown(&doc, "xs")), ("8".into(), "c;d;".into()));
    assert_eq!(s.take_problems(), []);
}

#[test]
fn a_page_opened_again_is_bound_again() {
    let (mut doc, mut s, _) = start(PAGE);
    let mut new = Document::from_html("page.html", &PAGE.replace("n 3", "n 5"));
    new.update(VIEW);
    s.reopen(&mut doc, &mut new, Path::new("."));
    assert_eq!(s.take_problems(), []);
    assert_eq!((shown(&new, "n"), shown(&new, "xs")), ("5".into(), "a;b;".into()));
}

#[test]
fn what_a_user_types_in_an_item_goes_back_as_the_list() {
    let (mut doc, mut s, log) = start(
        "{{for x, i in xs}}<input id=\"{{'f' + i}}\" value='{{x.name}}'>{{/for}}<script type=text/x-give>\nxs a,b\n</script>",
    );
    let field = doc.element_by_id("f1").unwrap();
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    doc.input(User::FIRST, Input::Text("!"));
    s.dispatch(&mut doc);
    assert_eq!(s.take_problems(), []);
    let typed = log.borrow().join("");
    assert!(typed.starts_with("xs is List") && typed.contains("\"b!\""), "{typed}");
}

#[test]
fn what_a_user_types_goes_back_to_the_script() {
    let (mut doc, mut s, log) =
        start("<input id=f value='{{who}}'><p id=p>{{who}}</p><script type=text/x-give>\nwho Ada\n</script>");
    let field = doc.element_by_id("f").unwrap();
    assert_eq!(doc.value(field), Some("Ada"));
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    doc.input(User::FIRST, Input::Text("!"));
    s.dispatch(&mut doc);
    assert_eq!(*log.borrow(), ["who is Str(\"Ada!\")"]);
    assert_eq!(shown(&doc, "p"), "Ada!");
    doc.update(VIEW);
    s.dispatch(&mut doc);
    assert_eq!(log.borrow().len(), 1, "told once");
}

#[test]
fn markup_calls_a_scripts_functions_and_handlers() {
    let (mut doc, mut s, log) = start(
        "<p id=p>{{triple(n)}} {{count(xs)}} {{triple('x')}}</p><button id=b on:activated='{{pick(n + 1)}}'></button>
<button id=c on:activated='{{pick()}}'></button><script type=text/x-give id=s>
n 2
xs a,b
fn triple 3
fn count 0
on pick
fn round 1
</script>",
    );
    assert_eq!(shown(&doc, "p"), "6 2 ");
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    let failed = "page.html:1:9: `triple` failed: no number (line 2, column 3)";
    assert_eq!(
        (problems[0].code, problems[0].message.as_str()),
        ("script-binding", failed)
    );
    let list = "List([Map([(\"name\", Str(\"a\"))]), Map([(\"name\", Str(\"b\"))])])";
    let calls = [
        "triple [Num(2.0)]".to_owned(),
        format!("count [{list}]"),
        "triple [Str(\"x\")]".into(),
    ];
    assert_eq!(
        log.take(),
        [&["refused fn".to_owned()][..], &calls].concat(),
        "Ruin's own `round` stays"
    );

    let mut activate = |s: &mut Scripts, id: &str| {
        press(&mut doc, s, id);
        shown(&doc, "p")
    };
    assert_eq!(activate(&mut s, "b"), "12 2 ");
    // The element's handler, then listeners, then the page: the list is as it was, and isn't counted again.
    assert_eq!(
        log.take(),
        ["pick [Num(3.0)]", "event, unread false", "triple [Num(4.0)]"]
    );
    activate(&mut s, "c");
    let problems = s.take_problems();
    assert_eq!(
        (problems.len(), problems[0].code, problems[0].line),
        (1, "script-error", Some(4))
    );

    // New code answers again, and what it doesn't name is gone.
    log.take();
    assert!(s.reload(&mut doc, &BlockKey::Id("s".into()), "n 2\nxs a\nfn triple 4"));
    assert_eq!(shown(&doc, "p"), "8  ");
    let problems: Vec<String> = s.take_problems().into_iter().map(|p| p.message).collect();
    assert!(
        problems.iter().any(|p| p.contains("a function named `count`")),
        "{problems:?}"
    );
}

#[test]
fn a_host_names_its_own_values_for_the_same_page() {
    let html = "<p id=p>{{n}} {{gold}}</p><script type=text/x-give>\nn 1\ngold 2\n</script>";
    let mut doc = Document::from_html("page.html", html);
    let mut s = Scripts::new();
    let give = Give::default();
    let log = give.log.clone();
    s.register(&["text/x-give"], give);
    let gold = s.bindings().var(50u32);
    s.model().value("gold", &gold);
    s.start(&mut doc, Path::new("."));
    assert_eq!(shown(&doc, "p"), "1 50");
    assert_eq!(*log.borrow(), ["refused gold"], "a script can't take the host's name");
    gold.set(60);
    s.tick(&mut doc, 0.1);
    assert_eq!(shown(&doc, "p"), "1 60");
}

#[test]
fn a_page_nothing_gives_a_value_stays_as_its_written() {
    let (doc, mut s, _) = start("<p id=p>{{n}}</p><script type=text/x-give></script>");
    assert_eq!(shown(&doc, "p"), "{{n}}");
    assert_eq!(s.take_problems(), []);
}
