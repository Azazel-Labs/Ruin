//! The native style: one link, the look of the system the page is on.

use super::*;
use crate::style::values::Color;

const PAGE: &str = "<html><head><link rel='stylesheet' href='ruin:native'></head><body>\
    <label class='native-row' id='row'><span class='native-label'>Skip silence</span>\
    <input type='checkbox' role='switch' id='s'></label></body></html>";

fn open(html: &str, platform: Option<Platform>) -> Document {
    let mut doc = Document::from_html("page.html", html);
    doc.set_platform(platform);
    doc.load_links_with(|href| Err(format!("asked for {href}")));
    doc
}

/// The switch's size, which each look draws its own.
fn switch(doc: &mut Document) -> (f32, f32) {
    doc.update(viewport());
    let r = doc.element_rect(doc.element_by_id("s").unwrap()).unwrap();
    (r.w, r.h)
}

#[test]
fn the_link_gets_the_look_of_the_system_without_reading_a_file() {
    let looks = [
        (Some(Platform::Ios), (64.0, 28.0)),
        (Some(Platform::Android), (52.0, 32.0)),
        (Some(Platform::Windows), (40.0, 20.0)),
        (Some(Platform::MacOs), (36.0, 16.0)),
        (Some(Platform::Linux), (46.0, 26.0)),
        (Some(Platform::Kde), (36.0, 12.0)),
        (None, (40.0, 20.0)),
    ];
    for (platform, size) in looks {
        let mut doc = open(PAGE, platform);
        assert!(doc.has_native_style());
        assert_eq!(switch(&mut doc), size, "{platform:?}");
        assert!(doc.diagnostics().is_empty(), "{platform:?}: {:?}", doc.diagnostics());
        let frame = doc.current().unwrap();
        assert!(frame.diagnostics.is_empty(), "{platform:?}: {:?}", frame.diagnostics);
    }
    let doc = Document::from_html("page.html", PAGE);
    assert_eq!(doc.platform(), Platform::here());
    assert!(doc.wanted_stylesheets().is_empty(), "a host isn't asked for it");
    assert!(doc.has_native_style(), "and it's there for one that reads no files");
}

#[test]
fn another_systems_look_takes_its_place_on_a_live_page() {
    let mut doc = open(PAGE, Some(Platform::Ios));
    assert_eq!(switch(&mut doc), (64.0, 28.0));
    for platform in Platform::ALL.into_iter().rev() {
        doc.set_platform(Some(platform));
        let live = switch(&mut doc);
        assert_eq!(live, switch(&mut open(PAGE, Some(platform))), "{platform:?}");
        let frame = doc.current().unwrap().display_list.clone();
        assert_eq!(frame, doc.frame(viewport()).display_list, "{platform:?}");
    }
}

#[test]
fn text_is_the_size_the_user_asks_the_system_for() {
    for platform in Platform::ALL.map(Some).into_iter().chain([None]) {
        let mut doc = open(PAGE, platform);
        let mut sizes = |text_scale| {
            let variables = EnvVariables {
                text_scale,
                ..doc.env_variables()
            };
            doc.set_env_variables(variables);
            doc.update(viewport());
            let frame = doc.current().unwrap().display_list.clone();
            assert_eq!(
                frame,
                doc.frame(viewport()).display_list,
                "{platform:?} at {text_scale}"
            );
            let row = doc.element_by_id("row").unwrap();
            let words = doc.tree().children(row).next().unwrap();
            let size = doc.current().unwrap().styles.get(words).unwrap().font_size;
            (size, switch(&mut doc))
        };
        let (usual, control) = sizes(1.0);
        // Words grow, and the switch keeps its size, as the systems do it.
        assert_eq!(sizes(1.5), (usual * 1.5, control), "{platform:?}");
        assert_eq!(sizes(1.0), (usual, control), "{platform:?}");
    }
}

#[test]
fn the_pages_own_rules_win_wherever_the_link_is() {
    let own = "<style>input { width: 90px } .native-row { width: 300px }</style>";
    let link = "<link rel='stylesheet' href='ruin:native'>";
    for head in [format!("{own}{link}"), format!("{link}{own}")] {
        let mut doc = open(&PAGE.replace(link, &head), Some(Platform::Ios));
        assert_eq!(switch(&mut doc), (90.0, 28.0), "{head}");
        let row = doc.element_rect(doc.element_by_id("row").unwrap()).unwrap();
        assert_eq!(row.w, 300.0, "{head}");
    }
}

