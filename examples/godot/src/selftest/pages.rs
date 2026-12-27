//! The pages every renderer is compared on ([`ruin::test::PAGES`]): each as it opens and after each of its changes, at two
//! scales.

use ruin::test::{Drawing, PAGES, TestPage};

use crate::gpu::Gpu;
use crate::page::Page;

/// What was drawn wrong: nothing when all of it is right.
pub fn check() -> Vec<String> {
    let mut wrong = Vec::new();
    for test in PAGES {
        for scale in [1.0, 1.5] {
            let mut page = Page::from_document(test.open(), true);
            if let Err(e) = page.gpu().map_or(Err("no RenderingDevice".to_owned()), Gpu::wait) {
                return vec![e];
            }
            let mut check = |page: &mut Page, step: &str| {
                let what = format!("{}@{scale}x-{step}", test.name);
                if let Err(why) = compare(page, test, scale, &what) {
                    wrong.push(format!("{what}: {why}"));
                }
            };
            check(&mut page, "opens");
            for step in test.steps {
                let name = step.change(&mut page.doc);
                check(&mut page, name);
            }
        }
    }
    wrong
}

/// Draws the page's next frame, and compares it with the CPU's.
fn compare(page: &mut Page, test: &TestPage, scale: f32, what: &str) -> Result<(), String> {
    // High enough for all that's in a page whose height is its own.
    let size = [test.width, test.height.unwrap_or(900.0)].map(|v| (v * scale) as u32);
    // A step may have moved the page's clock.
    let time = page.doc.time();
    page.frame(size.into(), scale, time);
    let cpu = page.cpu_image(scale).ok_or("no frame")?;
    let (w, h, pixels) = page.gpu().and_then(Gpu::read_root).ok_or("no picture")?;
    let drawing = Drawing::premultiplied(w, h, &pixels);
    let compared = drawing.compare(&cpu);
    if super::save_all() || !compared.matches() {
        super::save(&drawing, &cpu, what);
    }
    match compared.matches() {
        true => Ok(()),
        false => Err(compared.to_string()),
    }
}
