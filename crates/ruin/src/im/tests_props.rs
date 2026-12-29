//! Tests of property grids: the divider every row follows, the stripes of the rows shown, rows that open, reset,
//! turn on and off, a search, lists, several objects at once, and `#[derive(Inspect)]`.

use crate::document::{Button, FocusFrom, Input, Key, User};

use super::tests_tools::{center, click_on, down, has_class, hover, hover_on, key, mounted, slot, up, update};
use super::*;

/// Every element of `doc` with the class `class`, in page order.
fn all(doc: &Document, class: &str) -> Vec<NodeId> {
    let tree = doc.tree();
    tree.descendants(tree.root())
        .filter(|&n| tree.element(n).is_some() && has_class(doc, n, class))
        .collect()
}

fn text(doc: &Document, n: NodeId) -> String {
    let tree = doc.tree();
    tree.descendants(n).filter_map(|n| tree.get(n)?.text()).collect()
}

/// The element of class `class` in `n`.
fn part(doc: &Document, n: NodeId, class: &str) -> NodeId {
    all(doc, class)
        .into_iter()
        .find(|&p| std::iter::successors(Some(p), |&p| doc.tree().get(p)?.parent()).any(|p| p == n))
        .unwrap_or_else(|| panic!("no .{class}"))
}

/// The rows drawn: each one's name, whether it's striped, and its element.
fn rows(doc: &Document) -> Vec<(String, bool, NodeId)> {
    all(doc, "ru-prop")
        .into_iter()
        .filter(|&n| doc.drawn_rect(n).is_some_and(|r| r.h > 0.0))
        .map(|n| {
            let name = if has_class(doc, n, "wide") {
                "(wide)".to_string()
            } else {
                text(doc, part(doc, n, "ru-key"))
            };
            (name, has_class(doc, n, "alt"), n)
        })
        .collect()
}

fn names(doc: &Document) -> Vec<String> {
    rows(doc).into_iter().map(|r| r.0).collect()
}

/// The row named `name`.
fn row(doc: &Document, name: &str) -> NodeId {
    rows(doc)
        .into_iter()
        .find(|r| r.0 == name)
        .unwrap_or_else(|| panic!("no row {name} in {:?}", names(doc)))
        .2
}

/// Every other row drawn is striped, from the second on.
fn striped(doc: &Document) {
    for (i, (name, alt, _)) in rows(doc).iter().enumerate() {
        assert_eq!(*alt, i % 2 == 1, "row {i}, {name}: {:?}", rows(doc));
    }
}

/// Runs a frame and checks it: no problems, the caller's code sites, stripes, and the live page as a fresh one.
fn frame<R>(doc: &mut Document, cx: &mut Context, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
    let r = cx.frame(doc, build);
    assert!(cx.problems().is_empty(), "{:?}", cx.problems());
    tests::built_in(doc, cx, "tests_props.rs");
    update(doc);
    striped(doc);
    r
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Inspect)]
enum Falloff {
    #[default]
    Smooth,
    #[inspect(name = "Straight line")]
    Linear,
}

#[derive(Clone, Debug, Default, PartialEq, Inspect)]
struct Wave {
    #[inspect(summary)]
    count: u32,
    delay: f32,
}

#[derive(Clone, Debug, PartialEq, Inspect)]
#[inspect(default)]
struct Light {
    /// How bright `it` is,
    /// in lux.
    ///
    /// More.
    #[inspect(range = 0.0..=10.0, slider)]
    intensity: f32,
    #[inspect(color)]
    tint: [f32; 3],
    falloff: Falloff,
    casts_shadows: bool,
    #[inspect(when = casts_shadows, group = "Shadows")]
    shadow_bias: f32,
    #[inspect(group = "Shadows", name = "Steps", range = 0..=8)]
    cascades: i32,
    waves: Vec<Wave>,
    tags: Vec<String>,
    #[inspect(skip)]
    #[allow(dead_code)]
    id: u64,
}