#[test]
fn a_page_made_from_rust_asks_for_it() {
    let html = PAGE.replace("<link rel='stylesheet' href='ruin:native'>", "");
    let mut doc = open(&html, Some(Platform::Android));
    assert!(!doc.has_native_style());
    let plain = switch(&mut doc);
    doc.use_native_style();
    assert!(doc.has_native_style());
    assert_ne!(switch(&mut doc), plain);
    assert_eq!(switch(&mut doc), (52.0, 32.0));
    doc.set_platform(Some(Platform::Ios));
    assert_eq!(switch(&mut doc), (64.0, 28.0));
}

#[test]
fn a_reloaded_page_keeps_the_look_it_was_given() {
    let old = open(PAGE, Some(Platform::Ios));
    let mut new = Document::from_html("page.html", PAGE);
    new.load_links_with(|href| Err(format!("asked for {href}")));
    new.keep_state_from(&old);
    assert_eq!(new.platform(), Some(Platform::Ios));
    assert_eq!(switch(&mut new), (64.0, 28.0));
}

#[test]
fn it_is_light_or_dark_with_the_systems_setting() {
    let mut doc = open(PAGE, Some(Platform::Android));
    doc.update(viewport());
    let light = doc.current().unwrap().display_list.clone();
    doc.set_media_preferences(MediaPreferences {
        color_scheme: ColorScheme::Dark,
        ..MediaPreferences::default()
    });
    doc.update(viewport());
    let dark = doc.current().unwrap().display_list.clone();
    assert_ne!(light, dark);
    assert_eq!(dark, doc.frame(viewport()).display_list);
}

#[test]
fn a_desktops_controls_have_the_accent_color_the_user_picked() {
    let html = PAGE.replace("id='s'", "id='s' checked");
    let mut doc = open(&html, Some(Platform::Windows));
    let fill = |doc: &mut Document| {
        doc.update(viewport());
        // The switch's color comes over in a moment.
        doc.set_time(doc.time() + 1.0);
        doc.update(viewport());
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport()).display_list);
        let switch = doc.element_by_id("s").unwrap();
        doc.current().unwrap().styles.get(switch).unwrap().background_color
    };
    let solid = |hex| crate::style::values::ColorValue::Color(Color::from_hex(hex));
    assert_eq!(fill(&mut doc), solid(0x0067c0), "Windows' own blue until the host says");
    let picked = SystemAccent {
        light: Color::from_hex(0x7a3b00),
        dark: Color::from_hex(0xffc28a),
    };
    doc.set_system_accent(Some(picked));
    assert_eq!(fill(&mut doc), solid(0x7a3b00));
    doc.set_media_preferences(MediaPreferences {
        color_scheme: ColorScheme::Dark,
        ..MediaPreferences::default()
    });
    assert_eq!(fill(&mut doc), solid(0xffc28a));
    // A brand's own accent still wins.
    let own = html.replace("</head>", "<style>:root { --native-accent: #c2410c }</style></head>");
    let mut doc = open(&own, Some(Platform::Windows));
    doc.set_system_accent(Some(picked));
    assert_eq!(fill(&mut doc), solid(0xc2410c));
}

#[test]
fn a_sheet_ruin_does_not_have_is_an_error() {
    let doc = open("<link rel='stylesheet' href='ruin:ios'><p>Hi</p>", None);
    assert!(!doc.has_native_style());
    let diagnostics = doc.diagnostics();
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0].code, "missing-stylesheet");
    assert!(diagnostics[0].message.contains("ruin:ios"));
}

#[test]
fn a_linux_desktop_is_known_by_its_name() {
    for (names, platform) in [
        ("KDE", Platform::Kde),
        ("ubuntu:GNOME", Platform::Linux),
        ("Hyprland", Platform::Linux),
        ("", Platform::Linux),
    ] {
        assert_eq!(Platform::of_desktop(names), platform, "{names:?}");
    }
}

#[test]
fn platforms_are_named() {
    for platform in Platform::ALL {
        assert_eq!(Platform::from_name(platform.name()), Some(platform));
    }
    assert_eq!(Platform::from_name("beos"), None);
}
