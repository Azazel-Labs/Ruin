//! Text by the language it's in.

use super::*;

fn urdu(e: &mut TextEngine, text: &str, language: &str) -> Vec<TextRun> {
    let mut runs = run(e, text, 16.0);
    runs[0].language = Language::new(language);
    runs
}

/// Urdu is drawn in a Nastaliq font when one is installed, and other text in Arabic's letters isn't.
#[test]
fn urdu_is_drawn_in_nastaliq() {
    static FONTS: OnceLock<system::Fonts> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("ruin-nastaliq-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let arabic = include_bytes!("../../../../ruin/fonts/NotoSansArabic.woff2");
        std::fs::write(dir.join("Nastaliq.ttf"), font_file(arabic).unwrap()).unwrap();
        system::Fonts::scan(std::slice::from_ref(&dir)).all_as("noto nastaliq urdu")
    });
    let mut e = TextEngine::new();
    e.installed = Some(fonts);
    e.set_system_fonts(true);
    let text = "Ruin اردو";
    let drawn = |e: &mut TextEngine, language: &str| {
        let runs = urdu(e, text, language);
        e.layout(text, &runs, &unwrapped()).glyphs.iter().all(|g| g.glyph != 0)
    };
    assert!(!drawn(&mut e, "ar") && !drawn(&mut e, ""));
    assert!(drawn(&mut e, "ur") && drawn(&mut e, "ur-PK") && drawn(&mut e, "ks"));
    // A host that brings fonts for Arabic's letters is asked first.
    let own = FallbackFont::new(include_bytes!("../../../../ruin/fonts/NotoSansArabic.woff2").to_vec());
    assert!(e.add_fallback_face(&own));
    let runs = urdu(&mut e, text, "ur");
    let font = e.layout(text, &runs, &unwrapped()).glyphs.last().unwrap().font;
    assert!(e.added_fallbacks.contains(&font));
}

/// Text laid out in one language isn't taken for the same text in another, on one line or several.
#[test]
fn layouts_are_kept_apart_by_language() {
    let mut e = TextEngine::new();
    let own = FallbackFont::new(include_bytes!("../../../../ruin/fonts/NotoSansArabic.woff2").to_vec());
    assert!(e.add_fallback_face(&own));
    let digits = |e: &mut TextEngine, language: &str| {
        let runs = urdu(e, "۴۶۷", language);
        let p = e.layout("۴۶۷", &runs, &unwrapped());
        p.glyphs.iter().map(|g| g.glyph).collect::<Vec<_>>()
    };
    let (none, urdu) = (digits(&mut e, ""), digits(&mut e, "ur"));
    assert_ne!(none, urdu);
    assert_eq!((digits(&mut e, ""), digits(&mut e, "ur")), (none, urdu));
}
