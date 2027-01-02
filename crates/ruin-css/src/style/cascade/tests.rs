use super::*;
use crate::dom::parse;
use crate::style::computed::{FontStyle, LineHeight};
use crate::style::sheet::parse_sheet;
use crate::style::values::{Color, ColorValue, Length, LengthAuto, Size};

mod all;
mod calls;
mod contextual;
mod environment;
mod escapes;
mod important;
mod kinds;
mod language;
mod layers;
mod logical;
mod logical_props;
mod moments;
mod navigation;
mod random;
mod registered;
mod revert;
mod siblings;
mod supports;
mod text_fill;
mod text_stroke;
mod tree_counting;
mod web_bars;
mod wide;
mod wpt;

#[test]
fn empty_rule_index_keeps_standard_counters_for_inline_only_pages() {
    let mut atoms = Atoms::default();
    let page = parse(
        SourceId(0),
        r#"<li id="item" style="direction:rtl;list-style-type:disclosure-closed">Text</li>"#,
        &mut atoms,
    );
    let mut diags = Vec::new();
    let index = RuleIndex::default();
    let styles = compute(
        CascadeInput {
            tree: &page.tree,
            atoms: &mut atoms,
            sheets: &[],
            index: &index,
            source: SourceId(0),
            viewport: (800.0, 600.0),
            fonts: None,
        },
        &mut diags,
    );
    assert!(diags.is_empty());
    let id = atoms.get("item").unwrap();
    let item = page
        .tree
        .descendants(page.tree.root())
        .find(|&n| page.tree.element(n).is_some_and(|e| e.id == Some(id)))
        .unwrap();
    let crate::style::lists::Type::Counter(style) = &styles.get(item).unwrap().list_style_type else {
        panic!()
    };
    assert_eq!(style.format(1), "◂");
}

struct Doc {
    tree: Tree,
    atoms: Atoms,
    styles: Styles,
    diags: Vec<Diagnostic>,
    sheets: Vec<StyleSheet>,
    index: RuleIndex,
}

fn doc(html: &str, css: &str) -> Doc {
    let mut atoms = Atoms::default();
    let m = parse(SourceId(0), html, &mut atoms);
    let mut diags = m.diagnostics.clone();
    let ua = parse_sheet(
        crate::style::USER_AGENT_CSS,
        SourceId(1),
        0,
        Origin::UserAgent,
        &mut atoms,
        &mut diags,
    );
    let author = parse_sheet(css, SourceId(2), 0, Origin::Author, &mut atoms, &mut diags);
    let sheets = vec![ua, author];
    let index = RuleIndex::new(&sheets, (800.0, 600.0));
    let styles = compute(
        CascadeInput {
            tree: &m.tree,
            atoms: &mut atoms,
            sheets: &sheets,
            index: &index,
            source: SourceId(0),
            viewport: (800.0, 600.0),
            fonts: None,
        },
        &mut diags,
    );
    Doc {
        tree: m.tree,
        atoms,
        styles,
        diags,
        sheets,
        index,
    }
}

impl Doc {
    fn node(&self, id: &str) -> NodeId {
        let a = self.atoms.get(id).unwrap();
        self.tree
            .descendants(self.tree.root())
            .find(|&n| self.tree.element(n).is_some_and(|e| e.id == Some(a)))
            .unwrap()
    }

    fn by_id(&self, id: &str) -> &ComputedStyle {
        self.styles.get(self.node(id)).unwrap()
    }

