//! The smoke test: one quick run that touches most of Ruin, for CI to run on every push (the whole suite runs
//! nightly). `cargo test -p ruin --features wgpu,im,bind --test gpu_smoke` runs it.
//!
//! `smoke/everything.html` has a tile for each feature, and each tile says what it must look like (its size, its
//! place, colors at points, that it drew something; see the comment at its top). The test opens it, checks it
//! has no diagnostics, lets its animations run, hovers, clicks, types, tabs and scrolls it, then draws it on the
//! CPU and checks every tile, fails on any red pixel (what a broken feature leaves showing), and draws it on the
//! GPU, which must match the CPU at 1x and 2x. An immediate-mode UI is built, clicked and drawn the same way, and
//! with the feature `bind`, so is a page whose values, function and handler are the test's.
//! Every broken check is listed at once. The drawings are kept in `target/tmp/smoke`.
//!
//! Without a GPU (or a software rasterizer such as lavapipe or WARP) the GPU half says so and is skipped.

#[path = "common/mod.rs"]
mod common;

use ruin::Toward;
use std::path::Path;

use ruin::document::{
    Button, CueKind, Document, Event, EventKind, FallbackFont, FocusFrom, Image, Input, Key, KeyEvent, KeyOutcome,
    KeyboardLayout, KeyboardMode, LookChange, NodeId, PadAxis, PadButton, Pointer, Pointing, Rect, Swipe, TextMark,
    User, Viewport,
};

const USER: User = User::FIRST;

fn viewport() -> Viewport {
    Viewport {
        width: 1000.0,
        height: 750.0,
        auto_height: true,
    }
}

#[test]
fn everything() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gpu/smoke/everything.html");
    let mut doc = Document::open(&page).unwrap();
    // An element the app defines: filled in from its template, its own child where the slot is, styled by its sheet.
    let tag = ruin::document::ElementDef::new()
        .template("<b></b><slot></slot>")
        .css("my-tag { display: flex; width: 40px; height: 20px } my-tag b { width: 20px; height: 20px; background: #0000ff }");
    doc.define_element("my-tag", tag).unwrap();
    doc.claim_look("smoke-switch");
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts");
    for file in ["NotoSansArabic.ttf", "NotoSansHebrew.ttf"] {
        let bytes = std::fs::read(fonts.join(file)).unwrap();
        let font = FallbackFont::new(bytes);
        assert!(doc.add_fallback_font(&font), "{file}: not added");
    }
    let diagnostics = doc.diagnostics();
    assert!(
        diagnostics.is_empty(),
        "the smoke page has diagnostics:\n{}",
        doc.render_diagnostics(&diagnostics)
    );

    let mut failures = Vec::new();
    // The animations run to their ends, the infinite ones partway.
    tick(&mut doc, 0.0);
    tick(&mut doc, 2.0);
    drive(&mut doc, &mut failures);

    let frame = doc.frame(viewport());
    let cpu = doc.render(&frame, 1.0);
    let out = out_dir();
    save(&out.join("everything-cpu.png"), &cpu);
    check_tiles(&doc, &cpu, &mut failures);
    no_red(&doc, &cpu, "CPU", &mut failures);

    if let Some(mut gpu) = common::gpu() {
        let list = frame.display_list.scaled(1.0);
        let image = gpu
            .renderer
            .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        save(&out.join("everything-gpu.png"), &image);
        no_red(&doc, &image, "GPU", &mut failures);
        // Last: a parity failure panics with where its images are.
        report(failures);
        common::check("smoke", &cpu, &image, 1.0);
        common::compare("smoke", &mut doc, &mut gpu, viewport(), 2.0);
    } else {
        report(failures);
    }
}

