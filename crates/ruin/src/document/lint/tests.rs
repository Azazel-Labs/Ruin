use super::*;

fn lints(html: &str) -> Vec<(&'static str, String)> {
    Document::from_html("t.html", html)
        .lints()
        .into_iter()
        .map(|d| (d.code, d.help.unwrap_or_default()))
        .collect()
}

#[test]
fn an_animation_with_no_keyframes_is_a_warning() {
    let page = |name: &str| {
        format!(
            "<style>@keyframes pulse {{ to {{ opacity: 0 }} }} .a {{ animation: {name} 1s }}</style><p class=a>x</p>"
        )
    };
    assert_eq!(
        lints(&page("pulze")),
        [("unknown-animation", "did you mean `pulse`?".to_string())]
    );
    assert_eq!(lints(&page("pulse")), []);
    assert_eq!(lints(&page("none")), []);
    let inline = lints(r#"<p style="animation-name: fade">x</p>"#);
    assert_eq!(
        inline,
        [("unknown-animation", "the page has no `@keyframes`".to_string())]
    );
}

#[test]
fn a_grid_area_no_grid_has_is_one_warning() {
    let page = |item: &str| {
        format!(
            "<style>.g {{ display: grid; grid-template-areas: 'sidebar main'; \
                 grid-template-columns: [left] 1fr repeat(2, [mid] 1fr) }} .i {{ {item} }}</style><div class=g><p class=i>x</p></div>"
        )
    };
    assert_eq!(
        lints(&page("grid-area: sidbar")),
        [("unknown-grid-line", "did you mean `sidebar`?".to_string())]
    );
    for right in [
        "grid-area: sidebar",
        "grid-column: main-start / main-end",
        "grid-column: left / mid 2",
        "grid-row: 1 / span 2",
    ] {
        assert_eq!(lints(&page(right)), [], "{right}");
    }
    let given = "<style>.g { --a: 'x y'; grid-template-areas: var(--a) } .i { grid-area: z }</style>";
    assert_eq!(lints(given), [], "a template in a variable isn't read");
}

#[test]
fn a_label_for_no_element_is_a_warning() {
    let l = lints(r#"<label for="nam">Name</label><input id="name"><label for="name">Name</label>"#);
    assert_eq!(l, [("unknown-label-target", "did you mean `name`?".to_string())]);
}

/// A list of fonts none of which is here is one warning; a sans-serif one is what Inter stands for, and an
/// `@font-face` or a font the app added is here.
#[test]
fn a_font_that_isnt_here_is_a_warning() {
    let codes = |css: &str| -> Vec<&'static str> {
        let l = lints(&format!("<style>{css}</style><p>x</p>"));
        l.into_iter().map(|(code, _)| code).collect()
    };
    for missing in ["Georgia, serif", "monospace", "No Such Font", "'Comic Sans MS'"] {
        let css = format!("p {{ font-family: {missing} }} b {{ font-family: {missing} }}");
        assert_eq!(codes(&css), ["font-not-found"], "{missing}");
    }
    for found in ["Georgia, sans-serif", "Inter", "system-ui", "Segoe UI", "inherit"] {
        assert_eq!(codes(&format!("p {{ font-family: {found} }}")), [""; 0], "{found}");
    }
    let face = "@font-face { font-family: Mine; src: url(m.woff2) } p { font: 12px Mine }";
    assert_eq!(codes(face), ["file-not-loaded"], "its file, not its name");
    // The defaults' own `monospace`, for `code`, isn't the page's.
    assert_eq!(lints("<code>x</code>"), []);
    let mut doc = Document::from_html("t.html", "<style>p { font-family: Mine }</style><p>x</p>");
    assert_eq!(doc.lints().len(), 1);
    let inter = crate::text::INTER.to_vec();
    assert!(doc.add_font("Mine", inter, crate::text::FaceInfo::default()));
    assert_eq!(doc.lints(), []);
}

/// The example pages name nothing that isn't there: this found a twig that had stopped growing.
#[test]
fn the_examples_have_none() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = here.join("../../examples");
    // As `ruin` draws them: in Noto where Inter lacks a script.
    let fonts = ["fonts/NotoSansArabic.woff2", "fonts/NotoSansHebrew.woff2"]
        .map(|f| crate::text::FallbackFont::new(std::fs::read(here.join(f)).unwrap()));
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "html") {
            let mut doc = Document::open(&path).unwrap();
            for font in &fonts {
                doc.add_fallback_font(font);
            }
            let found = doc.lints();
            assert!(
                found.is_empty(),
                "{}: {}",
                path.display(),
                doc.render_diagnostics(&found)
            );
        }
    }
}
