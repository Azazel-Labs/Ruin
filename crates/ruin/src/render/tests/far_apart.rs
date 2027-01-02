//! Changes apart from each other in one frame: only they are drawn again and written, not what's between them.

use super::*;

const VIEW: Viewport = Viewport {
    width: 1280.0,
    height: 800.0,
    auto_height: false,
};

/// A page of 1024 boxes, 32 in a row, each with a transform of its own, and a core that has drawn it.
struct Grid {
    doc: Document,
    list: DisplayList,
    core: RenderCore,
    replay: Replay,
}

impl Grid {
    fn new() -> Grid {
        let mut html = String::from(
            "<style>body { margin: 0 } .on { background: #ace }
            i { position: absolute; width: 30px; height: 18px; transform: translateX(1px); background: #235 }</style>",
        );
        for k in 0..1024 {
            let (x, y) = (k % 32 * 40, k / 32 * 25);
            html.push_str(&format!("<i id=b{k} style='left:{x}px;top:{y}px'></i>"));
        }
        let mut doc = Document::from_html("grid.html", &html);
        doc.update(VIEW);
        let list = doc.current().unwrap().display_list.clone();
        let (mut core, mut replay) = (RenderCore::new(8192), Replay::default());
        core.set_root_damage(true);
        core.prepare(&list, doc.engine_mut());
        replay.apply(&mut core, "first");
        core.passes_changed();
        Grid {
            doc,
            list,
            core,
            replay,
        }
    }

    /// Changes `boxes` with `change`, and returns the bytes of each write to `buffer`, and what's drawn again.
    fn change(
        &mut self,
        boxes: &[usize],
        buffer: Buffer,
        change: impl Fn(&mut Document, NodeId),
    ) -> (Vec<usize>, Vec<[u32; 4]>) {
        for k in boxes {
            let id = self.doc.element_by_id(&format!("b{k}")).unwrap();
            change(&mut self.doc, id);
        }
        let Damage::Paint(ranges) = self.doc.update(VIEW) else {
            panic!("{boxes:?}: only paint changes")
        };
        self.list
            .patch_scaled(&self.doc.current().unwrap().display_list, &ranges, 1.0);
        assert!(self.core.patch(&self.list, &ranges, self.doc.engine_mut()));
        let writes = self.core.writes().filter(|w| w.buffer == buffer);
        let bytes = writes.map(|w| w.data.len()).collect();
        self.replay.apply(&mut self.core, "changed");
        self.core.passes_changed();
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&self.list, self.doc.engine_mut());
        assert!(self.core.cpu_xforms == fresh.cpu_xforms, "{boxes:?}: transforms");
        assert_eq!(self.core.cpu_colors, fresh.cpu_colors, "{boxes:?}: colors");
        (bytes, self.core.root_damage().unwrap_or_default().to_vec())
    }
}

/// That `drawn` is a small rectangle around each of `boxes`.
fn only_around(boxes: &[usize], drawn: &[[u32; 4]]) {
    assert_eq!(drawn.len(), boxes.len(), "{drawn:?}");
    for k in boxes {
        let (x, y) = ((k % 32 * 40 + 10) as u32, (k / 32 * 25 + 9) as u32);
        let around = |r: &&[u32; 4]| (r[0]..r[0] + r[2]).contains(&x) && (r[1]..r[1] + r[3]).contains(&y);
        let r = drawn
            .iter()
            .find(around)
            .unwrap_or_else(|| panic!("box {k}: {drawn:?}"));
        assert!(r[2] < 50 && r[3] < 30, "box {k}: {r:?}");
    }
}

#[test]
fn what_is_between_two_changes_is_left_alone() {
    let mut grid = Grid::new();
    let ends = [0, 1023];
    let (bytes, drawn) = grid.change(&ends, Buffer::Colors, |doc, id| {
        doc.set_class(id, "on", true);
    });
    assert_eq!(bytes, [4, 4]);
    only_around(&ends, &drawn);
    for x in [2.0, 0.0] {
        let (bytes, drawn) = grid.change(&ends, Buffer::Xforms, |doc, id| {
            doc.set_translate(id, Some((x, 0.0)));
        });
        assert_eq!(bytes, [size_of::<XformRecord>(); 2]);
        only_around(&ends, &drawn);
    }
}

#[test]
fn what_is_copied_between_two_changes_is_not_drawn_again() {
    // The three in the middle are close enough to be written in one copy, with the colors between them.
    let mut grid = Grid::new();
    let boxes = [44, 212, 273, 326, 536, 756];
    let (bytes, drawn) = grid.change(&boxes, Buffer::Colors, |doc, id| {
        doc.set_class(id, "on", true);
    });
    assert_eq!(bytes, [4, 4 * (326 - 212 + 1), 4, 4]);
    only_around(&boxes, &drawn);
    // Transforms four apart are one copy too.
    let boxes = [100, 105];
    let (bytes, drawn) = grid.change(&boxes, Buffer::Xforms, |doc, id| {
        doc.set_translate(id, Some((2.0, 0.0)));
    });
    assert_eq!(bytes, [6 * size_of::<XformRecord>()]);
    only_around(&boxes, &drawn);
}

#[test]
fn many_transforms_apart_are_one_copy() {
    let mut grid = Grid::new();
    let boxes: Vec<_> = (0..1024).step_by(8).collect();
    let (bytes, _) = grid.change(&boxes, Buffer::Xforms, |doc, id| {
        doc.set_translate(id, Some((3.0, 0.0)));
    });
    assert_eq!(bytes, [(1016 + 1) * size_of::<XformRecord>()]);
}
