//! Fonts picked by width, set along their axes, and thickened for want of a bold.

use super::super::tuned::{embolden, weight_order};
use super::*;
use crate::style::computed::{
    AdjustMetric, ComputedStyle, FontSizeAdjust, FontStyle, FontSynthesis, FontVariations, StyleSynthesis,
};

pub(in crate::text) fn style(family: &str, weight: u16, details: FontDetails) -> ComputedStyle {
    let mut s = ComputedStyle::initial();
    s.font_family = Arc::from([Arc::from(family)]);
    s.font_weight = weight;
    s.font_details = Some(Arc::new(details));
    s
}

fn axes(list: &[(&[u8; 4], f32)]) -> FontVariations {
    list.iter().map(|&(tag, v)| (*tag, v)).collect()
}

/// The ink of `c` in `font`: how much of the em square it covers, near enough to tell weights apart.
fn ink(e: &mut TextEngine, font: FontId, c: char) -> f32 {
    let glyph = e.fonts[font.0 as usize].glyph(c).unwrap();
    let mut area = 0.0;
    for contour in e.outline(font, glyph).iter() {
        for s in contour {
            let p: Vec<[f32; 2]> = match s {
                OutlineSegment::Line(p) => p.to_vec(),
                OutlineSegment::Quad(p) => p.to_vec(),
                OutlineSegment::Cubic(p) => p.to_vec(),
            };
            area += p.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum::<f32>();
        }
    }
    0.5 * area.abs()
}

#[test]
fn the_nearest_weight_is_the_one_css_says() {
    let pick = |asked: u16, have: &[u16]| *have.iter().min_by_key(|&&w| weight_order(asked, (w, w))).unwrap();
    // From 400 to 500: heavier up to 500, then lighter, then heavier still.
    assert_eq!(pick(400, &[300, 500, 600]), 500);
    assert_eq!(pick(450, &[400, 500]), 500);
    assert_eq!(pick(500, &[300, 600]), 300);
    assert_eq!(pick(400, &[600, 700]), 600);
    // Light text looks for lighter first, and bold for bolder.
    assert_eq!(pick(300, &[100, 350]), 100);
    assert_eq!(pick(300, &[400, 700]), 400);
    assert_eq!(pick(600, &[500, 900]), 900);
    assert_eq!(pick(800, &[300, 700]), 700);
    // A variable font's range is where it is.
    assert_eq!(weight_order(650, (100, 900)), 0);
    assert_eq!(weight_order(950, (100, 900)), 1050);
}

/// The face an `@font-face` rule for `family` with the descriptors `more` makes of `data`.
pub(in crate::text) fn ruled(e: &mut TextEngine, family: &str, data: &[u8], more: &str) -> usize {
    let css = format!("@font-face {{ font-family: {family}; src: url(a.ttf); {more} }}");
    let mut diags = Vec::new();
    let sheet = crate::style::parse_sheet(
        &css,
        Default::default(),
        0,
        crate::style::Origin::Author,
        &mut crate::dom::Atoms::default(),
        &mut diags,
    );
    assert!(diags.is_empty(), "{diags:?}");
    e.add_ruled_face(&sheet.font_faces[0], data.to_vec()).unwrap()
}

/// `font` with its axes called something else: an axis `from` made `to`, with the numbers its `fvar` gives it.
fn with_axis(font: &[u8], from: &[u8; 4], to: &[u8; 4], numbers: [f32; 3]) -> Vec<u8> {
    let mut font = font.to_vec();
    let count = usize::from(u16::from_be_bytes([font[4], font[5]]));
    let record = (0..count)
        .map(|i| 12 + 16 * i)
        .find(|&r| &font[r..r + 4] == b"fvar")
        .unwrap();
    let table = u32::from_be_bytes(font[record + 8..record + 12].try_into().unwrap()) as usize;
    let axis = (table..font.len() - 4).find(|&i| &font[i..i + 4] == from).unwrap();
    font[axis..axis + 4].copy_from_slice(to);
    for (i, n) in numbers.into_iter().enumerate() {
        let at = axis + 4 + 4 * i;
        font[at..at + 4].copy_from_slice(&((n * 65536.0) as i32).to_be_bytes());
    }
    font
}