impl Default for Light {
    fn default() -> Light {
        Light {
            intensity: 1.0,
            tint: [1.0, 0.5, 0.25],
            falloff: Falloff::Smooth,
            casts_shadows: true,
            shadow_bias: 0.05,
            cascades: 4,
            waves: Vec::new(),
            tags: vec!["sun".into(), "warm".into()],
            id: 7,
        }
    }
}

/// Rows at three depths, among them a whole-width one and a closed group.
fn nested(ui: &mut Ui<'_>, at: &mut [f32; 3]) {
    ui.props(|ui| {
        ui.prop("Name", |ui| ui.text("Lamp"));
        ui.prop_group("Transform", |ui| {
            ui.prop_node(
                "Position",
                at,
                |ui, at| ui.vec3("##at", at, DragSpec::default()),
                |ui, at| {
                    for (name, v) in ["X", "Y", "Z"].iter().zip(at) {
                        ui.inspect(*name, v);
                    }
                },
            );
            ui.prop_group("Deeper", |ui| {
                ui.prop("Depth", |ui| ui.text("three"));
                ui.prop_wide(|ui| ui.button("Bake"));
            });
        });
        ui.prop_group_closed("Advanced", |ui| ui.prop("Hidden", |ui| ui.text("no")));
        ui.prop("Last", |ui| ui.text("end"));
    });
}

#[test]
fn stripes_follow_the_rows_shown() {
    let (mut doc, mut cx) = mounted();
    let mut at = [0.0; 3];
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    assert_eq!(names(&doc), ["Name", "Position", "Depth", "(wide)", "Last"]);
    // Opening a row, then the group under, moves the stripes of all that follows.
    let position = part(&doc, row(&doc, "Position"), "ru-key");
    click_on(&mut doc, position);
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    assert_eq!(
        names(&doc),
        ["Name", "Position", "X", "Y", "Z", "Depth", "(wide)", "Last"]
    );
    let groups = all(&doc, "ru-pgroup");
    let head = part(&doc, groups[2], "ru-head");
    click_on(&mut doc, head);
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    assert_eq!(names(&doc)[7..], ["Hidden", "Last"]);
    let head = part(&doc, groups[0], "ru-head");
    click_on(&mut doc, head);
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    assert_eq!(names(&doc), ["Name", "Hidden", "Last"]);
}

/// Where each row that has a name parts, and that all of them part there.
fn parting(doc: &Document) -> f32 {
    let mut at: Vec<f32> = rows(doc)
        .iter()
        .filter(|r| r.0 != "(wide)")
        .map(|r| {
            let r = doc.drawn_rect(part(doc, r.2, "ru-divide")).unwrap();
            r.x + r.w / 2.0
        })
        .collect();
    at.dedup();
    assert_eq!(at.len(), 1, "the rows part at {at:?}");
    at[0]
}

#[test]
fn one_divider_for_every_row() {
    let (mut doc, mut cx) = mounted();
    let mut at = [0.0; 3];
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    let position = part(&doc, row(&doc, "Position"), "ru-key");
    click_on(&mut doc, position);
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    let before = parting(&doc);
    // Dragged by a row three deep, they all go along, in the frame that hears of it.
    let divider = part(&doc, row(&doc, "Y"), "ru-divide");
    let (x, y) = center(&doc, divider);
    down(&mut doc, (x, y), Button::Primary);
    hover(&mut doc, (x + 120.0, y + 40.0));
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    let after = parting(&doc);
    assert!((after - before - 120.0).abs() < 1.5, "from {before} to {after}");
    let grid = all(&doc, "ru-props")[0];
    assert!(has_class(&doc, grid, "dividing"));
    up(&mut doc, (x + 120.0, y + 40.0));
    hover(&mut doc, (5.0, 500.0));
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    assert_eq!(parting(&doc), after, "it stays where it was let go");
    assert!(!has_class(&doc, grid, "dividing"));
    // Every row is as wide as the grid, and a deeper name starts further in.
    let wide = doc.drawn_rect(grid).unwrap().w;
    for (name, _, n) in rows(&doc) {
        assert_eq!(doc.drawn_rect(n).unwrap().w, wide, "{name}");
    }
    let bake = doc.drawn_rect(all(&doc, "ru-button")[0]).unwrap();
    assert!(bake.w > wide * 0.9, "a whole-width row's button is {} wide", bake.w);
}