    /// Adds a class to an element and restyles, as a host would; returns the ids of the changed elements.
    fn add_class(&mut self, id: &str, class: &str) -> Vec<String> {
        let node = self.node(id);
        let c = self.atoms.intern(class);
        self.tree.element_mut(node).unwrap().classes.push(c);
        let deep = self.index.affects_descendants(Feature::Class(c));
        let changes = restyle(
            CascadeInput {
                tree: &self.tree,
                atoms: &mut self.atoms,
                sheets: &self.sheets,
                index: &self.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut self.styles,
            &[RestyleRoot { node, deep }],
            &mut self.diags,
        );
        changes
            .iter()
            .map(|c| {
                let e = self.tree.element(c.node).unwrap();
                e.id.map_or_else(
                    || self.atoms.name(e.tag).to_string(),
                    |i| self.atoms.name(i).to_string(),
                )
            })
            .collect()
    }
}

/// Every element's style, cascaded again without sharing.
fn unshared(d: &mut Doc) -> Styles {
    let scratch = Scratch {
        no_share: true,
        ..Scratch::default()
    };
    let input = CascadeInput {
        tree: &d.tree,
        atoms: &mut d.atoms,
        sheets: &d.sheets,
        index: &d.index,
        source: SourceId(0),
        viewport: (800.0, 600.0),
        fonts: None,
    };
    compute_with(input, &mut Vec::new(), scratch, Default::default())
}

fn assert_same_as_unshared(d: &mut Doc) {
    let fresh = unshared(d);
    for n in d.tree.descendants(d.tree.root()) {
        assert_eq!(d.styles.get(n), fresh.get(n), "{n:?}");
    }
    assert_counted(&d.styles);
    assert_counted(&fresh);
}

/// Between restyles, each style is held once by each element that has it (and the document's by the store, and
/// those kept to share or compare by what keeps them), and the entries nothing holds are the free ones, each once.
fn assert_counted(styles: &Styles) {
    let mut held = vec![0u32; styles.slab.len()];
    for &i in styles.by_slot.iter().filter(|&&i| i != NO_STYLE) {
        held[i as usize] += 1;
    }
    if let Some(d) = styles.document {
        held[d.0 as usize] += 1;
    }
    let s = &styles.scratch;
    let kept = s.shared.iter().flat_map(|e| [e.parent, e.style]).flatten();
    for id in kept.chain(s.diffed.iter().flat_map(|d| [d.old, d.new])) {
        held[id.0 as usize] += 1;
    }
    assert_eq!(held, styles.refs, "counts");
    let mut free = styles.free.clone();
    free.sort_unstable();
    let unheld: Vec<u32> = (0..held.len() as u32).filter(|&i| held[i as usize] == 0).collect();
    assert_eq!(free, unheld, "free entries");
}

#[test]
fn shared_styles_match_unshared_ones() {
    let html = r#"<ul id="l"><li>a</li><li class="x">b</li><li>c</li><li style="color: red">d</li><li>e</li></ul>
        <div id="p1" style="font-size: 20px"><span>f</span><span>g</span></div>
        <div id="p2"><span>h</span><span>i</span></div>
        <div id="p3" class="x"><span>j</span><span class="x">k</span></div>"#;
    let css = ":root { --c: blue } .dark { --c: white } li { color: var(--c); padding: 1em }
               li:first-child { margin: 2px } .x { font-size: 1.5em } span { border: 1px solid var(--c) }
               .dark .x span { padding: 3px }";
    let mut d = doc(html, css);
    assert_same_as_unshared(&mut d);
    // Siblings that match the same rules under the same parent share one style.
    let l = d.node("l");
    let items: Vec<NodeId> = d.tree.children(l).filter(|&n| d.tree.element(n).is_some()).collect();
    let id = |d: &Doc, n| d.styles.id(n).unwrap();
    assert_eq!(id(&d, items[2]), id(&d, items[4]));
    assert_ne!(id(&d, items[0]), id(&d, items[2]));
    // After restyles, too.
    let root = d
        .tree
        .children(d.tree.root())
        .find(|&n| d.tree.element(n).is_some())
        .unwrap();
    let dark = d.atoms.intern("dark");
    d.tree.element_mut(root).unwrap().classes.push(dark);
    let input = CascadeInput {
        tree: &d.tree,
        atoms: &mut d.atoms,
        sheets: &d.sheets,
        index: &d.index,
        source: SourceId(0),
        viewport: (800.0, 600.0),
        fonts: None,
    };
    restyle(
        input,
        &mut d.styles,
        &[RestyleRoot { node: root, deep: true }],
        &mut d.diags,
    );
    assert_same_as_unshared(&mut d);
    d.add_class("p2", "x");
    assert_same_as_unshared(&mut d);
}

/// Styles made to share are kept from one restyle to the next while elements hold them, so an element going back
/// and forth between two styles makes each once; they're made again at another viewport, whose size they may be
/// of, and with the rules indexed again.
#[test]
fn shared_styles_are_kept_between_restyles_while_they_hold() {
    let html = r#"<div id="a"><p id="b" class="x">x</p><p>y</p><p class="x">z</p></div>"#;
    let css = "p { font-size: 2vw } .x { color: red } .y { color: blue }";
    let mut d = doc(html, css);
    let b = d.node("b");
    let (x, y) = (d.atoms.intern("x"), d.atoms.intern("y"));
    let toggle = |d: &mut Doc, class, viewport| {
        let classes = &mut d.tree.element_mut(b).unwrap().classes;
        classes.clear();
        classes.push(class);
        d.styles.scratch.made = 0;
        restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport,
                fonts: None,
            },
            &mut d.styles,
            &[RestyleRoot { node: b, deep: false }],
            &mut d.diags,
        );
        d.styles.scratch.made
    };
    let at = (800.0, 600.0);
    assert_eq!(toggle(&mut d, y, at), 1);
    assert_same_as_unshared(&mut d);
    // Back to the style the third paragraph holds, then to the one made for `y`, kept since.
    assert_eq!(toggle(&mut d, x, at), 0);
    assert_same_as_unshared(&mut d);
    assert_eq!(toggle(&mut d, y, at), 0);
    assert_same_as_unshared(&mut d);
    assert_eq!(d.by_id("b").font_size, 16.0);
    // At another viewport the font size is another.
    assert_eq!(toggle(&mut d, x, (1000.0, 600.0)), 1);
    assert_eq!(d.by_id("b").font_size, 20.0);
    // A style no element holds any more isn't kept: the one made there for `x`, the third paragraph's being of the
    // other viewport.
    assert_eq!(toggle(&mut d, y, (1000.0, 600.0)), 1);
    assert_eq!(d.by_id("b").font_size, 20.0);
    assert_eq!(toggle(&mut d, x, (1000.0, 600.0)), 1);
    // With the rules indexed again, what was kept may be of other rules.
    d.index = RuleIndex::new(&d.sheets, (1000.0, 600.0));
    assert_eq!(toggle(&mut d, y, (1000.0, 600.0)), 1);
    assert_counted(&d.styles);
}

