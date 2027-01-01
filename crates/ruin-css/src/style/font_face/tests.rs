use super::*;

fn faces(css: &str) -> (Vec<FontFaceRule>, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let sheet = crate::style::parse_sheet(
        css,
        SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut crate::dom::Atoms::default(),
        &mut diags,
    );
    (sheet.font_faces, diags)
}

#[test]
fn a_font_face_names_its_family_files_weights_style_and_characters() {
    let (f, diags) = faces(
        r#"@font-face {
            font-family: "Grand Hotel";
            src: local(Grand Hotel), url(fonts/grand.woff2) format("woff2"), url('fonts/grand.woff') format(woff),
                url(fonts/grand.ttf) format(truetype) tech(variations, color-svg);
            font-weight: 300 bold;
            font-style: oblique 10deg;
            unicode-range: U+0-7F, u+4??, U+2000-206F;
            font-display: swap;
        }"#,
    );
    assert!(diags.is_empty(), "{diags:?}");
    let [f] = &f[..] else { panic!("{f:?}") };
    assert_eq!(&*f.family, "Grand Hotel");
    assert_eq!(
        f.sources,
        [
            FontSource::Local("Grand Hotel".into()),
            FontSource::Url("fonts/grand.woff2".into()),
            FontSource::Url("fonts/grand.woff".into()),
            FontSource::Url("fonts/grand.ttf".into()),
        ]
    );
    assert_eq!(f.weight, Some((300, 700)));
    assert_eq!(f.style, FaceStyle::Oblique(10.0, 10.0));
    assert_eq!(&*f.ranges, [(0, 0x7F), (0x400, 0x4FF), (0x2000, 0x206F)]);
    assert_eq!(f.display, FontDisplay::Swap);
}

#[test]
fn a_font_face_defaults_to_the_font_s_own_for_every_character() {
    let (f, diags) = faces("@font-face { font-family: My Font; src: url(a.otf) }");
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(&*f[0].family, "My Font");
    assert_eq!((f[0].weight, f[0].width, f[0].style), (None, None, FaceStyle::Auto));
    assert!(f[0].ranges.is_empty());
    assert_eq!(f[0].display, FontDisplay::Auto);
    let (f, _) = faces("@font-face { font-family: v; src: url(v.ttf); font-weight: normal; font-style: normal }");
    assert_eq!((f[0].weight, f[0].style), (Some((400, 400)), FaceStyle::Normal));
}

#[test]
fn a_font_face_leans_by_an_angle_or_two() {
    let of = |style: &str| {
        let (f, diags) = faces(&format!(
            "@font-face {{ font-family: a; src: url(a.ttf); font-style: {style} }}"
        ));
        (f[0].style, diags.len())
    };
    assert_eq!(of("oblique"), (FaceStyle::Oblique(14.0, 14.0), 0));
    assert_eq!(of("oblique 10deg"), (FaceStyle::Oblique(10.0, 10.0), 0));
    assert_eq!(of("oblique 0.05turn -10deg"), (FaceStyle::Oblique(-10.0, 18.0), 0));
    assert_eq!(of("italic"), (FaceStyle::Italic, 0));
    for bad in ["oblique 91deg", "italic 10deg", "oblique 1deg 2deg 3deg", "leaning"] {
        assert_eq!(of(bad), (FaceStyle::Auto, 1), "{bad}");
    }
}

#[test]
fn a_font_face_takes_widths_and_where_its_axes_are() {
    let of = |more: &str| {
        let (f, diags) = faces(&format!("@font-face {{ font-family: a; src: url(a.ttf); {more} }}"));
        (f[0].clone(), diags.len())
    };
    for (css, width) in [
        ("", None),
        ("font-width: normal", Some((100.0, 100.0))),
        ("font-stretch: condensed", Some((75.0, 75.0))),
        ("font-width: 150% semi-condensed", Some((87.5, 150.0))),
    ] {
        let (f, reported) = of(css);
        assert_eq!((f.width, reported), (width, 0), "{css}");
    }
    let (f, reported) = of("font-variation-settings: 'wght' 650, \"GRAD\" -20");
    assert_eq!(
        (&*f.variations, reported),
        (&[(*b"GRAD", -20.0), (*b"wght", 650.0)][..], 0)
    );
    for bad in [
        "font-width: wide",
        "font-width: 1% 2% 3%",
        "font-variation-settings: wght 1",
    ] {
        let (f, reported) = of(bad);
        assert_eq!((f.width, f.variations.len(), reported), (None, 0, 1), "{bad}");
    }
}

