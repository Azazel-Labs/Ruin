//! The files the playground's pages name: style sheets, animations, images and fonts, built into the `ruin` command so
//! that `ruin playground` works anywhere. It draws pages with them ([`load`]) and serves them to the browser's own
//! drawing of a page, and `ruin playground --export` writes them beside the site's `index.html`.
//!
//! The web build doesn't include this file. In a browser, Ruin says which files a page names and `ruin_host.js` fetches
//! those, so a sample's pictures cost only whoever opens that sample.

use ruin::Document;

use crate::samples::{SAMPLES, group, json_string, sources};

/// The files, each by the name pages call it: its path in `examples/`. `scripts/publish.py` finds them by their
/// `include_bytes!`, so each path is written out.
#[rustfmt::skip]
pub const FILES: &[(&str, &[u8])] = &[
    ("dashboard.css", include_bytes!("../../../../../examples/dashboard.css")),
    ("hero.css", include_bytes!("../../../../../examples/hero.css")),
    ("loader.json", include_bytes!("../../../../../examples/loader.json")),
    ("reveal.json", include_bytes!("../../../../../examples/reveal.json")),
    ("starfold.json", include_bytes!("../../../../../examples/starfold.json")),
    ("glow-star.png", include_bytes!("../../../../../examples/glow-star.png")),
    ("hero-button.png", include_bytes!("../../../../../examples/hero-button.png")),
    ("hero-frame.png", include_bytes!("../../../../../examples/hero-frame.png")),
    ("moba-face.png", include_bytes!("../../../../../examples/moba-face.png")),
    ("moba-frame.png", include_bytes!("../../../../../examples/moba-frame.png")),
    ("moba-icons.png", include_bytes!("../../../../../examples/moba-icons.png")),
    ("moba-ring.png", include_bytes!("../../../../../examples/moba-ring.png")),
    ("moba-slot.png", include_bytes!("../../../../../examples/moba-slot.png")),
    // Kenney's, under CC0 (`examples/fonts/README.md`).
    ("fonts/kenney-blocks.woff2", include_bytes!("../../../../../examples/fonts/kenney-blocks.woff2")),
    ("fonts/kenney-space.ttf", include_bytes!("../../../../../examples/fonts/kenney-space.ttf")),
];

/// The visual novel's pictures, by the same names: 4 MB, so `scripts/publish.py` empties this list in the crate it
/// publishes, and the `ruin` command installed from crates.io draws the visual novel without them. One built from the
/// repository has them, as the playground on the web does.
#[rustfmt::skip]
pub const PICTURES: &[(&str, &[u8])] = &[
    ("novel/place-office.webp", include_bytes!("../../../../../examples/novel/place-office.webp")),
    ("novel/place-platform.webp", include_bytes!("../../../../../examples/novel/place-platform.webp")),
    ("novel/wren-neutral.webp", include_bytes!("../../../../../examples/novel/wren-neutral.webp")),
    ("novel/wren-smile.webp", include_bytes!("../../../../../examples/novel/wren-smile.webp")),
    ("novel/wren-surprised.webp", include_bytes!("../../../../../examples/novel/wren-surprised.webp")),
    ("novel/wren-stern.webp", include_bytes!("../../../../../examples/novel/wren-stern.webp")),
    ("novel/wren-worried.webp", include_bytes!("../../../../../examples/novel/wren-worried.webp")),
    ("novel/wren-delighted.webp", include_bytes!("../../../../../examples/novel/wren-delighted.webp")),
    ("novel/ottoline-proud.webp", include_bytes!("../../../../../examples/novel/ottoline-proud.webp")),
    ("novel/ottoline-worried.webp", include_bytes!("../../../../../examples/novel/ottoline-worried.webp")),
    ("novel/ottoline-crying.webp", include_bytes!("../../../../../examples/novel/ottoline-crying.webp")),
    ("novel/ottoline-shocked.webp", include_bytes!("../../../../../examples/novel/ottoline-shocked.webp")),
    ("novel/ottoline-joyful.webp", include_bytes!("../../../../../examples/novel/ottoline-joyful.webp")),
    ("novel/ottoline-sheepish.webp", include_bytes!("../../../../../examples/novel/ottoline-sheepish.webp")),
    ("novel/biscuit-sleepy.webp", include_bytes!("../../../../../examples/novel/biscuit-sleepy.webp")),
    ("novel/biscuit-happy.webp", include_bytes!("../../../../../examples/novel/biscuit-happy.webp")),
    ("novel/biscuit-sneeze.webp", include_bytes!("../../../../../examples/novel/biscuit-sneeze.webp")),
];

