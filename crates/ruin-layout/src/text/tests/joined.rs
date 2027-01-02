//! Text is shaped as one across runs that differ in their style alone.

use super::*;

/// `text` in runs that end at each of `ends`, their styles 0, 1, 2...
fn cut(e: &mut TextEngine, text: &str, ends: &[usize]) -> Vec<TextRun> {
    let one = run(e, text, 20.0).remove(0);
    let mut from = 0;
    let ends = ends.iter().copied().chain([text.len()]);
    ends.enumerate()
        .map(|(k, to)| TextRun {
            range: std::mem::replace(&mut from, to)..to,
            style: k as u32,
            ..one.clone()
        })
        .collect()
}

#[test]
fn letters_are_shaped_as_one_across_runs() {
    let mut e = TextEngine::new();
    // Kerned pairs, and an `=` that Inter raises between capitals.
    for (text, ends) in [("AVAVA To", &[1, 2, 5][..]), ("I = I", &[1]), ("a -> b", &[3])] {
        let whole = run(&mut e, text, 20.0);
        let whole = e.layout(text, &whole, &unwrapped());
        let runs = cut(&mut e, text, ends);
        let cut = e.layout(text, &runs, &unwrapped());
        let shapes = |p: &Paragraph| p.glyphs.iter().map(|g| (g.glyph, g.x, g.advance)).collect::<Vec<_>>();
        assert_eq!(shapes(&whole), shapes(&cut), "{text}");
        for g in &cut.glyphs {
            let run = runs.iter().find(|r| r.range.contains(&(g.cluster as usize))).unwrap();
            assert_eq!(g.style, run.style, "{text} at {}", g.cluster);
        }
    }
}

#[test]
fn space_between_two_runs_parts_their_letters() {
    let mut e = TextEngine::new();
    let mut runs = cut(&mut e, "AV", &[1]);
    let kerned = e.layout("AV", &runs, &unwrapped()).content_width;
    runs[0].edges = [0.0, 3.0];
    let apart = e.layout("AV", &runs, &unwrapped()).content_width;
    assert!(apart > kerned + 3.5, "{apart} {kerned}");
}