/// A page blended in linear light: what's see-through is lighter than in a browser, while colors, gradients, blend
/// modes and filters are what they are in sRGB, on the CPU and the GPU.
#[test]
fn linear_light() {
    let html = r##"<html><head><style>
        body { margin: 0; background: #fff }
        i { position: absolute; top: 0; width: 40px; height: 40px }
        b { position: absolute; inset: 0; background: #000 }
    </style></head><body>
        <i style="left: 0; background: #336699"></i>
        <i style="left: 40px; background: rgb(0 0 0 / 0.5)"></i>
        <i style="left: 80px; opacity: 0.5; isolation: isolate"><b></b><b style="inset: 4px"></b></i>
        <i style="left: 120px; background: linear-gradient(90deg, #000 -1000px, #fff 1040px)"></i>
        <i style="left: 160px; background: #f00; filter: grayscale(1)"></i>
        <i style="left: 200px; background: #888"></i>
        <i style="left: 200px; background: #888; mix-blend-mode: multiply"></i>
        <i style="left: 240px; background: #000; mask: linear-gradient(#808080, #808080) luminance"></i>
        <i style="left: 280px; background: #000"><b style="background: rgb(255 255 255 / 0.5)"></b></i>
    </body></html>"##;
    // Each box's gray, by its place across: the first's is its red.
    let expected = [0x33, 187, 188, 128, 54, 73, 187, 188];
    let mut doc = Document::from_html("linear.html", html);
    let view = Viewport {
        width: 320.0,
        height: 40.0,
        auto_height: false,
    };
    let diagnostics = doc.diagnostics();
    assert!(diagnostics.is_empty(), "{}", doc.render_diagnostics(&diagnostics));
    let list = doc.frame(view).display_list.clone();
    let check = |by: &str, image: &Image| {
        save(&out_dir().join(format!("linear-{by}.png")), image);
        for (k, want) in expected.into_iter().enumerate() {
            let got = image.pixel(k as u32 * 40 + 20, 20);
            assert!(got[0].abs_diff(want) <= 1, "{by}: box {k} is {got:?}, not {want}");
        }
        assert_eq!(
            image.pixel(20, 20),
            [0x33, 0x66, 0x99, 255],
            "{by}: a color as it's written"
        );
    };
    let blend = ruin::paint::Blend::Linear;
    let cpu = ruin::paint::cpu::render_blended(&list, doc.engine_mut(), blend, &mut |_| None);
    check("cpu", &cpu);
    if let Some(mut gpu) = common::gpu_linear() {
        let image = gpu
            .renderer
            .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        check("gpu", &image);
    }
}

/// An immediate-mode UI: a window of widgets from `ruin::components`, built, clicked and drawn both ways.
#[test]
fn immediate_mode() {
    let mut doc = Document::new();
    let mut im = ruin::im::Context::new(&mut doc);
    let (mut clicks, mut vsync, mut volume, mut name) = (0, true, 0.25f32, String::from("smoke"));
    let mut at = [1.0f32, 2.0, 3.0];
    let mut toasts = ruin::im::Toasts::new();
    toasts.show(ruin::im::Toast::new("No signal").level(ruin::im::Level::Error));
    let mut build = |doc: &mut Document, im: &mut ruin::im::Context| {
        im.frame(doc, |ui| {
            let mut button = None;
            ui.window("Smoke", |ui| {
                ui.text(format_args!("clicked {clicks} times"));
                let b = ui.button("Click");
                if b.clicked() {
                    clicks += 1;
                }
                button = Some(b.node());
                ui.checkbox("Vsync", &mut vsync);
                ui.slider("Volume", &mut volume, 0.0..=1.0);
                ui.input_text("Name", &mut name);
                ui.progress(0.6);
                ui.separator();
                ui.props(|ui| {
                    ui.prop_or("Speed", &mut volume, &1.0, |ui, v| ui.slider("##speed", v, 0.0..=1.0));
                    ui.prop_group("Place", |ui| {
                        ui.inspect("At", &mut at);
                        ui.prop_wide(|ui| ui.button("Drop"));
                        ui.prop("Last", |ui| ui.text("row"));
                    });
                });
            });
            ui.toasts(&mut toasts);
            button.expect("the window was built")
        })
    };
    let viewport = Viewport {
        width: 480.0,
        height: 360.0,
        auto_height: false,
    };
    let button = build(&mut doc, &mut im);
    doc.update(viewport);
    let r = doc.drawn_rect(button).expect("the button is drawn");
    click(&mut doc, (r.x + r.w / 2.0, r.y + r.h / 2.0));
    // The toast has come in.
    doc.set_time(1.0);
    build(&mut doc, &mut im);
    doc.update(viewport);
    let problems = im.problems();
    assert!(problems.is_empty(), "immediate-mode problems: {problems:?}");
    assert_eq!(clicks, 1, "the click didn't reach the button");
    // The property grid's rows part at one divider, and every other one is striped, in its group or not.
    let named = |class: &str| {
        let (tree, atom) = (doc.tree(), doc.atoms().get(class).expect("the class is in use"));
        let has = move |&n: &NodeId| tree.element(n).is_some_and(|e| e.has_class(atom));
        tree.descendants(tree.root()).filter(has).collect::<Vec<_>>()
    };
    let parts: Vec<f32> = named("ru-divide")
        .iter()
        .map(|&n| doc.drawn_rect(n).expect("the divider is drawn").x)
        .collect();
    assert!(parts.len() == 3 && parts.iter().all(|&x| x == parts[0]), "{parts:?}");
    let toast = doc.drawn_rect(named("ru-toast")[0]).expect("the toast is drawn");
    assert_eq!(
        (toast.x + toast.w, toast.y + toast.h),
        (468.0, 348.0),
        "the toast's corner"
    );
    let (rows, striped) = (named("ru-prop"), named("alt"));
    assert_eq!(striped, [rows[1], rows[3]], "the stripes of {rows:?}");

    let frame = doc.frame(viewport);
    let cpu = doc.render(&frame, 1.0);
    save(&out_dir().join("immediate-cpu.png"), &cpu);
    let ink = ink(
        &cpu,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 480.0,
            h: 360.0,
        },
    );
    assert!(ink > 0.02, "the window drew almost nothing ({:.1}% ink)", ink * 100.0);
    if let Some(mut gpu) = common::gpu() {
        common::compare("smoke-immediate", &mut doc, &mut gpu, viewport, 1.0);
        common::compare("smoke-immediate", &mut doc, &mut gpu, viewport, 2.0);
    }
}

/// Values in markup: what a page's text, classes and lists read, with a function and a handler of the test's. Each box is
/// red until its binding says otherwise.
#[cfg(feature = "bind")]
#[test]
fn values_in_markup() {
    use ruin::bind::{Bindings, ComponentLibrary, Model};

    let mut doc = Document::from_html(
        "values.html",
        "<style>html { background: #fff } .t { height: 24px; margin: 8px; display: flex; gap: 4px }
         #frontend check-mark, step-button { display: flex; gap: 4px }
         i { display: block; width: 20px; height: 20px; background: #f00 } i.ok, i[data-own='{\"a\": 1}'] { background: #0a0 }
          b { display: block; width: 20px; height: 20px; background: #f00 }</style>
         <template name='check-mark'><slot></slot><i class:ok='{good}'></i></template>
         <link rel='components' href='step.html'>
         <main id=markup>
         <div class=t id=text>{word(count)} of {steps}</div>
         <div class=t id=if>{if count > 3}<i></i>{else if count == 2}<i class=ok></i>{else}<i></i>{/if}
           <i data-own='{raw}{\"a\": 1}{/raw}'></i><i class:ok='{json([count, null]) == \"[2,null]\"}'></i></div>
         <div class=t id=list>{for step, at in steps}<check-mark good='{step == at * 2}'/>{/for}</div>
         <div class=t id=handler><step-button bind:amount='{initial}' on:increment='{add($event)}'><span slot='label'>+</span></step-button><i class:ok='{count == 2 && initial == 5}'></i><em></em></div>
         <div class=t id=style><i style:background='{count == 2 && \"#0a0\"}' style:width='{count * 10 + \"px\"}'></i></div>
         </main><div class=t id=frontend></div>",
    );
    let viewport = Viewport {
        width: 300.0,
        height: 200.0,
        auto_height: false,
    };
    let mut binds = Bindings::new();
    doc.load_components("step.html", include_str!("smoke/step.html"));
    let (count, steps) = (binds.var(1u32), binds.var(vec![0u32, 5]));
    let model = Model::new(&binds);
    model
        .value("count", &count)
        .list("steps", &steps)
        .value("initial", &binds.var(0u32));
    model.function("word", |n: usize| ["none", "one", "two"][n]);
    let counter = count.clone();
    model.handler("add", move |n: u32| counter.update(|c| *c += n));
    let mut components = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let root = id(&doc, "markup");
    let errors = components.bind(&model, &mut binds, &mut doc, root).errors;
    assert!(errors.is_empty(), "{errors:?}");
    let host = doc
        .create_element(id(&doc, "frontend"), None, "check-mark", &[])
        .unwrap();
    components.show(&mut doc, host, &[("good", false.into())]).unwrap();
    let mark = doc.tree().node(host).last_child().unwrap();
    doc.update(viewport);

    let button = id(&doc, "step");
    let initial = id(&doc, "initial");
    doc.set_value(initial, "5");
    binds.take_events(&doc, &[Event::new(User::FIRST, initial, EventKind::Edited)]);
    assert_eq!(doc.text_content(button), "+");
    let at = center(&doc, button);
    click(&mut doc, at);
    binds.take_events(&doc, doc.events());
    steps.set(vec![0, 2, 4]);
    binds.flush(&mut doc);
    components
        .show_with(
            &mut doc,
            host,
            &[("good", true.into()), ("title", "Ready".into())],
            &[""],
            |_, doc, _, ui| {
                ui.text(doc, "+")?;
                Ok(())
            },
        )
        .unwrap();
    assert_eq!(doc.tree().node(host).last_child(), Some(mark));
    assert_eq!(doc.text_content(host), "+");
    doc.update(viewport);
    let text = first_text(&doc, id(&doc, "text"));
    assert_eq!(text, "two of 3");

    let frame = doc.frame(viewport);
    let cpu = doc.render(&frame, 1.0);
    save(&out_dir().join("values-cpu.png"), &cpu);
    let mut failures = Vec::new();
    no_red(&doc, &cpu, "CPU", &mut failures);
    let green = cpu.pixels.chunks(4).filter(|p| p[..3] == [0, 0xaa, 0]).count();
    if green < 9 * 20 * 20 {
        failures.push(format!("{green} green pixels, fewer than nine boxes of them"));
    }
    report(failures);
    if let Some(mut gpu) = common::gpu() {
        common::compare("smoke-values", &mut doc, &mut gpu, viewport, 1.0);
    }
}

/// The code editor, by a language and a theme as VS Code's extensions have them: each of the colors that the theme gives
/// shows once what it's for is there. Text that no rule colors is red.
#[cfg(feature = "code-editor")]
#[test]
fn a_code_editor() {
    use ruin::code::{Extensions, Place, Problem, Selection, Severity};
    use ruin::document::{FocusFrom, Input, KeyEvent};

    let package = r#"{"contributes": {
        "languages": [{"id": "smoke"}],
        "grammars": [{"language": "smoke", "scopeName": "source.smoke", "path": "grammar.json"}],
        "themes": [{"id": "Smoke", "uiTheme": "vs", "path": "theme.json"}]}}"#;
    let files = [
        (
            "grammar.json",
            r#"{"scopeName": "source.smoke", "patterns": [
                {"match": "\\blet\\b", "name": "keyword.smoke"}, {"match": "[^\\s]", "name": "other.smoke"}]}"#,
        ),
        (
            "theme.json",
            r##"{"colors": {"editor.background": "#ffffff", "editor.foreground": "#ff0000",
                "editor.selectionBackground": "#ffff00", "editorError.foreground": "#00aa00",
                "editorLineNumber.foreground": "#00aaaa", "editorLineNumber.activeForeground": "#00aaaa",
                "editorOverviewRuler.errorForeground": "#00aa00", "minimap.errorHighlight": "#00aa00",
                "minimap.selectionHighlight": "#ffff00"},
                "tokenColors": [{"scope": "keyword", "settings": {"foreground": "#0000ff"}},
                {"scope": "other", "settings": {"foreground": "#000000"}}]}"##,
        ),
    ];
    let mut extensions = Extensions::new();
    let read = |path: &str| files.iter().find(|(name, _)| *name == path).map(|f| f.1.to_owned());
    extensions.add(package, read).unwrap();

    let mut doc = Document::from_html(
        "code.html",
        "<style>html { background: #fff } code-editor { height: 180px }</style>
         <code-editor id=code language=smoke theme=Smoke>let a = 1;\n</code-editor>",
    );
    assert!(doc.set_code_extensions(extensions).changed());
    let code = id(&doc, "code");
    doc.focus(User::FIRST, Some(code), FocusFrom::Script);
    let end = Selection::at(Place::new(1, 0));
    doc.code_editor_mut(code).unwrap().set_selections([end]);
    for letter in "let b".chars() {
        let letter = letter.to_string();
        doc.input(User::FIRST, Input::Key(KeyEvent::down(&letter, "")));
        doc.input(User::FIRST, Input::Text(&letter));
    }
    let editor = doc.code_editor_mut(code).unwrap();
    assert_eq!(editor.text().to_string(), "let a = 1;\nlet b");
    let unused = Place::new(0, 4)..Place::new(0, 9);
    editor.set_problems([Problem::new(unused, Severity::Error, "nothing uses it")]);
    editor.set_selections([Selection::new(Place::new(1, 0), Place::new(1, 5))]);

    let viewport = Viewport {
        width: 400.0,
        height: 200.0,
        auto_height: false,
    };
    doc.update(viewport);
    let frame = doc.frame(viewport);
    let cpu = doc.render(&frame, 1.0);
    save(&out_dir().join("code-cpu.png"), &cpu);
    let mut failures = Vec::new();
    no_red(&doc, &cpu, "CPU", &mut failures);
    // In the text and not beside it, where the minimap and the scrollbar mark the same things.
    let text = |i: &usize| *i as u32 % cpu.width < 120;
    let (high, low) = (|c: u8| c > 170, |c: u8| c < 120);
    let blue = |p: &[u8]| high(p[2]) && low(p[0]) && low(p[1]);
    let yellow = |p: &[u8]| high(p[0]) && high(p[1]) && low(p[2]);
    let green = |p: &[u8]| p[1] > p[0].saturating_add(40) && p[1] > p[2].saturating_add(40);
    let teal = |p: &[u8]| low(p[0]) && p[1] > 140 && p[2] > 140;
    for (what, is, least) in [
        ("keywords", &blue as &dyn Fn(&[u8]) -> bool, 10),
        ("the selection", &yellow, 200),
        ("the line under a problem", &green, 20),
        ("line numbers", &teal, 4),
    ] {
        let pixels = cpu.pixels.chunks(4).enumerate().filter(|(i, _)| text(i));
        let drawn = pixels.filter(|(_, p)| is(p)).count();
        if drawn < least {
            failures.push(format!("{what}: {drawn} pixels in their color, fewer than {least}"));
        }
    }
    report(failures);
    if let Some(mut gpu) = common::gpu() {
        common::compare("smoke-code", &mut doc, &mut gpu, viewport, 1.0);
    }
}

