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
    assert_eq!(f[0].weight, None, "any weight its axis has");
    assert_eq!(f[0].settings, FaceSettings::default());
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
fn bad_font_face_descriptors_are_reported() {
    let (f, diags) = faces(
        "@font-face { font-family: a; src: url(a.ttf); font-weight: heavy; unicode-range: U+zz; color: red;
            size-adjust: -90%; font-language-override: TRK; font-display: fast }",
    );
    assert_eq!(f.len(), 1, "the rule stands with what's valid");
    let codes: Vec<&str> = diags.iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        [
            "invalid-font-descriptor",
            "invalid-font-descriptor",
            "invalid-font-descriptor",
            "invalid-font-descriptor",
            "invalid-font-descriptor",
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

#[test]
fn a_font_face_says_how_its_file_is_drawn() {
    let (f, diags) = faces(
        r#"@font-face {
            font-family: a;
            src: url(a.ttf);
            font-style: oblique 0deg 10deg;
            font-stretch: condensed 150%;
            font-named-instance: "Heavy Wide";
            font-variation-settings: "GRAD" 50, "opsz" 20;
            font-feature-settings: "ss01", "liga" off;
            font-language-override: "SRB";
            size-adjust: 90%;
            ascent-override: 95.5%;
            descent-override: normal;
            line-gap-override: 0%;
        }"#,
    );
    assert!(diags.is_empty(), "{diags:?}");
    let [f] = &f[..] else { panic!("{f:?}") };
    assert!(!f.italic, "one that starts upright is for upright text too");
    assert_eq!(
        f.settings,
        FaceSettings {
            width: Some((75.0, 150.0)),
            slant: Some((0.0, 10.0)),
            named_instance: Some("Heavy Wide".into()),
            variations: Some([(*b"GRAD", 50.0), (*b"opsz", 20.0)].into()),
            features: Some([(*b"liga", 0), (*b"ss01", 1)].into()),
            language: Some(*b"SRB "),
            size_adjust: Some(0.9),
            ascent: Some(0.955),
            descent: None,
            line_gap: Some(0.0),
        }
    );
    // `font-width` is the newer name, and one width stands for both ends.
    let (f, diags) = faces("@font-face { font-family: a; src: url(a.ttf); font-width: 75%; font-style: oblique }");
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(f[0].settings.width, Some((75.0, 75.0)));
    assert_eq!((f[0].italic, f[0].settings.slant), (true, Some((14.0, 14.0))));
    for bad in [
        "font-width: wide",
        "font-width: 75% 100% 125%",
        "font-width: -5%",
        "font-named-instance: Heavy",
        "font-variation-settings: 'wdth'",
        "font-variation-settings: 'wide axis' 3",
        "font-feature-settings: 'ss01' 1.5",
        "ascent-override: 10px",
        "size-adjust: normal",
        "font-style: oblique 100deg",
        "font-style: oblique 1deg 2deg 3deg",
    ] {
        let (_, diags) = faces(&format!("@font-face {{ font-family: a; src: url(a.ttf); {bad} }}"));
        assert_eq!(diags.len(), 1, "{bad}: {diags:?}");
        assert_eq!(diags[0].code, "invalid-font-descriptor", "{bad}");
    }
}