/// Every built-in file: [`FILES`] and [`PICTURES`].
pub fn files() -> impl Iterator<Item = &'static (&'static str, &'static [u8])> {
    FILES.iter().chain(PICTURES)
}

/// The built-in file pages call `name`.
pub fn file(name: &str) -> Result<&'static [u8], String> {
    files().find(|(n, _)| *n == name).map(|(_, bytes)| *bytes).ok_or_else(|| {
        if PICTURES.is_empty() && name.starts_with("novel/") {
            return format!(
                "`{name}` is one of the visual novel's pictures, which the `ruin` command from crates.io leaves out to \
                 keep its download small: build it from https://github.com/Azazel-Labs/Ruin, or open the playground at \
                 https://azazel-labs.github.io/Ruin/playground/"
            );
        }
        let names: Vec<&str> = files().map(|(n, _)| *n).collect();
        format!("the playground has no file `{name}`; it has {}", names.join(", "))
    })
}

/// [`file`], for a style sheet or an animation.
fn text(name: &str) -> Result<&'static str, String> {
    std::str::from_utf8(file(name)?).map_err(|_| format!("`{name}` isn't text"))
}

/// Loads the files `doc` names from the built-in ones, and reports any other as missing: the playground reads no files,
/// so a page typed into it can't bring its own.
pub fn load(doc: &mut Document) {
    doc.load_links_with(|href| text(href).map(|css| (href.to_string(), css.to_string())));
    doc.load_animations_with(|src| text(src).map(str::to_string));
    doc.load_images_with(|src| file(src).map(<[u8]>::to_vec));
    doc.load_fonts_with(|src| file(src).map(<[u8]>::to_vec));
}

/// What a browser is told the file `name` is.
pub fn content_type(name: &str) -> &'static str {
    match name.rsplit_once('.').map_or("", |(_, extension)| extension) {
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ktx2" => "image/ktx2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// The samples as JSON, `[["name", "markup", "group", [["file", "source"], ...]], ...]` in menu order, with their
/// style sheets inlined and safe to put in a script element.
pub fn samples_json() -> String {
    let mut json = String::from("[");
    for (i, (name, html)) in SAMPLES.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        let files: Vec<String> = sources(name)
            .iter()
            .map(|(file, text)| format!("[{},{}]", json_string(file), json_string(text)))
            .collect();
        json.push_str(&format!(
            "[{},{},{},[{}]]",
            json_string(name),
            json_string(&inline_links(html)),
            json_string(group(name)),
            files.join(",")
        ));
    }
    json.push(']');
    // `</` can't appear in a script element's text.
    json.replace("</", "<\\/")
}

/// `html` with each `<link rel="stylesheet" href="...">` to a built-in file replaced by a `style` element
/// holding it, so the sample's styles can be edited along with its markup.
pub fn inline_links(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    const OPEN: &str = "<link rel=\"stylesheet\" href=\"";
    while let Some(at) = rest.find(OPEN) {
        let after = &rest[at + OPEN.len()..];
        let Some(end) = after.find("\">") else { break };
        let Ok(css) = text(&after[..end]) else {
            out.push_str(&rest[..at + OPEN.len()]);
            rest = after;
            continue;
        };
        out.push_str(&rest[..at]);
        out.push_str("<style>\n");
        out.push_str(css);
        out.push_str("</style>");
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}
