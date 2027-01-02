use super::*;
fn registry(css: &str) -> (Arc<Registry>, Vec<crate::dom::Diagnostic>) {
    let mut diags = Vec::new();
    let sheet = crate::style::parse_sheet(
        css,
        crate::dom::SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut crate::dom::Atoms::default(),
        &mut diags,
    );
    let sheets = [sheet];
    let media = crate::style::media::Matches::new(&sheets, (800.0, 600.0).into());
    let layers = crate::style::layers::LayerOrder::new(&sheets, &media);
    (Arc::new(Registry::new(&sheets, &media, &layers)), diags)
}
fn style(registry: &Arc<Registry>, name: &str) -> Style {
    let mut computed = crate::style::ComputedStyle {
        list_style_type: crate::style::lists::Type::Counter(Style::Named(name.into())),
        ..crate::style::ComputedStyle::default()
    };
    registry.compute(&mut computed);
    let crate::style::lists::Type::Counter(style) = computed.list_style_type else {
        panic!()
    };
    style
}
#[test]
fn descriptors_validate_individually_and_invalid_rules_do_not_replace_valid_rules() {
    let (registry, diags) = registry(
        r#"
@counter-style marks {system:cyclic;symbols:X Y;prefix:'[';suffix:']';suffix:'bad' !important;range:1 4;range:4 1}
@counter-style marks {system:numeric;symbols:Z}
@counter-style marks {system:extends decimal;symbols:Q}
@counter-style decimal {system:cyclic;symbols:Z}
@counter-style bad name {symbols:Z}
@counter-style signs {system:numeric;symbols:zero one;negative:'(' ')';range:infinite infinite}
@counter-style fixed {system:fixed -1;symbols:A B C}
@counter-style sums {system:additive;additive-symbols:A 3,2 B;additive-symbols:2 B,3 A}
@counter-style unsupported {symbols:X;pad:-3 '0';speak-as:words;future:yes}
"#,
    );
    assert_eq!(diags.len(), 10, "{diags:?}");
    let marks = style(&registry, "marks");
    assert_eq!((marks.prefix(), marks.suffix()), ("[", "]"));
    assert_eq!(marks.format(2), "Y");
    assert_eq!(marks.format(5), "5");
    assert_eq!(style(&registry, "fixed").format(-1), "A");
    assert_eq!(style(&registry, "fixed").format(1), "C");
    assert_eq!(style(&registry, "signs").format(-3), "(oneone)");
    assert_eq!(style(&registry, "sums").format(4), "4");
    assert_eq!(style(&registry, "sums").format(5), "AB");
}
#[test]
fn extends_cycles_keep_each_members_descriptors_and_fallback_cycles_can_still_succeed() {
    let (r, d) = registry(
        r#"
@counter-style a{system:extends b;prefix:'A';suffix:'a'}
@counter-style b{system:extends a;prefix:'B';suffix:'b'}
@counter-style child{system:extends b;suffix:'child'}
@counter-style odd{system:cyclic;symbols:O;range:1 1,3 3;fallback:even}
@counter-style even{system:cyclic;symbols:E;range:2 2,4 4;fallback:odd}
@counter-style missing{system:extends unknown;suffix:')'}
@counter-style empty{system:symbolic;symbols:'';range:infinite infinite}
"#,
    );
    assert!(d.is_empty(), "{d:?}");
    for (name, prefix, suffix) in [
        ("a", "A", "a"),
        ("b", "B", "b"),
        ("child", "B", "child"),
        ("missing", "", ")"),
    ] {
        let s = style(&r, name);
        assert_eq!((s.prefix(), s.suffix()), (prefix, suffix));
        assert_eq!(s.format(-3), "-3");
    }
    let odd = style(&r, "odd");
    for (n, want) in [(1, "O"), (2, "E"), (3, "O"), (4, "E"), (5, "5")] {
        assert_eq!(odd.format(n), want);
    }
    assert_eq!(style(&r, "empty").format(i32::MAX), "");
    assert_eq!(style(&r, "empty").format(i32::MIN), "-");
    assert!(matches!(style(&r,"Undefined"),Style::Named(n) if &*n=="Undefined"));
}
#[test]
fn predefined_aliases_and_custom_case_are_distinct_and_escapes_decode_once() {
    let (r, d) = registry(
        r#"
@counter-style lower-alpha{system:cyclic;symbols:A}
@counter-style LOWER-LATIN{system:cyclic;symbols:L}
@counter-style Foo{system:cyclic;symbols:F}
@counter-style foo{system:cyclic;symbols:f}
@counter-style \42 ar{system:extends Foo;suffix:'!'}
"#,
    );
    assert!(d.is_empty(), "{d:?}");
    for (name, want) in [
        ("lower-alpha", "A"),
        ("lower-latin", "L"),
        ("Foo", "F"),
        ("foo", "f"),
        ("FOO", "1"),
        ("Bar", "F"),
    ] {
        assert_eq!(style(&r, name).format(1), want);
    }
}
#[test]
fn deep_extends_and_fallback_graphs_are_iterative_and_bound_output() {
    let mut css = String::from("@counter-style n0{system:cyclic;symbols:X;range:1 1}");
    for i in 1..4096 {
        css.push_str(&format!(
            "@counter-style n{i}{{system:extends n{};fallback:n{}}}",
            i - 1,
            i - 1
        ));
    }
    let (r, d) = registry(&css);
    assert!(d.is_empty());
    assert_eq!(style(&r, "n4095").format(1), "X");
    assert_eq!(style(&r, "n4095").format(2), "2");
    let (r, d) = registry("@counter-style huge{symbols:X}@counter-style sum{system:additive;additive-symbols:1 X}");
    assert!(d.is_empty());
    for name in ["huge", "sum"] {
        assert_eq!(style(&r, name).format(i32::MAX), i32::MAX.to_string());
    }
}