#[test]
fn a_divider_is_kept_by_the_app() {
    let (mut doc, mut cx) = mounted();
    let mut view = PropsView {
        split: Some(0.25),
        ..PropsView::default()
    };
    let build = |ui: &mut Ui<'_>, view: &mut PropsView| {
        for i in 0..2 {
            ui.scope(i, |ui| ui.props_with(view, |ui| ui.prop("Speed", |ui| ui.text("1"))));
        }
    };
    cx.frame(&mut doc, |ui| build(ui, &mut view));
    update(&mut doc);
    let before = parting(&doc);
    let grid = doc.drawn_rect(all(&doc, "ru-props")[0]).unwrap();
    assert!((before - grid.x - grid.w / 4.0).abs() < 1.5);
    // The second grid's divider moves the first's, a frame later.
    let second = all(&doc, "ru-divide")[1];
    let (x, y) = center(&doc, second);
    down(&mut doc, (x, y), Button::Primary);
    up(&mut doc, (x + 50.0, y));
    cx.frame(&mut doc, |ui| build(ui, &mut view));
    cx.frame(&mut doc, |ui| build(ui, &mut view));
    update(&mut doc);
    assert!((parting(&doc) - before - 50.0).abs() < 1.5);
    assert!(view.split.unwrap() > 0.25);
}

#[test]
fn resets_to_the_default() {
    let (mut doc, mut cx) = mounted();
    let mut speed = 3.0f32;
    let build = |doc: &mut Document, cx: &mut Context, speed: &mut f32| {
        frame(doc, cx, |ui| {
            ui.props(|ui| ui.prop_or("Speed", speed, &1.0, |ui, v| ui.drag("##speed", v, DragSpec::default())))
        })
    };
    build(&mut doc, &mut cx, &mut speed);
    let arrow = all(&doc, "ru-reset")[0];
    click_on(&mut doc, arrow);
    let r = build(&mut doc, &mut cx, &mut speed);
    assert!(r.changed && speed == 1.0);
    assert!(!build(&mut doc, &mut cx, &mut speed).changed);
    assert!(all(&doc, "ru-reset").is_empty());
}

#[test]
fn a_checkbox_turns_a_property_on() {
    let (mut doc, mut cx) = mounted();
    let (mut on, mut v, mut depth) = (false, 1.0f32, 0.5f32);
    let mut build = |doc: &mut Document, cx: &mut Context| {
        frame(doc, cx, |ui| {
            ui.props(|ui| {
                ui.prop_row(Prop::new("Fog").when(&mut on), |ui| {
                    ui.slider("##depth", &mut depth, 0.0..=1.0);
                    ui.drag("##fog", &mut v, DragSpec::default())
                })
            })
        });
        on
    };
    assert!(!build(&mut doc, &mut cx));
    let fog = row(&doc, "Fog");
    let disabled = |doc: &Document| {
        let atom = doc.atoms().get("disabled");
        doc.tree()
            .descendants(part(doc, fog, "ru-val"))
            .filter(|&n| doc.tree().element(n).is_some_and(|e| e.attr(atom.unwrap()).is_some()))
            .count()
    };
    assert!(has_class(&doc, fog, "disabled") && disabled(&doc) > 0);
    let track = part(&doc, fog, "ru-track");
    assert!(!doc.is_focusable(track) && doc.attr(track, "aria-disabled") == Some("true"));
    let name = part(&doc, fog, "ru-key");
    click_on(&mut doc, name);
    assert!(build(&mut doc, &mut cx));
    assert!(!has_class(&doc, fog, "disabled"));
    assert_eq!(disabled(&doc), 0);
    assert!(doc.is_focusable(track) && doc.attr(track, "aria-disabled").is_none());
}