/// A changed element's values are kept to start transitions from only when it transitions something before or
/// after: not with `transition: none` both times, nor with no transitions at all.
#[test]
fn values_are_kept_for_transitions_only_of_elements_that_have_them() {
    let css = ".n { transition: none } .t { transition: color 1s } .r { color: red }";
    let mut d = doc(r#"<p id="a">x</p>"#, css);
    let a = d.node("a");
    let [n, t, r] = ["n", "t", "r"].map(|c| d.atoms.intern(c));
    let restyled = |d: &mut Doc, classes: &[Atom]| {
        let c = &mut d.tree.element_mut(a).unwrap().classes;
        c.clear();
        for &class in classes {
            c.push(class);
        }
        d.styles.transition_from.clear();
        restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.styles,
            &[RestyleRoot { node: a, deep: false }],
            &mut d.diags,
        );
        d.styles.transition_from.iter().map(|f| f.0).collect::<Vec<_>>()
    };
    assert_eq!(restyled(&mut d, &[r]), [], "no transitions");
    assert_eq!(restyled(&mut d, &[]), [], "no transitions");
    assert_eq!(restyled(&mut d, &[n]), [], "none after none");
    assert_eq!(restyled(&mut d, &[n, r]), [], "none before and after");
    assert_eq!(restyled(&mut d, &[t]), [a], "none before, color after");
    assert_eq!(restyled(&mut d, &[t, r]), [a], "color before and after");
    assert_eq!(restyled(&mut d, &[n]), [a], "color before, none after");
    assert_eq!(restyled(&mut d, &[n, r]), [], "none before and after");
}

/// The names the cascade looks for are found again once the table has more: an svg drawing added after the first
/// restyles has its presentation attributes.
#[test]
fn names_added_later_are_found() {
    let mut d = doc(r#"<div id="a"></div>"#, "");
    let a = d.node("a");
    let restyled = |d: &mut Doc| {
        restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.styles,
            &[RestyleRoot { node: a, deep: true }],
            &mut d.diags,
        );
    };
    restyled(&mut d);
    let svg_element = |d: &mut Doc, tag: &str| {
        let mut e = crate::dom::Element::new(d.atoms.intern(tag));
        e.namespace = Namespace::Svg;
        e
    };
    let svg = svg_element(&mut d, "svg");
    let svg = d.tree.create(NodeKind::Element(svg), Default::default());
    d.tree.append(a, svg);
    let mut rect = svg_element(&mut d, "rect");
    rect.attrs.push(crate::dom::Attr {
        name: d.atoms.intern("fill"),
        value: "red".into(),
        value_span: Default::default(),
    });
    let rect = d.tree.create(NodeKind::Element(rect), Default::default());
    d.tree.append(svg, rect);
    restyled(&mut d);
    assert_same_as_unshared(&mut d);
    assert_ne!(d.styles.get(rect), d.styles.get(svg));
}