#[test]
fn disjoint_ranges_normalize_once_and_unresolved_content_keeps_its_shared_storage() {
    let (r, d) = registry("@counter-style marks{system:cyclic;symbols:X;range:7 9,2 3,-4 -2,3 6,2147483647 infinite}");
    assert!(d.is_empty());
    let marks = style(&r, "marks");
    for n in -6..12 {
        let want = if (-4..=-2).contains(&n) || (2..=9).contains(&n) {
            "X".to_owned()
        } else {
            n.to_string()
        };
        assert_eq!(marks.format(n), want);
    }
    assert_eq!(marks.format(i32::MAX), "X");
    let parts: Arc<[crate::style::computed::ContentPart]> =
        Arc::from([crate::style::computed::ContentPart::Counter(super::super::Reference {
            name: "n".into(),
            separator: None,
            style: Style::Named("undefined".into()),
        })]);
    let mut computed = crate::style::ComputedStyle {
        content: crate::style::computed::Content::Parts(parts.clone()),
        ..crate::style::ComputedStyle::default()
    };
    r.compute(&mut computed);
    let crate::style::computed::Content::Parts(after) = computed.content else {
        panic!()
    };
    assert!(Arc::ptr_eq(&parts, &after));
}

#[test]
fn predefined_definitions_cover_the_standard_names_and_reuse_handles() {
    let names: Vec<_> = predefined::names().collect();
    assert_eq!(names.len(), 55 + 134);
    for set in [&names[..55], &names[55..]] {
        assert!(set.windows(2).all(|pair| pair[0] < pair[1]));
    }
    for (i, name) in names.iter().enumerate() {
        assert_eq!(predefined::place(name), Some(i));
    }
    for name in names {
        assert_eq!(super::name(&name.to_ascii_uppercase()).as_deref(), Some(name));
        assert_eq!(Style::parse(name).unwrap().name(), Some(name));
        let a = builtin(name).unwrap();
        let b = builtin(name).unwrap();
        let (Style::Custom(a), Style::Custom(b)) = (a, b) else {
            panic!()
        };
        assert!(Arc::ptr_eq(&a, &b), "{name}");
        assert!(a.format(i32::MIN).chars().count() <= 256);
        assert!(a.format(i32::MAX).chars().count() <= 256);
    }
}

#[test]
fn ready_made_styles_keep_clusters_ranges_and_marker_punctuation() {
    let examples = [
        ("adlam", -12, "-\u{1e951}\u{1e952}"),
        ("lower-oromo-qubee", 2, "aa"),
        ("circled-decimal", 0, "\u{24ea}"),
        ("circled-decimal", 51, "51"),
        ("simple-lower-roman", 9, "viiii"),
        ("simple-lower-roman", 5000, "5000"),
        ("upper-alpha-symbolic", 27, "AA"),
    ];
    for (name, n, expected) in examples {
        let got = builtin(name).unwrap().format(n);
        assert_eq!(got, expected, "{name}");
    }
    assert_eq!(builtin("urdu").unwrap().suffix(), "\u{06d4} ");
    let shan = builtin("shan").unwrap();
    assert_eq!((shan.prefix(), shan.suffix()), ("(", ") "));
    assert_eq!(shan.format(1), "\u{1091}");
}