#[test]
fn searches_the_rows() {
    let (mut doc, mut cx) = mounted();
    let mut view = PropsView::default();
    let mut light = Light {
        intensity: 2.0,
        ..Light::default()
    };
    let mut build = |doc: &mut Document, cx: &mut Context, view: &mut PropsView| {
        frame(doc, cx, |ui| {
            ui.props_bar(view);
            ui.props_with(view, |ui| {
                ui.inspect_rows(&mut light);
                ui.prop_group_closed("Limits", |ui| ui.prop("Most lights", |ui| ui.text("8")));
            });
        });
    };
    build(&mut doc, &mut cx, &mut view);
    assert_eq!(
        names(&doc),
        ["Intensity", "Tint", "Falloff", "Shadow bias", "Steps", "Waves", "Tags"]
    );
    // A closed group opens for the row it has, and one named so keeps all of its rows.
    view.filter = "LIGHTS".into();
    build(&mut doc, &mut cx, &mut view);
    assert_eq!(names(&doc), ["Most lights"]);
    view.filter = "shadows".into();
    build(&mut doc, &mut cx, &mut view);
    assert_eq!(names(&doc), ["Shadow bias", "Steps"]);
    view.filter = "nothing like it".into();
    build(&mut doc, &mut cx, &mut view);
    assert!(names(&doc).is_empty() && all(&doc, "ru-none").len() == 1);
    view.filter.clear();
    build(&mut doc, &mut cx, &mut view);
    assert_eq!(names(&doc).len(), 7, "the closed group is closed again");
    let funnel = part(&doc, all(&doc, "ru-propbar")[0], "ru-tool");
    let title = doc.atoms().get("title").unwrap();
    assert!(
        doc.tree().element(funnel).unwrap().attr(title).is_some(),
        "a reader's name"
    );
    click_on(&mut doc, funnel);
    build(&mut doc, &mut cx, &mut view);
    build(&mut doc, &mut cx, &mut view);
    assert!(view.modified_only);
    assert_eq!(names(&doc), ["Intensity"]);
}

#[test]
fn a_checkbox_has_a_default_too() {
    let (mut doc, mut cx) = mounted();
    let mut light = Light {
        casts_shadows: false,
        ..Light::default()
    };
    let mut build =
        |doc: &mut Document, light: &mut Light| frame(doc, &mut cx, |ui| ui.props(|ui| ui.inspect_rows(light)));
    build(&mut doc, &mut light);
    let arrow = part(&doc, row(&doc, "Shadow bias"), "ru-reset");
    click_on(&mut doc, arrow);
    assert!(build(&mut doc, &mut light));
    assert_eq!(light, Light::default());
    assert!(!build(&mut doc, &mut light));
    assert!(all(&doc, "ru-reset").is_empty());
    assert!(has_class(&doc, row(&doc, "Shadow bias"), "on"));
}

#[test]
fn a_struct_is_its_rows() {
    let (mut doc, mut cx) = mounted();
    let mut light = Light::default();
    let build = |doc: &mut Document, cx: &mut Context, light: &mut Light| {
        frame(doc, cx, |ui| ui.props(|ui| ui.inspect_rows(light)))
    };
    assert!(!build(&mut doc, &mut cx, &mut light));
    // Its doc comment, once the pointer has rested on the name.
    let name = part(&doc, row(&doc, "Intensity"), "ru-key");
    hover_on(&mut doc, name);
    for _ in 0..=crate::components::TOOLTIP_FRAMES + 1 {
        build(&mut doc, &mut cx, &mut light);
    }
    let tip = *all(&doc, "ru-tooltip")
        .iter()
        .find(|&&t| has_class(&doc, t, "open"))
        .expect("a tooltip is open");
    assert_eq!(text(&doc, tip), "How bright it is, in lux.");
    // The checkbox of `when` is another field, and counts as a change.
    let name = part(&doc, row(&doc, "Shadow bias"), "ru-key");
    click_on(&mut doc, name);
    assert!(build(&mut doc, &mut cx, &mut light));
    assert!(!light.casts_shadows);
    // An enum's picker.
    let combo = part(&doc, row(&doc, "Falloff"), "ru-combo");
    click_on(&mut doc, combo);
    build(&mut doc, &mut cx, &mut light);
    let option = all(&doc, "ru-option")[1];
    assert_eq!(text(&doc, option), "Straight line");
    click_on(&mut doc, option);
    assert!(build(&mut doc, &mut cx, &mut light));
    assert_eq!(light.falloff, Falloff::Linear);
}