#[test]
fn a_family_s_width_is_matched_before_its_style_and_weight() {
    let mut e = TextEngine::new();
    let narrow = ruled(&mut e, "wide", INTER, "font-width: 75%");
    let normal = ruled(&mut e, "wide", INTER, "font-weight: 700; font-style: italic");
    let wide = ruled(&mut e, "wide", INTER, "font-width: 150%");
    let mut pick = |width: f32| {
        let mut details = FontDetails::default();
        details.width = width;
        let font = e.choose_for(&style("wide", 400, details)).font;
        e.instance_of[font.0 as usize].0
    };
    assert_eq!(pick(100.0), normal, "though it's bold and italic");
    assert_eq!(pick(50.0), narrow);
    // Narrow text looks for narrower first, and wide text for wider.
    assert_eq!(pick(90.0), narrow);
    assert_eq!(pick(110.0), wide);
    assert_eq!(pick(200.0), wide);
}

#[test]
fn text_leans_along_a_font_s_own_axis() {
    // Inter's weight axis, called a slant: the further it leans, the lighter it is.
    let slanted = with_axis(INTER, b"wght", b"slnt", [-20.0, 0.0, 0.0]);
    let mut e = TextEngine::new();
    ruled(&mut e, "own", &slanted, "");
    ruled(&mut e, "some", &slanted, "font-style: oblique 0deg 10deg");
    ruled(&mut e, "upright", &slanted, "font-style: normal");
    let mut at = |family: &str, lean: FontStyle, slnt: Option<f32>| {
        let mut details = FontDetails::default();
        details.variations = slnt.map(|v| axes(&[(b"slnt", v)])).unwrap_or_default();
        let mut s = style(family, 400, details);
        s.font_style = lean;
        let choice = e.choose_for(&s);
        (e.drawn_as(choice.font), choice.synthetic_italic)
    };
    let mut set = |family: &str, v: f32| at(family, FontStyle::Normal, Some(v)).0;
    let (own, some, upright) = (set("own", -14.0), set("some", -10.0), set("upright", 0.0));
    let steep = set("own", -20.0);
    // Italic and `oblique` lean by 14 degrees, or as far as the rule goes.
    assert_eq!(at("own", FontStyle::Italic, None), (own, false));
    assert_eq!(at("own", FontStyle::Oblique(14.0), None), (own, false));
    assert_eq!(
        at("own", FontStyle::Oblique(45.0), None),
        (steep, false),
        "as far as the axis goes"
    );
    assert_eq!(at("some", FontStyle::Italic, None), (some, false));
    // Text that doesn't lean, in a font that needn't.
    assert_eq!(
        at("some", FontStyle::Normal, None).0,
        at("some", FontStyle::Normal, Some(0.0)).0
    );
    // A face that's upright by its rule is slanted as any other.
    assert_eq!(at("upright", FontStyle::Italic, None), (upright, true));
}

#[test]
fn text_sets_a_variable_font_s_axes_over_its_weight_and_its_rule() {
    let mut e = TextEngine::new();
    let mut at = |weight: u16, list: &[(&[u8; 4], f32)]| {
        let mut details = FontDetails::default();
        details.variations = axes(list);
        e.choose_for(&style("inter", weight, details)).font
    };
    let regular = at(400, &[]);
    let heavy = at(400, &[(b"wght", 900.0)]);
    let far = at(400, &[(b"wght", 5000.0)]);
    let unknown = at(400, &[(b"ZZZZ", 3.0)]);
    assert_ne!(heavy, regular);
    assert_eq!(far, heavy, "no further than the axis goes");
    assert_eq!(unknown, regular, "an axis the font hasn't changes nothing");
    assert_eq!(regular, e.choose(&[Arc::from("inter")], 400, FontStyle::Normal).font);
    let bold = e.choose(&[Arc::from("inter")], 900, FontStyle::Normal).font;
    assert_eq!(ink(&mut e, heavy, 'H'), ink(&mut e, bold, 'H'));
    assert!(ink(&mut e, heavy, 'H') > 1.5 * ink(&mut e, regular, 'H'));

    // A rule's axes win over the weight, and the text's over the rule's.
    ruled(&mut e, "ruled", INTER, "font-variation-settings: 'wght' 900");
    let by_rule = e.choose(&[Arc::from("ruled")], 400, FontStyle::Normal).font;
    assert_eq!(ink(&mut e, by_rule, 'H'), ink(&mut e, bold, 'H'));
    let mut details = FontDetails::default();
    details.variations = axes(&[(b"wght", 400.0)]);
    let own = e.choose_for(&style("ruled", 700, details)).font;
    assert_eq!(ink(&mut e, own, 'H'), ink(&mut e, regular, 'H'));
}