/// Keep the interaction of slots, forwarded defaults and event payloads in
/// the hopper's quick checks as well as the more extensive binding tests.
#[cfg(feature = "bind")]
#[test]
fn components_keep_the_shown_player_and_the_action_together() {
    use ruin::bind::{ComponentLibrary, Data};

    let mut doc = Document::from_html(
        "picker.html",
        r#"
        <template name="x-badge">{nickname ?? '---'}</template>
        <template name="x-choice"><button id="pick" on:activated="{emit('pick', player)}"><slot>{caption ?? 'Pick'}</slot> {player.name}</button><x-badge nickname="{player.nickname}"/></template>
        <template name="x-picker">
            <x-choice player="{active ?? guest}" caption="{label}" on:pick="{emit('choose', $event.id)}">
                <slot></slot>
            </x-choice>
        </template>
        <x-picker id="picker"></x-picker>
    "#,
    );
    let mut components = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let host = id(&doc, "picker");
    let info = components.describe(&doc, "x-picker").unwrap();
    assert_eq!(info.required, ["guest"]);
    assert_eq!(info.optional, ["active", "label"]);
    let guest = Data::map([("id", 1.into()), ("name", "Guest".into())]);
    let active = Data::map([("id", 2.into()), ("name", "Ada".into())]);
    let mut button = None;
    for (selected, fill, text, chosen) in [
        (None, false, "Pick Guest", 1),
        (Some(active), true, "Use Ada", 2),
        (Some(Data::Null), false, "Pick Guest", 1),
    ] {
        let mut inputs = vec![("guest", guest.clone())];
        if let Some(player) = selected {
            inputs.push(("active", player));
        }
        let slots: &[&str] = if fill { &[""] } else { &[] };
        components
            .show_with(&mut doc, host, &inputs, slots, |_, doc, _, out| {
                out.text(doc, "Use")?;
                Ok(())
            })
            .unwrap();
        let pick = id(&doc, "pick");
        assert_eq!(*button.get_or_insert(pick), pick);
        assert_eq!(
            doc.text_content(pick).split_whitespace().collect::<Vec<_>>().join(" "),
            text
        );
        assert!(components.missing_inputs(host).is_empty());
        assert!(components.missing_fields(host).is_empty());
        let event = Event::new(USER, pick, EventKind::Activated);
        let actions = components.take_events_with_payload(&doc, &[event]);
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].0.host, host);
        assert_eq!(actions[0].0.name, "choose");
        assert_eq!(actions[0].1, Some(Data::from(chosen)));
    }
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[cfg(feature = "bind")]
fn first_text(doc: &Document, node: NodeId) -> String {
    let tree = doc.tree();
    tree.descendants(node).filter_map(|n| tree.get(n)?.text()).collect()
}