#[test]
fn a_list_is_added_to_and_moved() {
    let (mut doc, mut cx) = mounted();
    let mut light = Light::default();
    let build = |doc: &mut Document, cx: &mut Context, light: &mut Light| {
        frame(doc, cx, |ui| ui.props(|ui| ui.inspect_rows(light)))
    };
    build(&mut doc, &mut cx, &mut light);
    // A new item opens the list, in the frame after.
    let add = part(&doc, row(&doc, "Waves"), "ru-tool");
    click_on(&mut doc, add);
    assert!(build(&mut doc, &mut cx, &mut light));
    assert_eq!(light.waves.len(), 1);
    build(&mut doc, &mut cx, &mut light);
    assert!(names(&doc).contains(&"0".to_string()));
    let value = part(&doc, row(&doc, "0"), "ru-text");
    assert_eq!(text(&doc, value), "0", "the item is told by its count");
    let item = part(&doc, row(&doc, "0"), "ru-key");
    click_on(&mut doc, item);
    build(&mut doc, &mut cx, &mut light);
    assert!(names(&doc).contains(&"Delay".to_string()));
    // The arrow puts the whole list back.
    let arrow = part(&doc, row(&doc, "Waves"), "ru-reset");
    click_on(&mut doc, arrow);
    assert!(build(&mut doc, &mut cx, &mut light));
    assert!(light.waves.is_empty());

    let tags = part(&doc, row(&doc, "Tags"), "ru-key");
    click_on(&mut doc, tags);
    build(&mut doc, &mut cx, &mut light);
    light.tags.push("far".into());
    build(&mut doc, &mut cx, &mut light);
    // The first dragged past the second.
    let first = part(&doc, row(&doc, "0"), "ru-grab");
    let to = {
        let (x, _) = center(&doc, first);
        let r = doc.drawn_rect(row(&doc, "1")).unwrap();
        (x, r.y + r.h * 0.75)
    };
    let from = center(&doc, first);
    down(&mut doc, from, Button::Primary);
    hover(&mut doc, to);
    build(&mut doc, &mut cx, &mut light);
    build(&mut doc, &mut cx, &mut light);
    let marked: Vec<String> = rows(&doc)
        .iter()
        .filter(|r| has_class(&doc, r.2, "drop-before"))
        .map(|r| r.0.clone())
        .collect();
    assert_eq!(marked, ["2"]);
    up(&mut doc, to);
    assert!(build(&mut doc, &mut cx, &mut light));
    assert_eq!(light.tags, ["warm", "sun", "far"]);
    build(&mut doc, &mut cx, &mut light);
    // Its cross takes one out, and its menu copies one.
    let middle = row(&doc, "1");
    hover_on(&mut doc, middle);
    let cross = part(&doc, middle, "ru-remove");
    click_on(&mut doc, cross);
    assert!(build(&mut doc, &mut cx, &mut light));
    assert_eq!(light.tags, ["warm", "far"]);
    build(&mut doc, &mut cx, &mut light);
    let name = part(&doc, row(&doc, "0"), "ru-key");
    choose(&mut doc, name, "Duplicate", |doc| build(doc, &mut cx, &mut light));
    assert_eq!(light.tags, ["warm", "warm", "far"]);
}