/// Elements restyled only for their parent's sake reuse the rules they matched; one that changed itself
/// too, in the same restyle, is matched again.
#[test]
fn restyles_reuse_matched_rules_only_where_nothing_else_changed() {
    // The last paragraph has declarations of its own, which it keeps when its matched rules are reused.
    let html = r#"<div id="a"><p id="b">x<span id="c">y</span></p><p id="d" style="border: 2px solid var(--c, green)">z</p></div>"#;
    let css = ".warm { color: orange; --c: red } span { border: 1px solid var(--c, blue) } .big { font-size: 2em }
               p { padding: 1em }";
    let mut d = doc(html, css);
    for k in 0..4 {
        let (a, c) = (d.node("a"), d.node("c"));
        let (warm, big) = (d.atoms.intern("warm"), d.atoms.intern("big"));
        let toggle = |e: &mut crate::dom::Element, class| match e.classes.iter().position(|&x| x == class) {
            Some(i) => _ = e.classes.remove(i),
            None => e.classes.push(class),
        };
        toggle(d.tree.element_mut(a).unwrap(), warm);
        if k % 2 == 0 {
            toggle(d.tree.element_mut(c).unwrap(), big);
        }
        // The outer root isn't deep: its children are restyled for its sake; the span is a root of its own.
        restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.styles,
            &[
                RestyleRoot { node: c, deep: false },
                RestyleRoot { node: a, deep: false },
            ],
            &mut d.diags,
        );
        assert_same_as_unshared(&mut d);
    }
}

#[test]
fn restyle_changes_only_what_a_class_reaches() {
    let html = r#"<div id="a"><p id="b">x</p><p id="c">y</p></div><div id="d"><p id="e">z</p></div>"#;
    let css = ".on { background: red } .warm { color: orange } .dark p { color: white }";
    let mut d = doc(html, css);
    // A paint-only class: just the element.
    assert_eq!(d.add_class("a", "on"), ["a"]);
    // An inherited property: the element and the children that inherit it.
    assert_eq!(d.add_class("d", "warm"), ["d", "e"]);
    assert_eq!(d.by_id("e").color, d.by_id("d").color);
    // A class tested from an ancestor's position: the subtree is matched again, and only what changed is
    // reported.
    assert_eq!(d.add_class("a", "dark"), ["b", "c"]);
    assert_eq!(d.by_id("b").color, Color::WHITE);
    // A class no rule mentions changes nothing.
    assert!(d.add_class("e", "nothing").is_empty());
}

#[test]
fn restyled_themes_match_a_fresh_cascade() {
    let html = r#"<div id="a"><p id="b" style="--x: 3px; border: var(--x) solid var(--line)">x</p>
        <p id="c">y</p></div>"#;
    let css = ":root { --fg: black; --line: gray } .dark { --fg: white; --line: #333 }                    div { color: var(--fg); padding: var(--pad, 2px) } p { border-color: var(--line) }                    .dark p { --pad: 5px; padding: var(--pad) }";
    let mut d = doc(html, css);
    // Back and forth, so what a restyle keeps (resolved `var()`s, sets of custom properties) is used again.
    for k in 0..6 {
        let a = d.node("a");
        let dark = d.atoms.intern("dark");
        let classes = &mut d.tree.element_mut(a).unwrap().classes;
        if k % 2 == 0 {
            classes.push(dark);
        } else {
            classes.clear();
        }
        restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.styles,
            &[RestyleRoot { node: a, deep: true }],
            &mut d.diags,
        );
        let fresh = compute(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.diags,
        );
        for n in d.tree.descendants(d.tree.root()) {
            assert_eq!(d.styles.get(n), fresh.get(n), "step {k}");
        }
        assert_counted(&d.styles);
        let b = d.by_id("b");
        assert_eq!(b.color, if k % 2 == 0 { Color::WHITE } else { Color::BLACK });
    }
}

#[test]
fn restyle_hides_and_shows_subtrees() {
    let html = r#"<div id="a"><p id="b">x</p></div>"#;
    let mut d = doc(html, ".gone { display: none }");
    let b = d.node("b");
    assert_eq!(d.add_class("a", "gone"), ["a", "b"]);
    assert!(d.styles.get(b).is_none());
    assert_counted(&d.styles);
    let a = d.node("a");
    d.tree.element_mut(a).unwrap().classes.clear();
    let changes = restyle(
        CascadeInput {
            tree: &d.tree,
            atoms: &mut d.atoms,
            sheets: &d.sheets,
            index: &d.index,
            source: SourceId(0),
            viewport: (800.0, 600.0),
            fonts: None,
        },
        &mut d.styles,
        &[RestyleRoot { node: a, deep: false }],
        &mut d.diags,
    );
    assert_eq!(changes.len(), 2);
    assert!(d.styles.get(b).is_some());
    assert_counted(&d.styles);
}