#[test]
fn bold_is_made_for_a_font_that_has_none() {
    let mut e = TextEngine::new();
    e.add_face("one", INTER.to_vec(), FaceInfo::default()).unwrap();
    let one = [Arc::from("one")];
    let regular = e.choose(&one, 400, FontStyle::Normal).font;
    let bold = e.choose(&one, 700, FontStyle::Normal).font;
    let medium = e.choose(&one, 500, FontStyle::Normal).font;
    assert_eq!(e.drawn_as(medium), regular, "not bold enough to need one");
    assert_ne!(bold, regular);
    for c in ['H', 'o', 'g', 'i', '8'] {
        let (thin, thick) = (ink(&mut e, regular, c), ink(&mut e, bold, c));
        assert!(thick > 1.15 * thin && thick < 2.0 * thin, "{c}: {thin} to {thick}");
    }
    // A space, and a glyph the font has no shape for, have nothing to thicken.
    let space = e.fonts[bold.0 as usize].glyph(' ').unwrap();
    assert!(e.outline(bold, space).iter().all(Vec::is_empty));
    assert!(e.outline(bold, 60_000).is_empty());
    // The letters keep the room they had, so nothing around them moves.
    let width = |e: &mut TextEngine, font: FontId| e.shaper.shape_line(&e.fonts[font.0 as usize], "Hog").width;
    assert_eq!(width(&mut e, bold), width(&mut e, regular));

    let mut details = FontDetails::default();
    details.synthesis = FontSynthesis {
        weight: false,
        style: StyleSynthesis::None,
        ..FontSynthesis::default()
    };
    let mut s = style("one", 700, details);
    s.font_style = FontStyle::Italic;
    let choice = e.choose_for(&s);
    assert_eq!(
        (e.drawn_as(choice.font), choice.synthetic_italic),
        (regular, false),
        "`font-synthesis: none`"
    );
    // A bold of its own is used as it is, whether its rule or the file says that's what it is.
    ruled(&mut e, "own", INTER, "font-weight: 400");
    ruled(&mut e, "own", INTER, "font-weight: 700");
    let own = e.choose(&[Arc::from("own")], 700, FontStyle::Normal).font;
    let mut bold_file = with_axis(INTER, b"wght", b"ZZZZ", [0.0, 0.0, 1.0]);
    let os2 = (0..64)
        .map(|i| 12 + 16 * i)
        .find(|&r| &bold_file[r..r + 4] == b"OS/2")
        .unwrap();
    let os2 = u32::from_be_bytes(bold_file[os2 + 8..os2 + 12].try_into().unwrap()) as usize;
    bold_file[os2 + 4..os2 + 6].copy_from_slice(&700u16.to_be_bytes());
    ruled(&mut e, "file", &bold_file, "");
    let file = e.choose(&[Arc::from("file")], 700, FontStyle::Normal).font;
    let plain = e.choose(&[Arc::from("file")], 400, FontStyle::Normal).font;
    assert_eq!(e.drawn_as(file), plain);
    assert!(
        ink(&mut e, own, 'H') > 1.3 * ink(&mut e, regular, 'H'),
        "its axis, not made bold"
    );
}