/// Every example page opens without a diagnostic and lays out and paints (not drawn: the nightly suite draws
/// them all on both renderers).
#[test]
fn examples_open_clean() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut pages: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    pages.sort();
    assert!(pages.len() > 20, "examples/ has {} pages", pages.len());
    let mut failures = Vec::new();
    for page in pages {
        let mut doc = Document::open(&page).unwrap();
        let diagnostics = doc.diagnostics();
        if !diagnostics.is_empty() {
            failures.push(doc.render_diagnostics(&diagnostics));
        }
        let frame = doc.frame(viewport());
        if frame.display_list.cmds.is_empty() {
            failures.push(format!("{}: painted nothing", page.display()));
        }
    }
    report(failures);
}

/// The README's first page is one Ruin reads whole, and it says how to open and check it.
#[test]
fn the_readmes_page_opens_clean_and_says_how() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md");
    let readme = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let (_, rest) = readme.split_once("```html\n").expect("a page in the README");
    let (page, after) = rest.split_once("```").unwrap();
    let mut doc = Document::from_html("README.md", page);
    let frame = doc.frame(viewport());
    let diagnostics = doc.diagnostics();
    assert!(diagnostics.is_empty(), "{}", doc.render_diagnostics(&diagnostics));
    assert!(!frame.display_list.cmds.is_empty(), "the README's page paints nothing");
    let (_, commands) = after.split_once("```sh\n").expect("commands after the page");
    let commands = commands.split_once("```").unwrap().0;
    for command in ["cargo install ruin ", "ruin view menu.html", "ruin check menu.html"] {
        assert!(commands.contains(command), "the README doesn't show `{command}`");
    }
}

/// Moves the page's clock to `seconds` and brings it up to date.
fn tick(doc: &mut Document, seconds: f64) {
    doc.set_time(seconds);
    doc.update(viewport());
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id)
        .unwrap_or_else(|| panic!("no #{id} on the smoke page"))
}