#[test]
fn specificity_then_order_then_inline() {
    let d = doc(
        r#"<div id="a" class="x y" style="padding-left: 9px"></div>"#,
        "#a { color: red } .x.y { color: blue; padding: 1px } div { color: green } .x { padding: 2px }",
    );
    let s = d.by_id("a");
    assert_eq!(s.color, Color::from_hex(0xff0000));
    assert_eq!(
        s.padding,
        [Length::Px(1.0), Length::Px(1.0), Length::Px(1.0), Length::Px(9.0)]
    );
    assert_eq!(s.display, Display::Block);
}

#[test]
fn inheritance_and_relative_font_sizes() {
    let d = doc(
        r#"<html><body><p id="p">x<em id="e">y</em></p></body></html>"#,
        "html { font-size: 20px } p { font-size: 1.5em; color: #123456; line-height: 1.2em } em { font-size: 2rem }",
    );
    let p = d.by_id("p");
    assert_eq!(p.font_size, 30.0);
    assert_eq!(p.line_height, LineHeight::Px(36.0));
    let e = d.by_id("e");
    assert_eq!(e.font_size, 40.0);
    assert_eq!(e.color, Color::from_hex(0x123456));
    assert_eq!(e.font_style, FontStyle::Italic);
    assert_eq!(e.line_height, LineHeight::Px(36.0));
    assert_eq!(d.styles.root.font_size, 20.0);
}

/// An error for a number joined to a unit quotes what the page wrote, and says what to write.
#[test]
fn a_unit_after_a_variable_says_what_to_write() {
    for (value, instead) in [
        ("var(--n)px", "`calc(var(--n) * 1px)`"),
        ("VAR( --m, 3 )%", "`calc(VAR( --m, 3 ) * 1%)`"),
    ] {
        let d = doc(
            "<p id='a'></p>",
            &format!(":root {{ --n: 20 }} #a {{ width: {value} }}"),
        );
        let [e] = &d.diags[..] else { panic!("{:?}", d.diags) };
        assert_eq!(e.message, format!("`{value}` isn't a valid value for `width`"));
        assert!(e.help.as_ref().unwrap().contains(instead), "{e:?}");
    }
    // Nothing is joined here, so the error says what the value became.
    let d = doc("<p id='a'></p>", ":root { --n: red } #a { width: var(--n) }");
    assert_eq!(d.diags[0].message, "`red` isn't a valid value for `width`");
    assert!(!d.diags[0].help.as_ref().unwrap().contains("calc"));
}

#[test]
fn custom_properties_and_fallbacks() {
    let d = doc(
        r#"<div id="a"><div id="b"></div><div id="c"></div></div>"#,
        ":root { --gap: 4px } #a { --fg: var(--base, #00ff00); color: var(--fg); margin: var(--gap) auto }
         #b { --gap: 8px; padding: var(--gap) } #c { color: var(--missing) }",
    );
    let a = d.by_id("a");
    assert_eq!(a.color, Color::from_hex(0x00ff00));
    assert_eq!(a.margin[0], LengthAuto::Length(Length::Px(4.0)));
    assert_eq!(a.margin[1], LengthAuto::Auto);
    assert_eq!(d.by_id("b").padding[0], Length::Px(8.0));
    assert_eq!(d.diags.iter().filter(|d| d.code == "undefined-variable").count(), 1);
    assert_eq!(
        d.by_id("c").color,
        Color::from_hex(0x00ff00),
        "inherits when its own var() fails"
    );
}

#[test]
fn variables_that_multiply_stop() {
    // Ten of the last in each: the ninth is a billion of the first.
    let mut css = String::from(":root { --v0: 1px; ");
    for i in 1..10 {
        css.push_str(&format!("--v{i}: {}; ", format!("var(--v{}) ", i - 1).repeat(10)));
    }
    let d = doc(
        r#"<div id="a"></div>"#,
        &format!("{css} }} #a {{ width: 7px; height: 9px; width: var(--v9) }}"),
    );
    assert_eq!(d.by_id("a").width, Size::Auto, "invalid when it's computed");
    let said: Vec<_> = d.diags.iter().map(|d| d.code).collect();
    assert_eq!(said, ["value-too-long"], "and not that they aren't defined");
    assert_eq!(d.by_id("a").height, Size::Length(Length::Px(9.0)));
}