#[test]
fn oblique_only_keeps_italic_text_out_of_faces_that_lean() {
    let mut e = TextEngine::new();
    let upright = ruled(&mut e, "two", INTER, "font-style: normal");
    let leaning = ruled(&mut e, "two", INTER, "font-style: oblique");
    let mut pick = |lean: FontStyle, family: &str, how: StyleSynthesis| {
        let mut details = FontDetails::default();
        details.synthesis = FontSynthesis {
            style: how,
            ..FontSynthesis::default()
        };
        let mut s = style(family, 400, details);
        s.font_style = lean;
        let choice = e.choose_for(&s);
        (e.instance_of[choice.font.0 as usize].0, choice.synthetic_italic)
    };
    let oblique = FontStyle::Oblique(FontStyle::OBLIQUE);
    assert_eq!(pick(FontStyle::Italic, "two", StyleSynthesis::Auto), (leaning, false));
    assert_eq!(pick(FontStyle::Italic, "two", StyleSynthesis::None), (leaning, false));
    assert_eq!(
        pick(FontStyle::Italic, "two", StyleSynthesis::ObliqueOnly),
        (upright, false)
    );
    assert_eq!(pick(oblique, "two", StyleSynthesis::ObliqueOnly), (leaning, false));
}

#[test]
fn oblique_text_slants_upright_letters_rather_than_draw_italics() {
    let mut e = TextEngine::new();
    let upright = ruled(&mut e, "two", INTER, "font-style: normal");
    let italic = ruled(&mut e, "two", INTER, "font-style: italic");
    let only = ruled(&mut e, "one", INTER, "font-style: italic");
    let mut pick = |lean: FontStyle, family: &str| {
        let mut s = style(family, 400, FontDetails::default());
        s.font_style = lean;
        let choice = e.choose_for(&s);
        (e.instance_of[choice.font.0 as usize].0, choice.synthetic_italic)
    };
    let oblique = FontStyle::Oblique(FontStyle::OBLIQUE);
    assert_eq!(pick(oblique, "two"), (upright, true));
    assert_eq!(pick(FontStyle::Italic, "two"), (italic, false));
    assert_eq!(pick(oblique, "one"), (only, false), "there's no other");
}

#[test]
fn a_later_rule_for_the_same_face_counts() {
    let mut e = TextEngine::new();
    e.add_face("own", INTER.to_vec(), FaceInfo::default());
    let pick = |e: &mut TextEngine| {
        let font = e.choose_for(&style("own", 400, FontDetails::default())).font;
        e.instance_of[font.0 as usize].0
    };
    let hosts = pick(&mut e);
    let first = ruled(&mut e, "own", INTER, "size-adjust: 50%");
    assert_ne!(first, hosts);
    assert_eq!(pick(&mut e), first);
    let second = ruled(&mut e, "own", INTER, "size-adjust: 200%");
    assert_eq!(pick(&mut e), second);
}

#[test]
fn a_page_s_own_inter_hides_the_built_in_one() {
    let mut e = TextEngine::new();
    let own = ruled(&mut e, "Inter", INTER, "");
    let mut pick = |family: &str, italic: bool| {
        let choice = e.choose(&[Arc::from(family)], 400, FontStyle::when(italic));
        (e.instance_of[choice.font.0 as usize].0, choice.synthetic_italic)
    };
    assert_eq!(pick("inter", false), (own, false));
    assert_eq!(pick("inter", true), (own, true), "not the built-in's italic");
    assert_eq!(pick("sans-serif", true), (1, false), "which is still the built-in");
}

#[test]
fn thicker_letters_grow_outward_and_their_holes_shrink() {
    let square = |a: f32, b: f32, reversed: bool| {
        let mut p = [[a, a], [b, a], [b, b], [a, b]];
        if reversed {
            p.reverse();
        }
        (0..4)
            .map(|i| OutlineSegment::Line([p[i], p[(i + 1) % 4]]))
            .collect::<Vec<_>>()
    };
    let corners = |c: &[OutlineSegment]| {
        let x = c.iter().map(|s| match s {
            OutlineSegment::Line(p) => p[0][0],
            _ => unreachable!(),
        });
        (x.clone().fold(f32::MAX, f32::min), x.fold(f32::MIN, f32::max))
    };
    let half = 1.0 / 48.0;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
    // Whichever way the font's outlines go around.
    for reversed in [false, true] {
        let mut ring = [square(0.0, 1.0, reversed), square(0.25, 0.75, !reversed)];
        embolden(&mut ring, 1.0);
        let (outer, hole) = (corners(&ring[0]), corners(&ring[1]));
        assert!(near(outer.0, -half) && near(outer.1, 1.0 + half), "{outer:?}");
        assert!(near(hole.0, 0.25 + half) && near(hole.1, 0.75 - half), "{hole:?}");
    }
    // Nothing to move by: a contour of one point, or none.
    let mut dot = [vec![OutlineSegment::Line([[0.5, 0.5]; 2])], Vec::new()];
    embolden(&mut dot, 1.0);
    assert_eq!(dot[0], [OutlineSegment::Line([[0.5, 0.5]; 2])]);
}

