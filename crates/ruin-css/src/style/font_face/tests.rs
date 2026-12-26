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
            FontSource::Url("fonts/grand.ttf".into()),
        ],
        "WOFF 1 isn't read, so it's left out as a browser leaves out a format it can't"
    );
    assert_eq!(f.weight, Some((300, 700)));
    assert!(f.italic);
    assert_eq!(&*f.ranges, [(0, 0x7F), (0x400, 0x4FF), (0x2000, 0x206F)]);
    assert_eq!(f.display, FontDisplay::Swap);
}

#[test]
fn a_font_face_defaults_to_normal_for_every_character() {
    let (f, diags) = faces("@font-face { font-family: My Font; src: url(a.otf) }");
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(&*f[0].family, "My Font");
    assert_eq!(f[0].weight, Some((400, 400)));
    assert!(!f[0].italic && f[0].ranges.is_empty());
    assert_eq!(f[0].display, FontDisplay::Auto);
    let (f, _) = faces("@font-face { font-family: v; src: url(v.ttf); font-weight: auto }");
    assert_eq!(f[0].weight, None);
}

#[test]
fn a_font_face_without_a_family_or_a_readable_file_is_reported_and_dropped() {
    for css in [
        "@font-face { src: url(a.ttf) }",
        "@font-face { font-family: a }",
        "@font-face { font-family: a; src: url(a.woff) format(woff), url(a.svg) format(svg) }",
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
            size-adjust: 90%; font-display: fast }",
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
    assert_eq!(f[0].weight, Some((400, 400)));
}

#[test]
fn font_faces_keep_their_media() {
    let (f, diags) = faces("@media (min-width: 500px) { @font-face { font-family: a; src: url(a.ttf) } }");
    assert!(diags.is_empty(), "{diags:?}");
    assert!(f[0].media.is_some());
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
