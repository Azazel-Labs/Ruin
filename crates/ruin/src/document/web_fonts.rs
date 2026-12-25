//! The fonts the page's `@font-face` rules name: read through the host, decoded, and added to the text engine.

use super::*;
use crate::style::font_face::{FaceSettings, FontFaceRule, FontSource};

/// The font files the page's `@font-face` rules named and the faces made of them.
#[derive(Default)]
pub(crate) struct WebFonts {
    /// Each file read, by the address naming it: its font's bytes, or why it can't be one.
    files: FastMap<String, Result<Arc<Vec<u8>>, String>>,
    /// The faces added to the engine, as the rules made them, so a rule seen again adds nothing.
    added: Vec<Face>,
}

/// A face as an `@font-face` rule makes it: its family, its file, weights, style and characters.
#[derive(Clone, PartialEq)]
struct Face {
    family: Arc<str>,
    src: Arc<str>,
    weight: Option<(u16, u16)>,
    italic: bool,
    ranges: Arc<[(u32, u32)]>,
    settings: FaceSettings,
}

impl Document {
    /// Loads the font files the page's `@font-face` rules name that aren't loaded yet, relative to `dir`,
    /// reporting the ones that can't be read. A rule's `src` is tried in order: a file that can't be read or
    /// isn't a font leaves the next to be read.
    pub fn load_fonts(&mut self, dir: &Path) {
        let mut linked = Vec::new();
        self.load_fonts_with(|src| {
            let file = dir.join(src);
            let bytes = std::fs::read(&file).map_err(|e| e.to_string());
            linked.push(file);
            bytes
        });
        self.linked.extend(linked);
    }

    /// Loads the font files [`Document::wanted_fonts`] names, as [`Document::load_fonts`] does, from `read`,
    /// which returns a file's bytes from its address or why it can't: for a host that keeps its files somewhere
    /// other than a directory.
    pub fn load_fonts_with(&mut self, mut read: impl FnMut(&str) -> Result<Vec<u8>, String>) {
        // Each file that fails leaves its rule's next to read: no more rounds than files.
        loop {
            let wanted = self.wanted_fonts();
            if wanted.is_empty() {
                break;
            }
            for src in wanted {
                let result = read(&src).and_then(|bytes| self.load_font(&src, &bytes));
                if let Err(e) = result {
                    self.font_failed(&src, e);
                }
            }
        }
    }

    /// The font files [`Document::load_fonts_with`] would read now: for each `@font-face` rule whose face isn't
    /// added yet, the first file of its `src` not tried yet, each once. For a host that reads them in its own
    /// time and hands each to [`Document::load_font`] as it comes; text in a face not loaded yet is drawn in the
    /// next font of its `font-family` meanwhile.
    pub fn wanted_fonts(&self) -> Vec<String> {
        let mut wanted: Vec<String> = Vec::new();
        for rule in self.sheets.iter().flat_map(|s| &s.font_faces) {
            let next = rule.sources.iter().find_map(|s| match s {
                FontSource::Url(src) => match self.web_fonts.files.get(&**src) {
                    Some(Ok(_)) => Some(None),
                    Some(Err(_)) => None,
                    None => Some(Some(src)),
                },
                FontSource::Local(_) => None,
            });
            if let Some(Some(src)) = next
                && !wanted.iter().any(|w| **w == **src)
            {
                wanted.push(src.to_string());
            }
        }
        wanted
    }

    /// Loads (or replaces) the font file `@font-face` rules name as `src`, from its bytes: TrueType, OpenType or
    /// WOFF2. The faces of the rules it's the first readable file of are added; why not, for a file that isn't a
    /// font.
    pub fn load_font(&mut self, src: &str, bytes: &[u8]) -> Result<(), String> {
        let font = crate::text::font_file(bytes)?;
        if crate::text::describe_font(&font).is_none() {
            return Err("not a font file Ruin can read".into());
        }
        let font = Arc::new(font.into_owned());
        self.web_fonts.files.insert(src.to_string(), Ok(font));
        self.web_fonts.added.retain(|f| &*f.src != src);
        self.add_font_faces();
        Ok(())
    }