/// Opens the context menu of what `n` is in, and chooses `item`.
fn choose(doc: &mut Document, n: NodeId, item: &str, mut build: impl FnMut(&mut Document) -> bool) {
    let at = center(doc, n);
    down(doc, at, Button::Secondary);
    doc.input(
        User::FIRST,
        Input::PointerUp {
            pointer: crate::document::Pointer::mouse(at.0, at.1),
            button: Button::Secondary,
        },
    );
    build(doc);
    build(doc);
    let items = all(doc, "ru-mitem");
    let names: Vec<String> = items.iter().map(|&n| text(doc, n)).collect();
    let i = names
        .iter()
        .position(|n| n == item)
        .unwrap_or_else(|| panic!("no {item} in {names:?}"));
    click_on(doc, items[i]);
    build(doc);
    build(doc);
}

#[test]
fn a_menu_copies_and_opens() {
    let (mut doc, mut cx) = mounted();
    let mut light = Light {
        waves: vec![Wave::default()],
        ..Light::default()
    };
    let mut build =
        |doc: &mut Document, light: &mut Light| frame(doc, &mut cx, |ui| ui.props(|ui| ui.inspect_rows(light)));
    build(&mut doc, &mut light);
    let tint = part(&doc, row(&doc, "Tint"), "ru-key");
    choose(&mut doc, tint, "Copy", |doc| build(doc, &mut light));
    light.tint = [0.0; 3];
    build(&mut doc, &mut light);
    choose(&mut doc, tint, "Paste", |doc| build(doc, &mut light));
    assert_eq!(light.tint, [1.0, 0.5, 0.25]);
    light.tint = [0.0; 3];
    build(&mut doc, &mut light);
    choose(&mut doc, tint, "Reset to default", |doc| build(doc, &mut light));
    assert_eq!(light.tint, [1.0, 0.5, 0.25]);
    choose(&mut doc, tint, "Expand all", |doc| build(doc, &mut light));
    assert!(names(&doc).contains(&"Delay".to_string()), "{:?}", names(&doc));
    // In the page's language.
    assert_eq!(doc.set_word("Collapse all", "Alles zuklappen"), crate::Change::Changed);
    choose(&mut doc, tint, "Alles zuklappen", |doc| build(doc, &mut light));
    assert_eq!(names(&doc), ["Intensity", "Tint", "Falloff", "Waves", "Tags"]);
}

#[test]
fn several_objects_at_once() {
    let (mut doc, mut cx) = mounted();
    let (mut a, mut b) = (1.0f32, 2.0f32);
    let mut build = |doc: &mut Document, a: &mut f32, b: &mut f32| {
        frame(doc, &mut cx, |ui| {
            ui.props(|ui| {
                ui.prop_many("Mass", &mut [a, b], |ui, v| ui.slider("##mass", v, 0.0..=10.0))
                    .unwrap()
            })
        })
    };
    build(&mut doc, &mut a, &mut b);
    assert!(has_class(&doc, row(&doc, "Mass"), "mixed"));
    let slider = part(&doc, row(&doc, "Mass"), "ru-slider");
    click_on(&mut doc, slider);
    assert!(build(&mut doc, &mut a, &mut b).changed);
    assert!(a == b && a > 2.0);
    build(&mut doc, &mut a, &mut b);
    assert!(!has_class(&doc, row(&doc, "Mass"), "mixed"));
}

#[test]
fn keys_open_and_reset() {
    let (mut doc, mut cx) = mounted();
    let mut at = [0.0; 3];
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    let position = part(&doc, row(&doc, "Position"), "ru-key");
    doc.focus(User::FIRST, Some(position), FocusFrom::Keyboard);
    key(&mut doc, Key::Enter);
    frame(&mut doc, &mut cx, |ui| nested(ui, &mut at));
    assert!(names(&doc).contains(&"X".to_string()));
    assert!(slot(&cx, row(&doc, "X")).rail.is_some());
}
