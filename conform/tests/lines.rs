//! The pages in `lines/`, each about one part of how lines of text are laid out: inline boxes, `vertical-align`, indents,
//! empty lines, and pictures and form controls in them. Every element with an `id` is where `expected.txt` has it, as
//! the specification says and headless Chrome drew it, to half a pixel. A page's rows are the children of its body, with
//! ids of one letter, and what's in a row has that letter and a number: places are compared within the row, so that one
//! difference isn't told again by every row under it.

use std::collections::BTreeMap;

use ruin::{Document, FaceInfo, Viewport};

/// As the pages were measured.
const VIEW: Viewport = Viewport {
    width: 1000.0,
    height: 3000.0,
    auto_height: false,
};

#[test]
fn lines_are_laid_out_as_the_standard_says() {
    let home = ruin_conform::home();
    let font = ruin_conform::ahem(&home).expect("the font loads");
    let lines = home.join("lines");
    let expected = std::fs::read_to_string(lines.join("expected.txt")).expect("what's expected");
    let mut pages: BTreeMap<&str, BTreeMap<&str, [f32; 4]>> = BTreeMap::new();
    for line in expected.lines().filter(|l| !l.starts_with('#')) {
        let mut words = line.split(' ');
        let (page, id) = (words.next().unwrap(), words.next().unwrap());
        let sides: Vec<f32> = words.map(|w| w.parse().unwrap()).collect();
        let rect = <[f32; 4]>::try_from(sides).unwrap_or_else(|_| panic!("four numbers: {line}"));
        pages.entry(page).or_default().insert(id, rect);
    }
    assert!(pages.len() >= 16, "only {} pages", pages.len());
    let mut wrong = Vec::new();
    for (page, wants) in &pages {
        let html = std::fs::read_to_string(lines.join(format!("{page}.html"))).expect("the page reads");
        let mut doc = Document::from_html(page, &html);
        doc.add_font("ahem", font.clone(), FaceInfo::default());
        let frame = doc.frame(VIEW);
        let of = |id: &str| {
            let b = frame.layout.box_of(doc.element_by_id(id)?)?;
            Some([b.rect.x, b.rect.y, b.rect.w, b.rect.h])
        };
        for (id, want) in wants {
            let row = &id[..1];
            let top = |r: Option<[f32; 4]>| r.map_or(0.0, |r| r[1]);
            let (above, over) = (top(of(row)), top(wants.get(row).copied()));
            let want = [want[0], want[1] - over, want[2], want[3]];
            match of(id).map(|[x, y, w, h]| [x, y - above, w, h]) {
                Some(got) if got.iter().zip(&want).all(|(a, b)| (a - b).abs() <= 0.5) => {}
                got => wrong.push(format!("{page} {id}: {got:?}, not {want:?}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