fn center(doc: &Document, node: NodeId) -> (f32, f32) {
    let r = doc.element_rect(node).expect("drawn");
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

fn click(doc: &mut Document, (x, y): (f32, f32)) {
    let pointer = Pointer::mouse(x, y);
    doc.input(USER, Input::PointerMove(pointer));
    let button = Button::Primary;
    doc.input(USER, Input::PointerDown { pointer, button });
    doc.input(USER, Input::PointerUp { pointer, button });
}

fn first_child(doc: &Document, node: NodeId) -> NodeId {
    doc.tree()
        .children(node)
        .find(|&c| doc.tree().element(c).is_some())
        .unwrap()
}

fn edit_name(doc: &mut Document, time: f64, fail: &mut dyn FnMut(String)) {
    let name = id(doc, "name");
    doc.focus(USER, Some(name), FocusFrom::Keyboard);
    doc.input(USER, Input::Text("smoke"));
    tick(doc, time);
    if doc.value(name) != Some("smoke") {
        fail(format!("#name: typed `smoke`, the field has {:?}", doc.value(name)));
    }
    for (letter, code, expected) in [("z", "KeyZ", ""), ("y", "KeyY", "smoke")] {
        let event = KeyEvent::down(letter, code).with_mods(ruin::Modifiers::CTRL);
        let out = doc.input(USER, Input::Key(event));
        tick(doc, time);
        if out.outcome != KeyOutcome::Edited(name) || doc.value(name) != Some(expected) {
            fail(format!("#name: Ctrl+{letter} left {:?}", doc.value(name)));
        }
    }
}

/// What smoke.rs does to the page, as a user would: each step checks what it can only see then.
fn drive(doc: &mut Document, failures: &mut Vec<String>) {
    let mut fail = |what: String| failures.push(what);
    let mut t = 2.0;

    // Typing into a text field.
    models(doc);
    voxels(doc);
    gizmo(doc);
    orbit(doc, &mut fail);
    t += 0.1;
    edit_name(doc, t, &mut fail);

    // A click on a label checks its checkbox, and the button logs its activation.
    doc.set_event_log(true);
    let label = id(doc, "click");
    let input = first_child(doc, label);
    click(doc, center(doc, label));
    tick(doc, t);
    if doc.checked(input) != Some(true) {
        fail("#click: clicking the label didn't check its checkbox".into());
    }
    let go = id(doc, "go");
    click(doc, center(doc, go));
    // Read between the input and the update, which starts the next frame's list.
    let activated = |e: &Event| e.node == go && matches!(e.kind, EventKind::Activated);
    if !doc.events().iter().any(activated) {
        fail("#go: a click logged no Activated event".into());
    }
    tick(doc, t);

    // An element of the app's own raises its own event, and a custom state restyles it (`:state(open)`).
    let dial = id(doc, "dial");
    if !doc.emit(USER, dial, "dial-turn", "1")
        || !doc
            .events()
            .iter()
            .any(|e| e.node == dial && matches!(&e.kind, EventKind::Custom { name, .. } if &**name == "dial-turn"))
    {
        fail("#dial: Document::emit logged no Custom event".into());
    }
    doc.set_custom_state(dial, "open", true);

    // A control the app draws: it's told of it, and its own pointer clicks it by name.
    let switch = id(doc, "host-switch");
    let told = |doc: &mut Document| {
        let changes = doc.take_look_changes().into_iter();
        let mut drawn = changes.filter_map(|c| match c {
            LookChange::Drawn(c) if c.node == switch => c.value,
            _ => None,
        });
        drawn.next_back()
    };
    if told(doc) != Some(0.0) {
        fail("#host-switch: the app wasn't told of an unchecked switch".into());
    }
    for what in [Pointing::Press(Button::Primary), Pointing::Release(Button::Primary)] {
        doc.point_on(USER, Some(switch), (0.5, 0.5), what);
    }
    doc.update(viewport());
    if told(doc) != Some(1.0) {
        fail("#host-switch: the app's click didn't check it, or it wasn't told".into());
    }
    tick(doc, t);

    // Hit testing: through `pointer-events: none`, and onto an SVG shape rather than its box.
    let under = id(doc, "under");
    let (x, y) = center(doc, under);
    if doc.hit_test(x, y) != Some(under) {
        fail("#under: hit testing didn't go through the `pointer-events: none` cover".into());
    }
    let svg = doc
        .element_rect(first_child(doc, id(doc, "svg")))
        .expect("the svg is drawn");
    let dot = id(doc, "dot");
    if doc.hit_test(svg.x + 70.0, svg.y + 24.0) != Some(dot) {
        fail("#dot: hit testing at the circle's center didn't find the circle".into());
    }
    if doc.hit_test(svg.x + 80.0, svg.y + 70.0) == Some(dot) {
        fail("#dot: hit testing outside the circle found it".into());
    }

    // A title bar the page draws moves its window, and the button on it doesn't.
    let bar = doc.element_rect(id(doc, "title-bar")).expect("the bar is laid out");
    let (x, y) = center(doc, id(doc, "window-button"));
    if !doc.window_drag_at(bar.x + 12.0, bar.y + 12.0) || doc.window_drag_at(x, y) {
        fail("#title-bar: `window-drag` doesn't move the window by the bar alone".into());
    }

    // A wheel over a snapping scroller settles on the next item.
    let scroller = id(doc, "scroller");
    let (x, y) = center(doc, scroller);
    doc.input(USER, Input::PointerMove(Pointer::mouse(x, y)));
    doc.input(USER, Input::Wheel { dx: 0.0, dy: 30.0 });
    for _ in 0..20 {
        t += 0.05;
        tick(doc, t);
    }
    let (_, sy) = doc.scroll_offset(scroller);
    if (sy - 48.0).abs() > 0.5 {
        fail(format!("#scroller: a 30px wheel should snap to 48, it's at {sy}"));
    }

    // A click on a carousel's ::scroll-button(right) goes on to the item after the one it starts at.
    let carousel = doc.element_rect(id(doc, "carousel")).expect("drawn");
    click(doc, (carousel.x + 56.0, carousel.y + 50.0));
    t += 0.05;
    tick(doc, t);

    // A click that animations wait for (event-trigger).
    click(doc, center(doc, id(doc, "event-triggers")));
    t += 0.05;
    tick(doc, t);

    // A key and a gamepad's button that press an element wherever the focus is (accesskey).
    doc.input(USER, Input::Key(KeyEvent::down("j", "KeyJ")));
    doc.access_key(
        USER,
        Input::Pad {
            button: PadButton::Select,
            down: true,
        },
    );
    t += 0.05;
    tick(doc, t);

    // A wheel over a scroller whose background scrolls with its content (background-attachment: local).
    let local = id(doc, "bg-local");
    let (x, y) = center(doc, local);
    doc.input(USER, Input::PointerMove(Pointer::mouse(x, y)));
    doc.input(USER, Input::Wheel { dx: 0.0, dy: 30.0 });
    for _ in 0..20 {
        t += 0.05;
        tick(doc, t);
    }
    if doc.scroll_offset(local).1 < 20.0 {
        fail(format!(
            "#bg-local: a 30px wheel left it at {}",
            doc.scroll_offset(local).1
        ));
    }

    // Hover, through a transition.
    let hover = id(doc, "hover");
    let (x, y) = center(doc, hover);
    doc.input(USER, Input::PointerMove(Pointer::mouse(x, y)));
    tick(doc, t);
    t += 0.5;
    tick(doc, t);
    if doc.hovered(USER) != Some(hover) {
        fail(format!("#hover: hovered is {:?}", doc.hovered(USER)));
    }

    // A focused field's caret is drawn in its `caret-color`.
    let field = id(doc, "td-caret-field");
    doc.focus(USER, Some(field), FocusFrom::Keyboard);
    tick(doc, t);
    let caret = doc.tree().descendants(field).find(|&n| {
        doc.tree()
            .element(n)
            .is_some_and(|e| doc.atoms().name(e.tag) == "ruin-caret")
    });
    match caret.and_then(|c| doc.drawn_rect(c)) {
        None => fail("#td-caret: the focused field has no caret".into()),
        Some(r) => {
            let frame = doc.frame(viewport());
            let image = doc.render(&frame, 1.0);
            let y = (r.y + r.h / 2.0) as u32;
            let green = (r.x.floor() as u32..(r.x + r.w).ceil() as u32 + 1).any(|x| {
                let i = ((y * image.width + x) * 4) as usize;
                let [red, green, blue] = [0, 1, 2].map(|c| image.pixels[i + c]);
                green > 0x60 && red < 0x50 && blue < 0x50
            });
            if !green {
                fail(format!(
                    "#td-caret: the caret at {r:?} isn't in the field's caret-color"
                ));
            }
        }
    }

    // Text that's found and highlighted, and text marked as misspelled: the tile's text is red until it is.
    let found = doc.find_text("MMMM");
    if !doc.set_highlight("smoke-found", &found).changed() {
        fail(format!("#marked: {found:?} aren't highlighted"));
    }
    let misspelled = doc.find_text("iiiiiiiii");
    if !doc.set_text_marks(TextMark::SpellingError, &misspelled).changed() {
        fail(format!("#marked: {misspelled:?} aren't marked"));
    }

    // Selected text in a field, and a placeholder, in the page's colors.
    let chooser = User::new(5).unwrap();
    let chosen = id(doc, "chosen-field");
    doc.focus(chooser, Some(chosen), FocusFrom::Keyboard);
    doc.select(chooser, 0, 4);
    tick(doc, t);
    for field in [chosen, id(doc, "empty-field")] {
        let r = doc.drawn_rect(field).expect("the field is drawn");
        let frame = doc.frame(viewport());
        let image = doc.render(&frame, 1.0);
        let green = (r.x as u32..(r.x + r.w) as u32).filter(|&x| {
            let [red, green, blue, _] = image.pixel(x, (r.y + r.h / 2.0) as u32);
            green > 0x90 && red < 0x20 && blue < 0x20
        });
        let green = green.count();
        if green < 30 {
            fail(format!(
                "#chosen: only {green} px of the field at {r:?} are in the page's color"
            ));
        }
    }

    // A second player's on-screen keyboard, laid out for a d-pad: South opens it, South types `e`, where it
    // starts, and East closes it. The tile turns green from the layout's name on the keyboard.
    let player = User::new(2).unwrap();
    let pad_field = id(doc, "pad-field");
    doc.set_keyboard_mode(player, KeyboardMode::OnScreen);
    doc.set_keyboard_layout(player, KeyboardLayout::Dpad);
    doc.focus(player, Some(pad_field), FocusFrom::Script);
    tick(doc, t);
    for button in [PadButton::South, PadButton::South, PadButton::East] {
        doc.input(player, Input::Pad { button, down: true });
        doc.input(player, Input::Pad { button, down: false });
        tick(doc, t);
    }
    if doc.value(pad_field) != Some("e") {
        fail(format!(
            "#pad-field: South twice on the d-pad keyboard typed {:?}, not `e`",
            doc.value(pad_field)
        ));
    }
    // Player 2's caret is red: leave the field so the drawing has none.
    doc.focus(player, None, FocusFrom::Script);
    tick(doc, t);

    // A finger that lies on a word selects it, with handles and a menu; the tile turns green from them. A fourth user,
    // whose Escape takes it all away again.
    let finger = User::new(4).unwrap();
    let r = doc.element_rect(id(doc, "touch-word")).expect("drawn");
    let pointer = Pointer::touch(9, r.x + 20.0, r.y + r.h / 2.0);
    let button = Button::Primary;
    doc.input(finger, Input::PointerDown { pointer, button });
    for _ in 0..12 {
        t += 0.05;
        tick(doc, t);
    }
    doc.input(finger, Input::PointerUp { pointer, button });
    tick(doc, t);
    if doc.page_selection(finger).as_deref() != Some("Marmalade") {
        fail(format!(
            "#touched: a long press selected {:?}",
            doc.page_selection(finger)
        ));
    }
    doc.input(finger, Input::Key(KeyEvent::down("Escape", "Escape")));
    tick(doc, t);

    // Two fingers on touch controls: one takes the stick to its right edge, the other holds a button. A fifth user, who
    // keeps them there for the drawing.
    let thumbs = User::new(5).unwrap();
    let (stick, south) = (
        center(doc, id(doc, "touch-stick")),
        center(doc, id(doc, "touch-button")),
    );
    for (finger, (x, y)) in [(1, stick), (2, south)] {
        let pointer = Pointer::touch(finger, x, y);
        doc.input(thumbs, Input::PointerDown { pointer, button });
    }
    doc.input(thumbs, Input::PointerMove(Pointer::touch(1, stick.0 + 30.0, stick.1)));
    tick(doc, t);
    let pad = doc.touch_pad(thumbs);
    if !pad.is_down(PadButton::South) || pad.axis(PadAxis::LeftX) != 1.0 {
        fail(format!("#touch-controls: two fingers made the gamepad {pad:?}"));
    }

    // A finger on a remote takes a slider from its middle to its end, then goes down from the first button to the last,
    // where it stays for the drawing. A seventh user.
    let couch = User::new(7).unwrap();
    let range = id(doc, "swipe-range");
    for (on, along) in [(range, true), (id(doc, "swipe-first"), false)] {
        doc.focus(couch, Some(on), FocusFrom::Keyboard);
        for k in 0..=20 {
            let to = -0.9 + 0.09 * k as f32;
            let at = if along { Swipe::at(to, 0.0) } else { Swipe::at(0.0, to) };
            doc.input(couch, Input::Swipe(at.with_time(f64::from(k))));
            if !along && doc.focused(couch) == Some(id(doc, "swipe-last")) {
                break;
            }
        }
        doc.input(couch, Input::Swipe(Swipe::lifted().with_time(30.0)));
        tick(doc, t);
    }
    if doc.focused(couch) != Some(id(doc, "swipe-last"))
        || doc.value(range).is_none_or(|v| v.parse::<f32>().unwrap() < 90.0)
    {
        fail(format!(
            "#swiped: swipes focused {:?} and set the slider to {:?}",
            doc.focused(couch),
            doc.value(range)
        ));
    }

    // Right from inside a navscope hits its wall: the focus stays, and :nav-blocked(right) shows it (checked on
    // the drawing), with one cue for the hit. A third user, whose focus nothing after moves.
    let waller = User::new(3).unwrap();
    let walled = id(doc, "walled-in");
    doc.focus(waller, Some(walled), FocusFrom::Keyboard);
    doc.set_cues(true);
    let r = doc.input(
        waller,
        Input::Nav {
            key: Key::Right,
            down: true,
            shift: false,
        },
    );
    doc.input(
        waller,
        Input::Nav {
            key: Key::Right,
            down: false,
            shift: false,
        },
    );
    tick(doc, t);
    if doc.focused(waller) != Some(walled) || !matches!(r.outcome, KeyOutcome::Blocked { wall: true, .. }) {
        fail(format!(
            "#walled-in: Right left {:?} focused, outcome {:?}",
            doc.focused(waller),
            r.outcome
        ));
    }
    let cues: Vec<_> = doc.take_cues().map(|c| c.kind).collect();
    if cues != [CueKind::Blocked { toward: Key::Right }] {
        fail(format!("#walled-in: Right into the wall cued {cues:?}"));
    }
    doc.set_cues(false);

    // Keyboard focus moves on, and :focus-visible shows it (checked on the drawing).
    let (first, second) = (id(doc, "first"), id(doc, "second"));
    doc.focus(USER, Some(first), FocusFrom::Keyboard);
    tick(doc, t);
    let next = doc.focus_next(USER, Toward::Next);
    tick(doc, t);
    if next != Some(second) || doc.focused(USER) != Some(second) {
        fail(format!("#first: Tab went to {next:?}, not #second"));
    }

    // A popover, over the tile that would clip it. After every press and Escape: one outside it closes it.
    let pop = id(doc, "pop");
    if !doc.show_popover(User::new(8).unwrap(), pop, None).changed() {
        fail("#pop: the popover didn't open".into());
    }

    // A box laid out elsewhere is drawn where it was as it sets off to glide there, and so is what a view transition
    // carries, which it shows as it was (checked on the drawing).
    let (glides, travels) = (id(doc, "glides"), id(doc, "travels"));
    doc.set_class(glides, "moved", true);
    tick(doc, t);
    if !doc.start_view_transition(&[]) {
        fail("#travels: no view transition started".into());
    }
    doc.set_class(travels, "moved", true);
    tick(doc, t);
    if !doc.in_view_transition() {
        fail("#travels: the view transition isn't running".into());
    }

    // What's hidden waits for its transition, and what's taken out leaves a picture of itself to go by its
    // `@-ruin-exit-style` (checked on the drawing).
    let leaves = id(doc, "leaves");
    let removed = doc.tree().children(leaves).nth(1).unwrap();
    doc.set_class(leaves, "gone", true);
    if doc.remove(removed).is_err() || doc.tree().get(removed).is_some() {
        fail("#leaves: what was removed is still in the page".into());
    }
    tick(doc, t);
}

/// The attributes that are checks: see the comment at the top of the page.
const CHECKS: [&str; 5] = ["data-size", "data-at", "data-color", "data-ink", "data-hit"];

/// Draws a model in the 3D view: a mesh with colors of its own, recorded once at half the size it's placed at and turned
/// the other way round. Two names are pinned over its middle, one ranked over the other.
fn models(doc: &mut Document) {
    use ruin::document::view3d::{Camera, Color, Mesh, Model3d};
    let view = id(doc, "models");
    let (green, blue) = (Color::from_hex(0x00aa00), Color::from_hex(0x0000ff));
    let half = |x: f32| [[x, -4.0, 0.0], [x + 4.0, -4.0, 0.0], [x + 4.0, 4.0, 0.0], [x, 4.0, 0.0]];
    let points: Vec<[f32; 3]> = half(-4.0).into_iter().chain(half(0.0)).collect();
    let triangles = vec![[0, 1, 2], [0, 2, 3], [4, 5, 6], [4, 6, 7]];
    let colors = [[blue; 4], [green; 4]].concat();
    let mesh = std::sync::Arc::new(Mesh::new(points, triangles).colors(colors));
    let model = Model3d::record(|d| {
        d.no_stroke().fill(Color::WHITE).mesh(&mesh);
    });
    doc.set_camera3d(view, Camera::look_at([0.0, 0.0, 5.0], [0.0; 3]).fov_deg(90.0));
    doc.draw3d(view, |d| {
        d.model(&model).stretch([2.0, 2.0, 1.0]).turn([0.0, 0.0, 1.0], 180.0);
    });
    let names: Vec<NodeId> = (doc.tree().children(view))
        .filter(|&n| doc.tree().element(n).is_some())
        .collect();
    for (n, rank) in names.into_iter().zip([1, 2]) {
        doc.pin3d(n, view, [0.0; 3], (0.5, 0.5));
        doc.rank_pin3d(n, Some(rank), 0.0);
    }
}

/// Draws ground of voxels in the 3D view, seen from its side, and digs through it where the middle of the view is.
fn voxels(doc: &mut Document) {
    use ruin::document::view3d::{Camera, Color, Voxel, Voxels};
    let view = id(doc, "voxels");
    let [green, blue, yellow] = [0x00aa00, 0x0000ff, 0xffcc00].map(Color::from_hex);
    let mut ground = Voxels::new([40, 40, 2], 0.5).at([-10.0, -10.0, -1.0]).walls(true);
    ground.fill(|p| Voxel::new(9.0, if p[1] > 0.0 { green } else { blue }));
    doc.set_camera3d(view, Camera::look_at([0.0, 0.0, 5.0], [0.0; 3]).fov_deg(90.0));
    let r = doc.element_rect(view).unwrap();
    let [eye, way] = doc.ray3d(view, r.x + r.w / 2.0, r.y + r.h / 2.0).unwrap();
    if let Some(hit) = ground.hit(eye, way) {
        ground.dig(hit.at, 2.0);
    }
    doc.draw3d(view, |d| {
        d.light([0.0, 0.0, 1.0]);
        d.no_stroke().fill(yellow).block([0.0, 0.0, -3.0], [30.0, 30.0, 1.0]);
        d.voxels(&ground);
    });
}

/// Draws a handle on top of the wall in front of it, and drags it 30 pixels right, a frame at a time.
fn gizmo(doc: &mut Document) {
    use ruin::document::view3d::gizmo::{GizmoInput, Gizmos, HandleStyle};
    use ruin::document::view3d::{Camera, Color, Mesh};
    let view = id(doc, "gizmo");
    let camera = Camera::look_at([0.0, 0.0, 5.0], [0.0; 3]).fov_deg(90.0);
    doc.set_camera3d(view, camera);
    let (mut gizmos, mut at) = (Gizmos::default(), [0.0; 3]);
    let style = HandleStyle {
        size: 24.0,
        color: Color::from_hex(0x0000ff),
        ..HandleStyle::default()
    };
    let input = GizmoInput::new(camera, [112.0, 96.0]);
    // A mesh with no normals isn't lit: a light's highlight is where the two renderers differ.
    let corners = vec![
        [-15.0, -15.0, 2.0],
        [15.0, -15.0, 2.0],
        [15.0, 15.0, 2.0],
        [-15.0, 15.0, 2.0],
    ];
    let wall = std::sync::Arc::new(Mesh::new(corners, vec![[0, 1, 2], [0, 2, 3]]));
    for (x, down) in [
        (56.0, false),
        (56.0, true),
        (86.0, true),
        (86.0, false),
        (0.0, false),
        (0.0, false),
    ] {
        doc.draw3d(view, |d| {
            d.no_stroke().fill(Color::from_hex(0x00aa00)).mesh(&wall);
            let _ = (gizmos.frame(d, &input.at([x, 48.0]).down(down))).axis(1, &mut at, [1.0, 0.0, 0.0], &style);
        });
    }
}

/// Turns a camera a quarter round with a drag, from the edge of a heat map to its face.
fn orbit(doc: &mut Document, fail: &mut dyn FnMut(String)) {
    use ruin::document::view3d::show::{ColorScale, Ramp, Slice};
    use ruin::document::view3d::{Color, Orbit};
    let view = id(doc, "orbit");
    let mut orbit = Orbit::new([0.0; 3], 0.0, 0.0, 5.0);
    orbit.speed = 1.0;
    let _ = doc.orbit3d(view, USER, &mut orbit);
    let button = Button::Primary;
    let (x, y) = center(doc, view);
    let to = |dx: f32| Pointer::mouse(x + dx, y);
    for input in [
        Input::PointerMove(to(0.0)),
        Input::PointerDown {
            pointer: to(0.0),
            button,
        },
        Input::PointerMove(to(30.0)),
        Input::PointerMove(to(90.0)),
        Input::PointerUp {
            pointer: to(90.0),
            button,
        },
    ] {
        doc.input(USER, input);
        let _ = doc.orbit3d(view, USER, &mut orbit);
    }
    if orbit.yaw_deg.abs() != 90.0 {
        fail(format!(
            "#orbit: a drag of 90 pixels turned the camera to {} degrees",
            orbit.yaw_deg
        ));
    }
    // Colors of its own: red is what a tile shows when it fails, and hot metal is red on its way.
    let heat = ColorScale::new([-0.1, 0.1]).ramp(Ramp::new([Color::BLACK, Color::WHITE]));
    let cut = Slice::new([[-4.0; 3], [4.0; 3]], 0);
    doc.draw3d(view, |d| {
        d.no_stroke().slice(&cut, &heat, |at| at[1]);
    });
}

/// The checks the page's elements carry.
fn check_tiles(doc: &Document, image: &Image, failures: &mut Vec<String>) {
    let tree = doc.tree();
    let mut checked = 0;
    for node in tree.descendants(tree.root()) {
        let Some(element) = tree.element(node) else {
            continue;
        };
        for attr in element.attrs.iter() {
            let name = doc.atoms().name(attr.name);
            if !CHECKS.contains(&name) {
                continue;
            }
            let value = attr.value.as_str();
            let what = || describe(doc, node);
            let Some(rect) = doc.element_rect(node) else {
                failures.push(format!("{}: not drawn", what()));
                break;
            };
            checked += 1;
            match name {
                "data-size" => {
                    let want = numbers(value);
                    let got = [rect.w, rect.h];
                    if !matches(&want, &got) {
                        failures.push(format!("{}: size {}x{}, should be {value}", what(), rect.w, rect.h));
                    }
                }
                "data-at" => {
                    let parent = tree.node(node).parent().and_then(|p| doc.element_rect(p)).unwrap();
                    let got = [rect.x - parent.x, rect.y - parent.y];
                    if !matches(&numbers(value), &got) {
                        failures.push(format!("{}: at {} {}, should be at {value}", what(), got[0], got[1]));
                    }
                }
                "data-color" => {
                    for probe in value.split(';') {
                        if let Some(problem) = probe_color(image, rect, probe.trim()) {
                            failures.push(format!("{}: {problem}", what()));
                        }
                    }
                }
                "data-ink" => {
                    let share = ink(image, rect);
                    if share < 0.01 {
                        failures.push(format!("{}: drew nothing ({:.2}% ink)", what(), share * 100.0));
                    }
                }
                "data-hit" => {
                    let (x, y) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
                    let hit = doc.hit_test(x, y);
                    if hit != Some(node) {
                        let hit = hit.map(|h| describe(doc, h));
                        failures.push(format!("{}: hit testing its center found {hit:?}", what()));
                    }
                }
                _ => unreachable!(),
            }
        }
    }
    if checked < 80 {
        failures.push(format!("only {checked} checks found: is the page's markup read?"));
    }
    eprintln!("smoke: {checked} checks on the page");
}

/// The element and the tile it's in, for a failure's message.
fn describe(doc: &Document, node: NodeId) -> String {
    let tile = std::iter::once(node)
        .chain(doc.tree().ancestors(node))
        .find(|&n| is_tile(doc, n));
    let own = doc.selector(node);
    match tile {
        Some(t) if t != node => format!("{} {own}", doc.selector(t)),
        _ => own,
    }
}

/// Whether the element is one of the page's tiles (class `t`).
fn is_tile(doc: &Document, node: NodeId) -> bool {
    doc.selector(node).split('.').skip(1).any(|c| c == "t")
}

fn numbers(value: &str) -> Vec<Option<f32>> {
    value.split_whitespace().map(|v| v.parse().ok()).collect()
}

fn matches(want: &[Option<f32>], got: &[f32]) -> bool {
    want.len() == got.len()
        && want
            .iter()
            .zip(got)
            .all(|(w, g)| w.is_none_or(|w| (w - g).abs() <= 0.5))
}

/// Checks one "X Y #rrggbb[~N]" (or "c #rrggbb") probe, saying what's wrong.
fn probe_color(image: &Image, rect: Rect, probe: &str) -> Option<String> {
    let parts: Vec<&str> = probe.split_whitespace().collect();
    let (x, y, color) = match parts.as_slice() {
        ["c", color] | [color] => (rect.w / 2.0, rect.h / 2.0, *color),
        [x, y, color] => (x.parse().ok()?, y.parse().ok()?, *color),
        _ => return Some(format!("can't read the probe `{probe}`")),
    };
    let (hex, leeway) = color.split_once('~').unwrap_or((color, "8"));
    let leeway: i32 = leeway.parse().ok()?;
    let want = u32::from_str_radix(hex.trim_start_matches('#'), 16).ok()?;
    let want = [(want >> 16) as u8, (want >> 8) as u8, want as u8];
    let (px, py) = ((rect.x + x).floor(), (rect.y + y).floor());
    if px < 0.0 || py < 0.0 || px as u32 >= image.width || py as u32 >= image.height {
        return Some(format!("the probe {x} {y} is off the page"));
    }
    let i = ((py as u32 * image.width + px as u32) * 4) as usize;
    let got = &image.pixels[i..i + 3];
    let off = got
        .iter()
        .zip(want)
        .map(|(&g, w)| (i32::from(g) - i32::from(w)).abs())
        .max()
        .unwrap();
    (off > leeway).then(|| {
        format!(
            "at {x} {y} the color is #{:02x}{:02x}{:02x}, should be {hex} (±{leeway})",
            got[0], got[1], got[2]
        )
    })
}

/// The share of the box's pixels that aren't (nearly) white.
fn ink(image: &Image, rect: Rect) -> f64 {
    let x0 = rect.x.max(0.0) as u32;
    let y0 = rect.y.max(0.0) as u32;
    let x1 = ((rect.x + rect.w).ceil() as u32).min(image.width);
    let y1 = ((rect.y + rect.h).ceil() as u32).min(image.height);
    let (mut inked, mut all) = (0usize, 0usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * image.width + x) * 4) as usize;
            let p = &image.pixels[i..i + 3];
            let distance: u32 = p.iter().map(|&c| 255 - u32::from(c)).sum();
            inked += usize::from(distance > 60);
            all += 1;
        }
    }
    if all == 0 { 0.0 } else { inked as f64 / all as f64 }
}