#[test]
fn points_in_one_place_are_thickened_as_one() {
    let contour = |p: &[[f32; 2]]| -> Vec<OutlineSegment> {
        (0..p.len())
            .map(|i| OutlineSegment::Line([p[i], p[(i + 1) % p.len()]]))
            .collect()
    };
    let ends = |c: &[OutlineSegment]| -> Vec<[f32; 2]> {
        c.iter()
            .map(|s| match s {
                OutlineSegment::Line(p) => p[0],
                _ => unreachable!(),
            })
            .collect()
    };
    let mut plain = [contour(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]])];
    embolden(&mut plain, 1.0);
    let plain = ends(&plain[0]);
    // A hundred thousand points where the last corner is, none quite where another is, the first of them before the rest.
    let many: Vec<[f32; 2]> = std::iter::once([0.0, 1e-9])
        .chain([[0.0, 1.0], [1.0, 1.0], [1.0, 0.0]])
        .chain((0..100_000).map(|i| [(i % 300) as f32 * 1e-9, (i / 300) as f32 * 1e-9]))
        .collect();
    let mut thick = [contour(&many)];
    let began = std::time::Instant::now();
    embolden(&mut thick, 1.0);
    // Each point against each other would be ten thousand million steps.
    assert!(began.elapsed().as_secs() < 20);
    let thick = ends(&thick[0]);
    let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5;
    assert!((0..3).all(|i| near(thick[i + 1], plain[i])), "{plain:?}");
    assert!(near(thick[0], plain[3]) && thick[4..].iter().all(|&p| near(p, plain[3])));
}

#[test]
fn an_axis_from_its_most_to_its_least_is_ignored() {
    let backwards = with_axis(INTER, b"wght", b"wght", [900.0, 400.0, 100.0]);
    let mut e = TextEngine::new();
    for (family, more) in [("plain", ""), ("ranged", "font-weight: 100 900")] {
        let face = ruled(&mut e, family, &backwards, more);
        assert_eq!(e.faces[face].info.variable_weight, None);
        assert!(e.faces[face].reach.axes.iter().all(|a| &a.tag != b"wght"));
        for weight in [100, 400, 900] {
            e.choose_for(&style(family, weight, FontDetails::default()));
        }
    }
    e.add_face("added", backwards, FaceInfo::default()).unwrap();
    e.choose_for(&style("added", 900, FontDetails::default()));
}

/// What `ch` and `ic` are of a font is worked out once, for each font apart, and a font added later has its own.
#[test]
fn a_fonts_units_are_worked_out_once() {
    let mut e = TextEngine::new();
    let sans = style("sans-serif", 400, FontDetails::default());
    let first = e.font_units(&sans);
    assert_eq!((e.font_units(&sans), e.units.len()), (first, 1));
    e.add_face("one", INTER.to_vec(), FaceInfo::default()).unwrap();
    let one = e.font_units(&style("one", 400, FontDetails::default()));
    // Drawn half as big, it's a font of its own.
    let size_adjust = Some(FontSizeAdjust {
        metric: AdjustMetric::ExHeight,
        value: Some(one.ex / 2.0),
    });
    let mut details = FontDetails::default();
    details.size_adjust = size_adjust;
    let half = e.font_units(&style("one", 400, details));
    assert!((half.ch - one.ch / 2.0).abs() < 1e-3, "{half:?} {one:?}");
    assert_eq!(e.font_units(&style("one", 400, FontDetails::default())), one);
}
