use crate::document::{RenderNote, Viewport};
use crate::render::{FrameCosts, RenderCore, RenderFallback, RenderPath};

use super::*;
use crate::reflector::{CostSource, Reflector};

const PAGE: &str = r#"<style>body { margin: 0 } #glow { width: 40px; height: 40px; box-shadow: 0 0 30px red }
    #box { width: 30px; height: 30px; overflow: hidden }</style>
    <div id="glow"></div><div id="box"><p>Inside</p></div>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 200.0,
        height: 200.0,
        auto_height: false,
    }
}

fn shown(panel: &Document, what: &str) -> bool {
    let tree = panel.tree();
    tree.descendants(tree.root())
        .any(|n| tree.get(n).and_then(|n| n.text()).is_some_and(|t| t.contains(what)))
}

fn mount() -> (Document, Reflector) {
    let mut panel = Document::from_html("reflector.html", "<body><div id=panel></div></body>");
    let root = panel.element_by_id("panel").unwrap();
    let r = Reflector::mount(&mut panel, root).unwrap();
    (panel, r)
}

#[test]
fn the_cost_section_counts_only_while_shown_and_names_what_costs_most() {
    let mut page = Document::from_html("page.html", PAGE);
    page.update(viewport());
    let (mut panel, mut r) = mount();
    // Hidden, it asks for nothing.
    assert!(!r.costs_wanted(&page));
    r.cost.open.set(true);
    assert!(r.costs_wanted(&page), "shown, it counts once");
    let list = page.current().unwrap().display_list.clone();
    let costs = FrameCosts::of_list(&list, page.engine_mut());
    r.show_costs(&page, &costs, false);
    r.update(&mut panel);
    let rows = r.cost.rows.peek();
    let glow = page.element_by_id("glow").unwrap();
    let row = rows.iter().find(|row| row.node == Some(glow)).expect("the glow's row");
    assert!(row.title.contains("div#glow · shadow"), "{row:?}");
    assert!(row.detail.contains("box-shadow: 0 0 30px red"), "{row:?}");
    assert!(shown(&panel, "as the GPU would draw it afresh"));
    // Live counts again every few updates; Count again counts at once.
    r.cost.live.set(false);
    assert!((0..2 * EVERY).all(|_| !r.costs_wanted(&page)));
    r.cost.want.set(1);
    assert!(r.costs_wanted(&page));
    r.cost.live.set(true);
    assert_eq!((0..EVERY).filter(|_| r.costs_wanted(&page)).count(), 1);
}

#[test]
fn the_cost_section_says_why_frames_were_built_again_naming_the_element() {
    let mut page = Document::from_html("page.html", PAGE);
    page.update(viewport());
    let list = page.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(4096);
    core.prepare(&list, page.engine_mut());
    page.note_render(core.last_update().note());
    // A clip patched in place can't be: the core builds again, naming the command.
    let clip = list
        .cmds
        .iter()
        .position(|c| matches!(c, crate::paint::Cmd::PushClip(_)))
        .unwrap();
    page.update(viewport());
    core.patch(&list, std::slice::from_ref(&(clip..clip + 1)), page.engine_mut());
    let u = core.last_update();
    assert_eq!((u.path, u.cmd), (RenderPath::Rebuilt, Some(clip as u32)));
    page.note_render(u.note());
    let boxed = page.element_by_id("box").unwrap();
    let last: RenderNote = page.frame_history().last().unwrap().render.unwrap();
    assert_eq!((last.fallback, last.element), (Some("pass-changed"), Some(boxed)));
    let (mut panel, mut r) = mount();
    r.cost.open.set(true);
    r.inspect(&page);
    r.update(&mut panel);
    let rows = r.cost.rebuilds.peek();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].title.ends_with("rebuilt: pass-changed · div#box"), "{rows:?}");
    assert_eq!(rows[0].node, Some(boxed));
    assert!(shown(&panel, "Why it rebuilt: 1 of the last"));
    // The frame's report keeps why, with the element as text.
    let costs = core.costs(&list);
    let report = FrameReport::of(&page, &costs, CostSource::Renderer, ROWS);
    let rebuilt = report.rebuilt.as_ref().expect("built again");
    assert_eq!(rebuilt.render, Some(RenderFallback::PassChanged));
    assert_eq!(rebuilt.element.as_ref().map(|e| e.label.as_str()), Some("div#box"));
    r.show_report(&page, report);
    r.update(&mut panel);
    assert!(shown(&panel, "It was built again · rebuilt: pass-changed · div#box"));
}

#[test]
fn a_kept_report_names_and_picks_what_the_page_no_longer_has() {
    let mut page = Document::from_html("page.html", PAGE);
    page.update(viewport());
    let list = page.current().unwrap().display_list.clone();
    let costs = FrameCosts::of_list(&list, page.engine_mut());
    let kept = FrameReport::of(&page, &costs, CostSource::List, ROWS);
    let glow = page.element_by_id("glow").unwrap();
    assert_eq!(kept.element_at(10.0, 10.0).map(|e| e.cost.node), Some(Some(glow)));
    // The page moves on without the glow: the kept report still says what it was and where.
    page.remove(glow).unwrap();
    page.update(viewport());
    let (mut panel, mut r) = mount();
    r.cost.open.set(true);
    r.show_report(&page, kept.clone());
    r.update(&mut panel);
    let rows = r.cost.rows.peek();
    let row = rows.iter().find(|row| row.node == Some(glow)).expect("the glow's row");
    assert!(row.title.contains("div#glow · shadow"), "{row:?}");
    assert_eq!(r.cost_report(), Some(&kept));
    let list = page.current().unwrap().display_list.clone();
    let costs = FrameCosts::of_list(&list, page.engine_mut());
    let now = FrameReport::of(&page, &costs, CostSource::List, ROWS);
    assert!(now.elements.iter().all(|e| e.cost.node != Some(glow)));
}

#[test]
fn an_svg_shape_is_said_to_cost_its_fill_not_text_color() {
    let mut page = Document::from_html(
        "svg.html",
        r#"<body style="margin: 0"><svg width="60" height="60"><path id="p" d="M0 0L60 0L30 60Z" fill="red"/></svg></body>"#,
    );
    page.update(viewport());
    let list = page.current().unwrap().display_list.clone();
    let costs = FrameCosts::of_list(&list, page.engine_mut());
    let report = FrameReport::of(&page, &costs, CostSource::List, ROWS);
    // The shape is drawn for the path, or for the svg it's in when its shapes have no boxes of their own.
    let e = report
        .elements
        .iter()
        .find(|e| {
            e.element
                .as_ref()
                .is_some_and(|el| el.label.starts_with("svg") || el.label.starts_with("path"))
        })
        .expect("the shape's cost");
    assert_eq!(e.properties()[0], "fill", "{e:?}");
}