/// Fails on red: what the page shows where a feature didn't do its part. Says which tiles it's in.
fn no_red(doc: &Document, image: &Image, renderer: &str, failures: &mut Vec<String>) {
    let tiles: Vec<(NodeId, Rect)> = doc
        .tree()
        .descendants(doc.tree().root())
        .filter(|&n| is_tile(doc, n))
        .filter_map(|n| Some((n, doc.element_rect(n)?)))
        .collect();
    let mut found: Vec<(NodeId, usize)> = Vec::new();
    let mut elsewhere = 0;
    for (i, p) in image.pixels.chunks(4).enumerate() {
        if !(p[0] >= 200 && p[1] <= 60 && p[2] <= 60 && p[3] >= 200) {
            continue;
        }
        let (x, y) = (
            (i as u32 % image.width) as f32 + 0.5,
            (i as u32 / image.width) as f32 + 0.5,
        );
        let inside = |r: &Rect| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
        match tiles.iter().find(|(_, r)| inside(r)) {
            Some(&(tile, _)) => match found.iter_mut().find(|(t, _)| *t == tile) {
                Some((_, n)) => *n += 1,
                None => found.push((tile, 1)),
            },
            None => elsewhere += 1,
        }
    }
    for (tile, n) in found {
        failures.push(format!("{}: {n} red pixels on the {renderer}", doc.selector(tile)));
    }
    if elsewhere > 0 {
        failures.push(format!("{elsewhere} red pixels outside the tiles on the {renderer}"));
    }
}

fn report(failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} smoke checks failed (drawings in {}):\n  {}",
        failures.len(),
        out_dir().display(),
        failures.join("\n  ")
    );
}

fn out_dir() -> std::path::PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("smoke");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save(path: &Path, image: &Image) {
    common::save(path, image);
}