    /// Notes that the font file `src` couldn't be had, for `why`, for a host that reads them in its own time (see
    /// [`Document::wanted_fonts`]): an error on each rule none of whose files loads, and the next file of the rest
    /// wanted.
    pub fn font_failed(&mut self, src: &str, why: String) {
        self.web_fonts.files.insert(src.to_string(), Err(why));
        let files = &self.web_fonts.files;
        let failed = |rule: &FontFaceRule| {
            let mut urls = rule.sources.iter().filter_map(|s| match s {
                FontSource::Url(u) => Some(u),
                FontSource::Local(_) => None,
            });
            urls.clone().any(|u| &**u == src) && urls.all(|u| matches!(files.get(&**u), Some(Err(_))))
        };
        let mut found = Vec::new();
        for rule in self.sheets.iter().flat_map(|s| &s.font_faces).filter(|r| failed(r)) {
            let why: Vec<String> = rule
                .sources
                .iter()
                .filter_map(|s| match s {
                    FontSource::Url(u) => match files.get(&**u) {
                        Some(Err(e)) => Some(format!("`{u}`: {e}")),
                        _ => None,
                    },
                    FontSource::Local(_) => None,
                })
                .collect();
            let message = format!(
                "no font of `{}` loads, so its text is drawn in the next font: {}",
                rule.family,
                why.join("; ")
            );
            found.push(Diagnostic::error("missing-font", rule.source, rule.span, message));
        }
        self.parse_diagnostics.extend(found);
    }

    /// Adds the faces of the page's `@font-face` rules whose files are loaded and that aren't added yet, each
    /// from the first file of its `src` that loaded.
    pub(crate) fn add_font_faces(&mut self) {
        let mut faces = Vec::new();
        for rule in self.sheets.iter().flat_map(|s| &s.font_faces) {
            if let Some((src, font)) = self.face_file(rule) {
                let face = Face {
                    family: rule.family.clone(),
                    src,
                    weight: rule.weight,
                    italic: rule.italic,
                    ranges: rule.ranges.clone(),
                    settings: rule.settings.clone(),
                };
                if !self.web_fonts.added.contains(&face) && !faces.iter().any(|(f, _)| *f == face) {
                    faces.push((face, font));
                }
            }
        }
        if faces.is_empty() {
            return;
        }
        for (face, font) in faces {
            let own = crate::text::describe_font(&font).unwrap_or_default();
            let info = match (face.weight, own.variable_weight) {
                // A variable font is drawn at the weights the rule gives, as far as its axis goes.
                (Some((lo, hi)), Some((min, max))) => FaceInfo {
                    weight: lo,
                    italic: face.italic,
                    variable_weight: Some((lo.clamp(min, max), hi.clamp(min, max))),
                },
                // One that doesn't say is for any weight its font's axis has, and a normal one without.
                (None, axis) => FaceInfo {
                    weight: 400,
                    italic: face.italic,
                    variable_weight: axis,
                },
                (Some((lo, _)), None) => FaceInfo {
                    weight: lo,
                    italic: face.italic,
                    variable_weight: None,
                },
            };
            self.engine
                .add_face_with(&face.family, font.to_vec(), info, &face.ranges, &face.settings);
            self.web_fonts.added.push(face);
        }
        self.current = None;
        self.set_animation_fonts();
    }

    /// The first file of `rule`'s `src` that loaded, if none before it is still to be read.
    fn face_file(&self, rule: &FontFaceRule) -> Option<(Arc<str>, Arc<Vec<u8>>)> {
        for s in &rule.sources {
            let FontSource::Url(src) = s else { continue };
            match self.web_fonts.files.get(&**src)? {
                Ok(font) => return Some((src.clone(), font.clone())),
                Err(_) => continue,
            }
        }
        None
    }
}