#[test]
fn page_rules_can_inherit_replace_and_fall_back_to_ready_made_styles() {
    let (r, diags) = registry(
        r#"
@counter-style inherited { system: extends circled-decimal; suffix: '!' }
@counter-style short { system: fixed; symbols: 'a'; fallback: circled-decimal }
@counter-style adlam { system: cyclic; symbols: 'b' }
@counter-style local { system: extends adlam }
"#,
    );
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(style(&r, "inherited").format(0), "\u{24ea}");
    assert_eq!(style(&r, "inherited").suffix(), "!");
    assert_eq!(style(&r, "short").format(2), "\u{2461}");
    assert_eq!(style(&r, "local").format(3), "b");
    assert_eq!(style(&r, "adlam").format(3), "b");
    assert_eq!(style(&r, "simple-lower-roman").format(9), "viiii");
    assert_eq!(builtin("adlam").unwrap().format(3), "\u{1e953}");
}

#[test]
fn predefined_boundaries_fallback_dependencies_and_direction_follow_the_standard() {
    let (r, diags) = registry(
        r#"
@counter-style lower-alpha { system:cyclic;symbols:X;suffix:'!' }
@counter-style cjk-decimal { system:cyclic;symbols:D;suffix:'=' }
@counter-style wide { system:extends simp-chinese-informal;range:infinite infinite }
@counter-style narrow { system:extends trad-chinese-formal;range:1 2 }
@counter-style auto { system:extends narrow;range:auto }
@counter-style arrow { system:extends disclosure-closed;negative:'!';range:infinite infinite }
"#,
    );
    assert!(diags.is_empty());
    assert_eq!(style(&r, "lower-latin").format(3), "X");
    assert_eq!(style(&r, "lower-latin").suffix(), "!");
    assert_eq!(style(&r, "cjk-earthly-branch").format(13), "D");
    assert_eq!(style(&r, "wide").format(10000), "D");
    assert_eq!(style(&r, "auto").format(-101), "負壹佰零壹");
    for rtl in [false, true] {
        let mut s = crate::style::ComputedStyle {
            list_style_type: crate::style::lists::Type::Counter(Style::Named("arrow".into())),
            direction: if rtl {
                crate::style::computed::TextDirection::Rtl
            } else {
                crate::style::computed::TextDirection::Ltr
            },
            ..crate::style::ComputedStyle::default()
        };
        r.compute(&mut s);
        let crate::style::lists::Type::Counter(arrow) = s.list_style_type else {
            panic!()
        };
        assert_eq!(arrow.format(-1), if rtl { "◂" } else { "▸" });
    }
    for (name, value, want) in [
        ("hebrew", 15, "טו"),
        ("hebrew", 16, "טז"),
        ("hebrew", 10999, "י׳תתקצט"),
        ("hebrew", 11000, "11000"),
        ("armenian", 9999, "ՔՋՂԹ"),
        ("armenian", 10000, "10000"),
        ("georgian", 19999, "ჵჰშჟთ"),
        ("georgian", 20000, "20000"),
        ("ethiopic-numeric", 100, "፻"),
        ("ethiopic-numeric", 10000, "፼"),
        ("ethiopic-numeric", 100000001, "፼፼፩"),
        ("ethiopic-numeric", 0, "0"),
        ("simp-chinese-formal", -101, "负壹佰零壹"),
        ("japanese-informal", -1001, "マイナス千一"),
    ] {
        assert_eq!(builtin_format(name, value), want, "{name}/{value}");
    }
}

#[test]
fn padding_counts_characters_and_signs() {
    let (r, d) = registry(
        r#"
@counter-style three{system:extends decimal;pad:3 '0'}
@counter-style other-way{system:extends decimal;pad:'-' 4;negative:'(' ')'}
@counter-style emoji{system:cyclic;symbols:'\1F44D\1F3FD';pad:3 '\2B50\FE0F'}
@counter-style child{system:extends three;suffix:')'}
@counter-style wider{system:extends decimal-leading-zero;pad:4 '0'}
@counter-style none{system:extends decimal-leading-zero;pad:0 '0'}
@counter-style nothing{system:extends decimal;pad:3 ''}
@counter-style huge{system:extends decimal;pad:2000000000 'ab';fallback:lower-alpha}
"#,
    );
    // `none` isn't a name.
    assert_eq!(d.len(), 1, "{d:?}");
    for (name, value, want) in [
        ("three", 7, "007"),
        ("three", 1234, "1234"),
        ("three", -7, "-07"),
        ("three", -77, "-77"),
        ("other-way", 5, "---5"),
        ("other-way", -5, "(-5)"),
        ("emoji", 1, "\u{2b50}\u{fe0f}\u{2b50}\u{fe0f}\u{1f44d}\u{1f3fd}"),
        ("child", 7, "007"),
        ("wider", 7, "0007"),
        ("nothing", 7, "7"),
        ("huge", 2, "b"),
        ("decimal-leading-zero", 7, "07"),
        ("decimal-leading-zero", -7, "-7"),
        ("decimal-leading-zero", 0, "00"),
    ] {
        assert_eq!(style(&r, name).format(value), want, "{name} {value}");
    }
}