#[test]
fn elements_go_so_deep_and_no_deeper() {
    let page = |deep: usize| {
        // The page's root and body are two of them.
        let html = format!(
            "{}<b id='b'>x</b>{}",
            "<div>".repeat(deep - 3),
            "</div>".repeat(deep - 3)
        );
        let html = format!("<html><body>{html}</body></html>");
        doc(&html, "")
    };
    let styled = |d: &Doc| d.styles.get(d.node("b")).is_some_and(|s| s.display != Display::None);
    let warnings = |d: &Doc| d.diags.iter().filter(|d| d.code == "too-deep").count();
    let d = page(MAX_DEPTH);
    assert!(styled(&d));
    assert_eq!(warnings(&d), 0);
    let d = page(MAX_DEPTH + 1);
    assert!(!styled(&d));
    assert_eq!(warnings(&d), 1);
    let two = "<div>".repeat(MAX_DEPTH + 1) + &"</div>".repeat(MAX_DEPTH + 1);
    assert_eq!(warnings(&doc(&two.repeat(2), "")), 1, "once a page");
}

#[test]
fn math_functions_take_custom_properties() {
    let d = doc(
        r#"<div id="a"></div>"#,
        ":root { --gap: 4px; --n: 3 } #a { padding: calc(var(--gap) * var(--n)) max(var(--gap), 10%) }",
    );
    let a = d.by_id("a");
    assert_eq!(a.padding[0], Length::Px(12.0));
    let Length::Calc(c) = a.padding[1] else {
        panic!("{:?}", a.padding[1])
    };
    let ctx = a.length_ctx(d.styles.root, (800.0, 600.0));
    assert_eq!(c.resolve(100.0, &ctx), 10.0);
    assert_eq!(c.resolve(10.0, &ctx), 4.0);
}