#[test]
fn a_font_face_sizes_its_font_and_its_lines() {
    let of = |more: &str| {
        let (f, diags) = faces(&format!("@font-face {{ font-family: a; src: url(a.ttf); {more} }}"));
        (f[0].metrics, diags.len())
    };
    let own = FaceMetrics::default();
    assert_eq!(of(""), (own, 0));
    assert_eq!(of("size-adjust: 90%"), (FaceMetrics { size: 0.9, ..own }, 0));
    let (ascent, descent, line_gap) = (Some(1.1), Some(0.0), Some(0.25));
    assert_eq!(
        of("ascent-override: 110%; descent-override: 0%; line-gap-override: 25%"),
        (
            FaceMetrics {
                ascent,
                descent,
                line_gap,
                ..own
            },
            0
        )
    );
    assert_eq!(of("ascent-override: 50%; ascent-override: normal"), (own, 0));
    for bad in [
        "size-adjust: -1%",
        "size-adjust: normal",
        "ascent-override: -1%",
        "line-gap-override: 10px",
    ] {
        assert_eq!(of(bad), (own, 1), "{bad}");
    }
}

#[test]
fn a_font_face_without_a_family_or_a_readable_file_is_reported_and_dropped() {
    for css in [
        "@font-face { src: url(a.ttf) }",
        "@font-face { font-family: a }",
        "@font-face { font-family: a; src: url(a.eot) format(embedded-opentype), url(a.svg) format(svg) }",
        "@font-face { font-family: serif; src: url(a.ttf) }",
    ] {
        let (f, diags) = faces(css);
        assert!(f.is_empty(), "{css}");
        assert!(diags.iter().any(|d| d.code == "invalid-font-face"), "{css}: {diags:?}");
    }
}

#[test]
fn bad_and_unsupported_font_face_descriptors_are_reported() {
    let (f, diags) = faces(
        "@font-face { font-family: a; src: url(a.ttf); font-weight: heavy; unicode-range: U+zz; color: red;
            font-named-instance: auto; font-display: fast }",
    );
    assert_eq!(f.len(), 1, "the rule stands with what's valid");
    let codes: Vec<&str> = diags.iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        [
            "invalid-font-descriptor",
            "invalid-font-descriptor",
            "invalid-font-descriptor",
            "unsupported-font-descriptor",
            "invalid-font-descriptor"
        ]
    );
    assert_eq!(f[0].weight, None);
}

#[test]
fn font_faces_keep_their_media() {
    let (f, diags) = faces("@media (min-width: 500px) { @font-face { font-family: a; src: url(a.ttf) } }");
    assert!(diags.is_empty(), "{diags:?}");
    assert!(f[0].media.is_some());
    let (f, diags) = faces(
        "@media not all { @media all { @font-face { font-family: a; src:url(a.ttf) } } }
        @media not all, all { @font-face { font-family: b; src:url(b.ttf) } }",
    );
    assert!(diags.is_empty());
    assert_eq!(f.len(), 1);
    assert_eq!(&*f[0].family, "b");
}

#[test]
fn escapes_in_a_font_face_mean_the_characters_they_stand_for() {
    let (f, diags) = faces(
        r#"@font-face {
            \66 ont-family: \47 rand Hotel;
            src: \75 rl(\66 onts/a\)b.woff2) \66 ormat("\77 off2"), url("say \"hi\"\2e ttf");
            font-weight: \62 old;
        }"#,
    );
    assert!(diags.is_empty(), "{diags:?}");
    let [f] = &f[..] else { panic!("{f:?}") };
    assert_eq!(&*f.family, "Grand Hotel");
    assert_eq!(
        f.sources,
        [
            FontSource::Url("fonts/a)b.woff2".into()),
            FontSource::Url("say \"hi\".ttf".into()),
        ]
    );
    assert_eq!(f.weight, Some((700, 700)));
}
