use super::*;
use crate::style::transition::AnimatedValue;

fn check(doc: &mut Document, expected: f32) {
    doc.update(viewport());
    let c = doc.element_by_id("c").unwrap();
    assert_eq!(doc.element_rect(c).unwrap().w, expected);
    let live = doc.current().unwrap().display_list.clone();
    let boxes: Vec<_> = doc
        .current()
        .unwrap()
        .layout
        .boxes
        .iter()
        .map(|b| (b.node, b.rect))
        .collect();
    let fresh = doc.frame(viewport());
    assert_eq!(live, fresh.display_list);
    assert_eq!(
        boxes,
        fresh.layout.boxes.iter().map(|b| (b.node, b.rect)).collect::<Vec<_>>()
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn preferences_restyle_attributes_layers_generated_content_and_animations() {
    let mut d = Document::from_html(
        "preferences.html",
        r"
        <style media='(prefers-color-scheme:dark)'>@layer base, theme;</style>
        <style>@layer theme, base;
            @layer base {#c {width:20px;height:10px;animation:fade 2s infinite}}
            @layer theme {#c {width:40px}}
            @media (prefers-color-scheme:dark) {
                #c::before {content:'Dark';color:white}
                @media (prefers-reduced-motion:no-preference) {@keyframes fade {from {opacity:.2} to {opacity:1}}}
            }
        </style><div id='c'></div>",
    );
    check(&mut d, 20.0);
    assert!(d.transitions().is_empty());
    d.set_media_preferences(MediaPreferences {
        color_scheme: ColorScheme::Dark,
        reduced_motion: false,
    });
    // An aside frame uses the new environment without poisoning the retained index.
    let c = d.element_by_id("c").unwrap();
    let aside = d.frame(viewport());
    assert_eq!(aside.layout.box_of(c).unwrap().rect.w, 40.0);
    assert!(
        d.transitions().is_empty(),
        "aside frames do not start the animation lifecycle"
    );
    check(&mut d, 40.0);
    assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    d.set_media_preferences(MediaPreferences {
        reduced_motion: true,
        ..d.media_preferences()
    });
    check(&mut d, 40.0);
    assert!(d.transitions().is_empty());
    d.set_media_preferences(MediaPreferences::default());
    check(&mut d, 20.0);
}

#[test]
fn preference_changes_start_css_transitions_and_survive_reload() {
    const HTML: &str = "<style>#c {width:20px;height:20px;opacity:.2;transition:opacity 2s linear} @media (prefers-color-scheme:dark) {#c {opacity:1}}</style><div id='c'></div>";
    let mut d = Document::from_html("transition.html", HTML);
    check(&mut d, 20.0);
    let preferences = MediaPreferences {
        color_scheme: ColorScheme::Dark,
        reduced_motion: true,
    };
    d.set_media_preferences(preferences);
    check(&mut d, 20.0);
    assert_eq!(
        d.transitions().len(),
        1,
        "reduced motion does not suppress an author's unconditioned transition"
    );
    assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    d.set_time(1.0);
    check(&mut d, 20.0);
    assert_eq!(d.transitions()[0].at(1.0), AnimatedValue::Opacity(0.6));
    let mut reload = Document::from_html("transition.html", HTML);
    reload.keep_state_from(&d);
    assert_eq!(reload.media_preferences(), preferences);
    check(&mut reload, 20.0);
    assert_eq!(
        reload
            .current()
            .unwrap()
            .styles
            .get(reload.element_by_id("c").unwrap())
            .unwrap()
            .opacity,
        1.0
    );
}

#[test]
fn unused_preferences_do_not_damage_a_page_and_links_share_the_environment() {
    let mut d = Document::from_html(
        "links.html",
        "<style>#c {width:20px;height:10px}</style><link rel='stylesheet' href='dark.css' media='(prefers-color-scheme:dark)'><div id='c'></div>",
    );
    d.load_links_with(|name| Ok((name.into(), "#c {width:50px}".into())));
    check(&mut d, 20.0);
    d.set_media_preferences(MediaPreferences {
        reduced_motion: true,
        ..MediaPreferences::default()
    });
    assert_eq!(d.update(viewport()), Damage::None);
    d.set_media_preferences(MediaPreferences {
        color_scheme: ColorScheme::Dark,
        ..d.media_preferences()
    });
    check(&mut d, 50.0);
    d.set_media_preferences(d.media_preferences());
    assert_eq!(d.update(viewport()), Damage::None);
}

#[test]
fn preference_changes_match_serial_and_worker_layout() {
    let html = format!(
        "<style>.row {{width:50px}} @media (prefers-color-scheme:dark) {{.row {{width:80px;color:white}} .row::before {{content:'Dark'}}}}</style>{}",
        "<div class='row'>Preferences</div>".repeat(800)
    );
    let mut serial = Document::from_html("workers.html", &html);
    serial.set_jobs(Pool::serial());
    let mut parallel = Document::from_html("workers.html", &html);
    parallel.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for color_scheme in [ColorScheme::Light, ColorScheme::Dark, ColorScheme::Light] {
        let preferences = MediaPreferences {
            color_scheme,
            reduced_motion: true,
        };
        serial.set_media_preferences(preferences);
        parallel.set_media_preferences(preferences);
        serial.update(viewport());
        parallel.update(viewport());
        let live = parallel.current().unwrap().display_list.clone();
        assert_eq!(live, serial.current().unwrap().display_list);
        assert_eq!(live, parallel.frame(viewport()).display_list);
    }
}