#[test]
fn hidden_and_display_none_subtrees_have_no_style() {
    let d = doc(r#"<div id="a" hidden><span id="s">x</span></div><p id="p"></p>"#, "");
    assert_eq!(d.by_id("a").display, Display::None);
    let s = d.atoms.get("s").unwrap();
    let n = d
        .tree
        .descendants(d.tree.root())
        .find(|&n| d.tree.element(n).is_some_and(|e| e.id == Some(s)))
        .unwrap();
    assert!(d.styles.get(n).is_none());
    assert_eq!(d.by_id("p").margin[0], LengthAuto::Length(Length::Em(1.0)));
}

/// A button's width is left `auto`: layout gives it its content's, where nothing stretches it (see ruin-layout's
/// `Replaced::control_width`).
#[test]
fn button_width_is_left_auto() {
    let d = doc(r#"<button id="b">Go</button>"#, "");
    let b = d.by_id("b");
    assert_eq!(b.width, Size::Auto);
    assert!(matches!(b.background_color, ColorValue::Color(_)));
}

/// Siblings' subtrees share their styles, even when the styles they alternate between (a card's label, then
/// its button) hash alike: a restyle makes each once.
#[test]
fn alternating_styles_are_shared() {
    let mut html = String::from(r#"<div id="a">"#);
    for i in 0..50 {
        html.push_str(&format!(
            r#"<div class="card"><p class="label">L{i}</p><p class="value">{i}</p><button>Open</button></div>"#
        ));
    }
    html.push_str("</div>");
    let css = ":root { --panel: white; --line: gray } .dark { --panel: black; --line: #333 }
        .card { background: var(--panel); border: 1px solid var(--line); padding: 8px }
        .label { margin: 0; font-size: 11px } .value { margin: 2px 0 6px; font-size: 18px }
        button { padding: 2px 8px; border: 1px solid var(--line); background: var(--panel) }";
    let mut d = doc(&html, css);
    let a = d.node("a");
    let dark = d.atoms.intern("dark");
    d.tree.element_mut(a).unwrap().classes.push(dark);
    d.styles.scratch.made = 0;
    let changes = restyle(
        CascadeInput {
            tree: &d.tree,
            atoms: &mut d.atoms,
            sheets: &d.sheets,
            index: &d.index,
            source: SourceId(0),
            viewport: (800.0, 600.0),
            fonts: None,
        },
        &mut d.styles,
        &[RestyleRoot { node: a, deep: false }],
        &mut d.diags,
    );
    assert_eq!(changes.len(), 201);
    // The grid, then a card, its label, value and button.
    assert_eq!(d.styles.scratch.made, 5);
}

/// Elements with the same `style` attribute share a style as elements matching the same rules do; one whose
/// inline declarations have something to report doesn't, so each is reported where it's written.
#[test]
fn inline_styles_are_shared() {
    let mut html = String::from(r#"<div id="a">"#);
    for i in 0..40 {
        let color = if i % 2 == 0 { "red" } else { "blue" };
        html.push_str(&format!(
            r#"<div style="padding: 4px; background: {color}"><p style="margin: 0">L{i}</p></div>"#
        ));
    }
    html.push_str(r#"<p style="margin: 0; float: sideways">x</p><p style="margin: 0; float: sideways">y</p>"#);
    html.push_str("</div>");
    let mut d = doc(&html, "");
    let a = d.node("a");
    let bad = d.diags.iter().filter(|g| g.code == "invalid-value").count();
    assert_eq!(bad, 2, "{:?}", d.diags);
    let made = |d: &mut Doc, viewport| {
        d.styles.scratch.made = 0;
        restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport,
                fonts: None,
            },
            &mut d.styles,
            &[RestyleRoot { node: a, deep: true }],
            &mut d.diags,
        );
        d.styles.scratch.made
    };
    // At another viewport, none of the styles made before is shared: the outer div, a red and a blue box, the
    // paragraph in each, and the two with a mistake each.
    assert_eq!(made(&mut d, (801.0, 600.0)), 7);
    // Restyled again, the elements share the styles made then, but for the two with a mistake.
    assert_eq!(made(&mut d, (801.0, 600.0)), 2);
    assert_same_as_unshared(&mut d);
    let boxes: Vec<NodeId> = d.tree.children(a).collect();
    let background = |n: NodeId| d.styles.get(n).unwrap().background_color;
    assert_eq!(background(boxes[0]), background(boxes[2]));
    assert_ne!(background(boxes[0]), background(boxes[1]));
}

/// Elements changing from one shared style to another are told apart from the rest just as each would be
/// alone: the same or not, and changed in layout or not.
#[test]
fn shared_changes_are_told_as_alone() {
    let mut html = String::from(r#"<div id="a">"#);
    for i in 0..30 {
        html.push_str(&format!(
            r#"<div class="card"><p class="label">L{i}</p><p class="value">{i}</p><button>Open</button></div>"#
        ));
    }
    html.push_str("</div>");
    let css = ":root { --panel: white; --line: gray } .dark { --panel: black; --line: #333 }
        .card { background: var(--panel); border: 1px solid var(--line); padding: 8px }
        .label { margin: 0; font-size: 11px } .value { margin: 2px 0 6px; font-size: 18px }
        .dark .value { font-size: 20px } .dark .card:nth-child(3n) .label { color: red }
        button { padding: 2px 8px; border: 1px solid var(--line); background: var(--panel) }";
    let mut d = doc(&html, css);
    let a = d.node("a");
    let dark = d.atoms.intern("dark");
    for step in 0..4 {
        let classes = &mut d.tree.element_mut(a).unwrap().classes;
        if step % 2 == 0 {
            classes.push(dark);
        } else {
            classes.retain(|c| *c != dark);
        }
        let nodes: Vec<NodeId> = d.tree.descendants(a).collect();
        let before: Vec<Option<ComputedStyle>> = nodes.iter().map(|&n| d.styles.get(n).cloned()).collect();
        let changes = restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.styles,
            &[RestyleRoot {
                node: a,
                deep: d.index.affects_descendants(Feature::Class(dark)),
            }],
            &mut d.diags,
        );
        let mut want = Vec::new();
        for (&n, old) in nodes.iter().zip(&before) {
            let (Some(old), Some(new)) = (old, d.styles.get(n)) else {
                continue;
            };
            want.extend(Differs::between(old, new).map(|d| StyleChange::of(n, d)));
        }
        let mut got = changes.clone();
        got.sort_by_key(|c| c.node);
        want.sort_by_key(|c| c.node);
        assert_eq!(got, want, "step {step}");
        assert!(got.iter().any(|c| c.layout) && got.iter().any(|c| !c.layout));
    }
}

#[test]
fn before_and_after_styles_inherit_from_their_element() {
    let mut d = doc(
        r#"<p id="a" class="note">x</p><p id="b">y</p><p id="c" class="empty">z</p>"#,
        r#"p { color: blue; font-size: 20px }
        .note::before { content: "Note: " attr(data-x); font-weight: bold }
        .note:after { content: "!"; display: none }
        p::after { color: red }
        .empty::before { content: none }"#,
    );
    let g = d.by_id("a").generated.clone().expect("a generated box");
    let before = g.before.as_ref().expect("a ::before");
    assert_eq!(before.font_weight, 700);
    assert_eq!(before.font_size, 20.0);
    assert_eq!(before.color, d.by_id("a").color);
    assert_eq!(
        before.content,
        Content::Parts(
            [
                crate::style::computed::ContentPart::Text("Note: ".into()),
                crate::style::computed::ContentPart::Attr("data-x".into()),
            ]
            .into()
        )
    );
    // `display: none` and no content generate nothing; nor do the element's own declarations change.
    assert!(g.after.is_none());
    assert!(d.by_id("b").generated.is_none());
    assert!(d.by_id("c").generated.is_none());
    assert_eq!(d.by_id("a").font_weight, d.by_id("b").font_weight);
    assert_same_as_unshared(&mut d);
}

#[test]
fn restyled_pseudo_elements_match_a_fresh_cascade() {
    let css = r#".on::after { content: "\2713  done"; color: green } p::before { content: "-" }"#;
    let mut d = doc(r#"<p id="a">x</p>"#, css);
    assert!(d.by_id("a").generated.as_ref().unwrap().after.is_none());
    let changed = d.add_class("a", "on");
    assert_eq!(changed, ["a"]);
    let fresh = doc(r#"<p id="a" class="on">x</p>"#, css);
    assert_eq!(d.by_id("a").generated, fresh.by_id("a").generated);
    let after = fresh.by_id("a").generated.clone().unwrap().after.clone().unwrap();
    assert_eq!(
        after.content,
        Content::Parts([crate::style::computed::ContentPart::Text("\u{2713} done".into())].into())
    );
}

mod discrete;

/// Every element is tested against the rules with no id, class, tag or attribute to be found by: each one that Ruin's own
/// sheet gains slows down every page.
#[test]
fn few_of_ruins_own_rules_are_tested_on_every_element() {
    let d = doc("<p></p>", "");
    assert!(d.index.universal.len() <= 4, "{}", d.index.universal.len());
}

#[test]
fn a_rule_with_only_an_attribute_applies_in_cascade_order_to_elements_that_have_it() {
    let mut d = doc(
        "<p id='a' data-k='1'></p><p id='b' data-k='2' title=''></p><p id='c'></p>",
        "[data-k] { width: 1px; height: 1px } p { width: 2px } [data-k='2'][title] { height: 3px } :not([data-k]) { height: 4px }",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let px = |n: f32| Size::Length(Length::Px(n));
    for (id, width, height) in [("a", 1.0, 1.0), ("b", 1.0, 3.0), ("c", 2.0, 4.0)] {
        assert_eq!(
            (&d.by_id(id).width, &d.by_id(id).height),
            (&px(width), &px(height)),
            "{id}"
        );
    }
    assert_same_as_unshared(&mut d);
}

#[test]
fn a_filter_on_what_an_svg_draws_warns() {
    let svg = "<svg><g><rect/></g></svg><p>Text</p>";
    for (css, warnings) in [
        ("g { filter: blur(4px) }", 1),
        ("rect { filter: drop-shadow(0 0 4px blue) }", 1),
        ("rect { filter: none }", 0),
        ("svg, p { filter: blur(4px) }", 0),
    ] {
        let d = doc(svg, css);
        assert_eq!(d.diags.len(), warnings, "{css}: {:?}", d.diags);
        assert!(
            d.diags
                .iter()
                .all(|d| d.code == "unsupported-value" && d.help.is_some())
        );
    }
}

#[test]
fn svg_pattern_strokes_warn_at_the_declaration_but_pattern_fills_and_gradient_strokes_do_not() {
    let svg = r##"<svg><defs><pattern id="p" width="1" height="1"/><linearGradient id="g"/></defs>
        <circle fill="url(#p)" stroke="url(#g)"/><rect stroke="url(#p) green"/><ellipse/></svg>"##;
    for (css, warnings) in [("", 1), ("ellipse { stroke: url(#p) }", 2), ("rect {stroke:blue}", 0)] {
        let d = doc(svg, css);
        assert_eq!(d.diags.len(), warnings, "{css}: {:?}", d.diags);
        for diag in &d.diags {
            assert_eq!(diag.code, "unsupported-value");
            assert!(diag.help.is_some());
        }
    }
}
