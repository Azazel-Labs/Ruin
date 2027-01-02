//! Opening a document: from markup, with its style sheets, images, animations, fonts and effects.

use super::*;
use crate::Change;
use crate::cook::{self, Cooked};
use crate::dom::SourceText;
use crate::style::computed::{MaskImage, ShapeOutside};
use crate::style::image_files::{Named, may_name};
use crate::style::{SheetText, read_sheet_in};

/// The text of a file that has to be one.
pub(crate) fn as_text(bytes: Vec<u8>) -> Result<String, String> {
    String::from_utf8(bytes).map_err(|_| "it isn't UTF-8 text".to_owned())
}

impl Document {
    /// An empty page: an `<html>` with an empty `<body>` ([`Document::body`]), for an app that builds all its UI
    /// from code, such as an immediate-mode one, with no markup to start from.
    pub fn new() -> Document {
        Document::from_html("untitled", "<html><body></body></html>")
    }

    /// Parses a page. `name` is what diagnostics call it.
    pub fn from_html(name: &str, html: &str) -> Document {
        Document::from_cooked(name, html, None)
    }

    /// [`Document::from_html`], reading what `cooked` has of the page and of the sheets it loads before its first frame
    /// rather than parse them ([`ruin::cook`]). The page is the same either way: a text that isn't the one that was
    /// cooked, to the byte, is parsed.
    pub fn from_cooked(name: &str, html: &str, cooked: Option<&Arc<Cooked>>) -> Document {
        Document::read(name, html, cooked, false)
    }

    /// [`Document::from_html`], for a page of the web's, which the browser component shows: its sheets may have rules
    /// that no standard has but such pages count on ([`Place::on_web`]).
    #[cfg(feature = "browser")]
    pub(crate) fn from_web(name: &str, html: &str) -> Document {
        Document::read(name, html, None, true)
    }

    fn read(name: &str, html: &str, cooked: Option<&Arc<Cooked>>, web: bool) -> Document {
        profiling::scope!("ruin read page");
        let mut sources = Sources::default();
        let mut atoms = Atoms::default();
        let ua_source = sources.add("<user-agent>", SourceText::BuiltIn(USER_AGENT_CSS));
        let mut ua_diags = Vec::new();
        let (ua, ua_shared) = read_sheet_in(
            cook::own(),
            &Place::default(),
            &SheetText::whole(&sources.get(ua_source).text),
            ua_source,
            0,
            Origin::UserAgent,
            &mut atoms,
            &mut ua_diags,
        );
        debug_assert!(ua_diags.is_empty(), "{ua_diags:?}");

        let shape_images = Arc::<ShapeImages>::default();
        let page = sources.add(name, html);
        let (markup, mut imports) = imports::Imports::reading(page, html, &mut atoms, cooked, web);
        let mut sheets = vec![ua];
        let mut sheet_info = vec![SheetInfo::new(imports.id(), "<user-agent>", Vec::new(), ua_shared)];
        let mut importers = Vec::new();
        let place = Place::default().on_web(web);
        for (i, block) in markup.style_blocks.iter().enumerate() {
            let mut diagnostics = Vec::new();
            let (mut sheet, shared) = read_sheet_in(
                imports.cooked(),
                &place,
                &SheetText::part(
                    &sources.get(page).text,
                    block.offset as usize..block.offset as usize + block.text.len(),
                ),
                page,
                block.offset,
                Origin::Author,
                &mut atoms,
                &mut diagnostics,
            );
            let (condition, media_diagnostics) = stylesheet::condition(&markup.tree, &atoms, block.node, page);
            sheet.condition = condition;
            let id = imports.id();
            if !sheet.imports.is_empty() {
                importers.push(id);
            }
            sheet.owner = Some(block.node);
            sheets.push(sheet);
            sheet_info.push(SheetInfo {
                #[cfg(feature = "cast")]
                within: Some(block.offset as usize..block.offset as usize + block.text.len()),
                owner: Some(block.node),
                media_diagnostics,
                ..SheetInfo::new(id, &format!("{name}#style{i}"), diagnostics, shared)
            });
        }
        // Searched for only when the page has their tags.
        let read_lottie = atoms.get("lottie").is_some_and(|tag| markup.read_tag(tag));
        let read_svg = atoms.svg().is_some_and(|tag| markup.read_tag(tag));
        let read_img = atoms.get("img").is_some_and(|tag| markup.read_tag(tag));
        // The style sheet names these, so their atoms are always there: a page searches for them only with one.
        let read_fields = ["input", "select", "textarea"]
            .iter()
            .any(|name| atoms.get(name).is_some_and(|tag| markup.read_tag(tag)));
        let has = |name: &str| atoms.get(name).is_some_and(|name| markup.read_attribute(name));
        let read_drops = has("drop-action");
        let read_keys = has(input::ACCESS_KEY);
        let read_touch = input::TOUCH_CHECKED.iter().any(|name| has(name));
        let tree = markup.tree;
        let lotties = if read_lottie {
            find_lotties(&tree, &atoms)
        } else {
            Vec::new()
        };
        let has_svg = read_svg && has_svg(&tree, &atoms);
        let imgs = if read_img {
            find_tagged(&tree, &atoms, "img")
        } else {
            Vec::new()
        };
        let lottie_attrs = [atoms.intern("src"), atoms.intern("loop")];
        let mut doc = Document {
            #[cfg(feature = "inspect")]
            motion_captures: Default::default(),
            #[cfg(feature = "cast")]
            passwords: Default::default(),
            handle_scope: classes::new_scope(),
            access_edits: 0,
            media_preferences: MediaPreferences::default(),
            media_input: MediaInput::default(),
            media_resolution: MediaResolution::default(),
            media_screen: MediaScreen::default(),
            env_variables: EnvVariables::default(),
            accent: None,
            told: user_settings::Told::default(),
            #[cfg(feature = "settings")]
            follows: None,
            platform: Platform::here(),
            sources,
            atoms,
            tree,
            page,
            parse_diagnostics: markup.diagnostics,
            #[cfg(feature = "bind")]
            missing_fields: Default::default(),
            code_made: Default::default(),
            sheets,
            sheet_info,
            index: None,
            engine: TextEngine::new(),
            fonts_sent: 0,
            pending_links: markup.style_links,
            imports,
            linked: Vec::new(),
            current: None,
            pictures: 0,
            #[cfg(feature = "bind")]
            bound: false,
            named_file: false,
            restyle: Vec::new(),
            restyle_at: SlimMap::default(),
            texts_changed: Vec::new(),
            svgs_changed: Vec::new(),
            scrolled: Vec::new(),
            translated: Vec::new(),
            pins: SlimMap::default(),
            pin_ranks: SlimMap::default(),
            fits: SlimMap::default(),
            orbits: SlimMap::default(),
            scenes: SlimMap::default(),
            repainted: Vec::new(),
            scroll_ranges: Vec::new(),
            movers: Default::default(),
            bars: Default::default(),
            extents: Vec::new(),
            extents_stale: true,
            work: UpdateWork::default(),
            generated_context: generated::ContextState::default(),
            carousels: carousel::Carousels::default(),
            features: Vec::new(),
            media: Media::default(),
            films: Default::default(),
            web_fonts: Default::default(),
            lotties,
            imgs,
            has_svg,
            restructured: false,
            splices: Default::default(),
            lottie_attrs,
            layouter: fresh::layouter(&shape_images),
            shape_images,
            users: Default::default(),
            deferred_focus: Default::default(),
            trails: Default::default(),
            navigation_focus: 0,
            domain: None,
            fields: Default::default(),
            controls: Default::default(),
            definitions: Default::default(),
            selects: Default::default(),
            overlays: Default::default(),
            target: None,
            input: Default::default(),
            events: Default::default(),
            cues: Default::default(),
            drags: Default::default(),
            density: Default::default(),
            looks: Default::default(),
            gliders: Default::default(),
            view_transition: None,
            leaving: Vec::new(),
            wake: f64::INFINITY,
            animating: Default::default(),
            registered: Arc::from([]),
            selections: Default::default(),
            text_marks: Default::default(),
            touch_tools: Default::default(),
            page_scroll: (0.0, 0.0),
            skip: Default::default(),
            anchoring: Default::default(),
            clipboard: None,
            timing: Default::default(),
            history: Default::default(),
        };
        doc.set_event_log(true);
        doc.link_own_sheets();
        for id in importers {
            doc.follow_imports(id, &SlimMap::default());
        }
        if read_fields {
            doc.find_fields(doc.tree.root(), true);
        }
        if read_drops {
            doc.check_drop_actions(doc.tree.root());
        }
        if read_touch {
            doc.check_touch_controls(doc.tree.root());
        }
        if read_keys {
            let found = doc.access_key_problems(doc.tree.root());
            doc.parse_diagnostics.extend(found);
        }
        let mut found = Vec::new();
        field::hint_problems(&doc.tree, &doc.atoms, doc.tree.root(), doc.page, &mut found);
        doc.parse_diagnostics.extend(found);
        if doc.shows_pads() {
            let found = doc.pad_problems();
            doc.parse_diagnostics.extend(found);
            doc.show_images(0);
        }
        doc
    }

    /// Links Ruin's own sheets, which need no host to read them.
    fn link_own_sheets(&mut self) {
        let links = std::mem::take(&mut self.pending_links).into_iter();
        let (own, files): (Vec<_>, Vec<_>) = links.partition(|l| native::is_builtin(&l.href));
        self.pending_links = files;
        for link in own {
            self.link_builtin(&link);
        }
    }

    /// Reads a page from disk, with the style sheets it links to (relative to the page), and what [`crate::cook::folder`] put
    /// beside it, if it did.
    pub fn open(path: impl AsRef<Path>) -> std::io::Result<Document> {
        let path = path.as_ref();
        let html = text_file(path)?;
        let mut cooked = path.as_os_str().to_owned();
        cooked.push(".cooked");
        // One of another build of Ruin is as good as none.
        let cooked = std::fs::read(cooked).ok().and_then(|bytes| Cooked::read(bytes).ok());
        let mut doc = Document::from_cooked(&path.display().to_string(), &html, cooked.map(Arc::new).as_ref());
        let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        doc.load_links(&dir);
        doc.load_animations(&dir);
        doc.load_images(&dir);
        doc.load_fonts(&dir);
        Ok(doc)
    }

    /// Loads the animations of `lottie` elements whose `src` isn't loaded yet, relative to `dir`, reporting the
    /// ones that can't be read.
    pub fn load_animations(&mut self, dir: &Path) {
        let mut linked = Vec::new();
        self.load_animations_with(|src| {
            let file = dir.join(src);
            let json = std::fs::read_to_string(&file).map_err(|e| e.to_string());
            linked.push(file);
            json
        });
        self.linked.extend(linked);
    }

    /// Loads the animations of `lottie` elements whose `src` isn't loaded yet, as [`Document::load_animations`]
    /// does, from `read`, which returns an animation's JSON from its `src` or why it can't: for a host that
    /// keeps its files somewhere other than a directory.
    pub fn load_animations_with(&mut self, mut read: impl FnMut(&str) -> Result<String, String>) {
        for (src, span) in self.animation_sites() {
            let json = match data_address(&src) {
                Some(bytes) => bytes.and_then(as_text),
                None => read(&src),
            };
            match json.and_then(|json| self.set_animation(&src, &json).result()) {
                Ok(_) => {
                    let warnings = self.animation_warnings(&src).to_vec();
                    self.unsupported(&src, span, &warnings);
                }
                Err(e) => self.missing_animation(&src, span, &e),
            }
        }
    }

    /// The animations [`Document::load_animations_with`] would read now: those `lottie` elements' `src` name that
    /// aren't loaded yet, each once. For a host that reads them in its own time and hands each to
    /// [`Document::load_animation`] as it comes, or says why it can't with [`Document::animation_failed`].
    pub fn wanted_animations(&self) -> Vec<String> {
        self.animation_sites().into_iter().map(|(src, _)| src).collect()
    }

    /// Notes that the animation `src` couldn't be had, for `why`: an error where the page first names it, for a host
    /// that reads them in its own time (see [`Document::wanted_animations`], which goes on naming it).
    pub fn animation_failed(&mut self, src: &str, why: &str) {
        if let Some((_, span)) = self.animation_sites().into_iter().find(|(s, _)| s == src) {
            self.missing_animation(src, span, why);
        }
    }

    /// Each animation not loaded yet, with where it's first named.
    pub(super) fn animation_sites(&self) -> Vec<(String, Span)> {
        let mut srcs: Vec<(String, Span)> = Vec::new();
        for n in self.lotties() {
            if let Some(src) = self.attr(n, "src")
                && !self.waits_for_value(n, src)
                && !self.media.animations.contains_key(src)
                && !srcs.iter().any(|(s, _)| s == src)
            {
                srcs.push((src.to_string(), self.tree.node(n).span));
            }
        }
        srcs
    }

    fn missing_animation(&mut self, src: &str, span: Span, why: &str) {
        self.parse_diagnostics.push(Diagnostic::error(
            "missing-animation",
            self.page,
            span,
            format!("can't load the animation `{}`: {why}", short(src)),
        ));
    }

    /// Loads (or replaces) the Lottie animation that `lottie` elements with `src` play, from its JSON, as
    /// [`Document::set_animation`] does, and makes what the file uses that isn't drawn diagnostics: for a host
    /// handing over files it read itself.
    pub fn load_animation(&mut self, src: &str, json: &str) -> Result<(), String> {
        self.set_animation(src, json).result()?;
        let warnings = self.animation_warnings(src).to_vec();
        let span = self
            .lotties()
            .find(|&n| self.attr(n, "src") == Some(src))
            .map_or_else(Span::default, |n| self.tree.node(n).span);
        self.unsupported(src, span, &warnings);
        Ok(())
    }

    /// Diagnoses what the animation `src` uses that isn't drawn, at `span`.
    fn unsupported(&mut self, src: &str, span: Span, warnings: &[String]) {
        self.parse_diagnostics.extend(warnings.iter().map(|w| {
            Diagnostic::warning(
                "lottie-unsupported",
                self.page,
                span,
                format!("the animation `{src}` uses what Ruin doesn't draw: {w}"),
            )
        }));
    }

    /// Loads (or replaces) the Lottie animation that `lottie` elements with `src` play, from its JSON. Fails
    /// with what's wrong when it isn't one. [`Document::animation_warnings`] has what it uses that isn't drawn.
    pub fn set_animation(&mut self, src: &str, json: &str) -> Change<String> {
        let mut anim = match Animation::parse(json) {
            Ok(anim) => anim,
            Err(why) => return Change::Failed(why),
        };
        if anim.uses_fonts() {
            anim.set_fonts(&mut self.engine);
        }
        // The image files it names that are loaded already; the others are loaded as images are.
        let files: Vec<String> = anim.image_files().into_iter().map(str::to_string).collect();
        for file in files {
            if let Some(image) = self.media.sources.get(&animation_image(src, &file)) {
                anim.set_image(&file, Arc::clone(image));
            }
        }
        self.media.animations.insert(src.to_string(), Arc::new(anim));
        let nodes: Vec<NodeId> = self.lotties().filter(|&n| self.attr(n, "src") == Some(src)).collect();
        self.svgs_changed.extend(nodes);
        self.find_playing();
        Change::Changed
    }

    /// What the animation loaded for `src` uses that isn't drawn, in words; empty when that's nothing, or there's no
    /// such animation.
    pub fn animation_warnings(&self, src: &str) -> &[String] {
        self.media.animations.get(src).map_or(&[], |a| &a.warnings)
    }

    /// Loads the images that `img` elements' `src` and `background-image`'s and `border-image`'s `url()` name and
    /// that aren't loaded yet, relative to `dir`, reporting the ones that can't be read. An address with a
    /// `#xywh=` fragment names a region of the file before the `#` (see [`Media::sprite`]): the file is loaded
    /// once for all its regions.
    pub fn load_images(&mut self, dir: &Path) {
        let mut linked = Vec::new();
        self.load_images_with(|src| {
            let file = dir.join(src);
            let bytes = std::fs::read(&file).map_err(|e| e.to_string());
            linked.push(file);
            bytes
        });
        self.linked.extend(linked);
    }

    /// Loads the images of `img` elements whose `src` isn't loaded yet, as [`Document::load_images`] does, from
    /// `read`, which returns an image file's bytes from its `src` or why it can't: for a host that keeps its files
    /// somewhere other than a directory. It isn't asked for one written into the page, in a `data:` address.
    pub fn load_images_with(&mut self, mut read: impl FnMut(&str) -> Result<Vec<u8>, String>) {
        for (src, source, span) in self.image_sites() {
            let bytes = match pads::pictures::is_address(&src) {
                true => Err("only an `img` shows a button's picture".to_string()),
                false => data_address(&src).unwrap_or_else(|| read(&src)),
            };
            let result = bytes.and_then(|bytes| self.load_image(&src, &bytes).map_err(|e| e.to_string()));
            if let Err(e) = result {
                self.missing_image(&src, source, span, &e);
            }
        }
    }

    /// Notes that the image `src` couldn't be had, for `why`: an error where the page first names it, for a host that
    /// reads them in its own time (see [`Document::wanted_images`], which goes on naming it).
    pub fn image_failed(&mut self, src: &str, why: &str) {
        if let Some((_, source, span)) = self.image_sites().into_iter().find(|(s, ..)| s == src) {
            self.missing_image(src, source, span, why);
        }
    }

    fn missing_image(&mut self, src: &str, source: SourceId, span: Span, why: &str) {
        let d = Diagnostic::error(
            "missing-image",
            source,
            span,
            format!("can't load the image `{}`: {why}", short(src)),
        );
        let d = match self.moved_file_help(source, src) {
            Some(help) => d.with_help(help),
            None => d,
        };
        self.parse_diagnostics.push(d);
    }

    /// Help for a file that isn't at `address`, when the sheet that names it, whose text is `source`, may have written that
    /// from the page.
    pub(super) fn moved_file_help(&self, source: SourceId, address: &str) -> Option<String> {
        let sheet = self.sheets.iter().find(|s| s.source == source)?;
        crate::style::address::from_page_help(sheet.address.as_deref()?, address)
    }

    /// The images [`Document::load_images_with`] would read now: those `img` elements' `src` and the sheets'
    /// and inline styles' `url()` name that aren't loaded yet, each once, without the `#xywh=` fragments. For a
    /// host that reads them in its own time and hands each to [`Document::load_image`] as it comes, or says why it
    /// can't with [`Document::image_failed`]. It has to read `data:` addresses, with [`data_address`].
    pub fn wanted_images(&self) -> Vec<String> {
        self.image_sites().into_iter().map(|(src, ..)| src).collect()
    }

    /// The style sheets [`Document::load_links_with`] would read now: those not loaded yet, which are the `href`s of the
    /// `link` elements in page order, then what sheets `@import`, from where the page is. A sheet that's loaded may import
    /// others, so ask again until there are none. For a host that reads them in its own time and hands each to
    /// [`Document::load_stylesheet`] as it comes, or says why it can't with [`Document::stylesheet_failed`]. Ruin's own
    /// ([`NATIVE_STYLE`], [`TOUCH_STYLE`]) aren't among them.
    pub fn wanted_stylesheets(&self) -> Vec<String> {
        self.pending_links
            .iter()
            .filter(|l| self.tree.get(l.node).is_some())
            .map(|l| l.href.clone())
            .chain(self.imports.wanted().map(str::to_string))
            .collect()
    }

    /// Each image not loaded yet, with where it's first named.
    pub(super) fn image_sites(&self) -> Vec<(String, SourceId, Span)> {
        let mut srcs: Vec<(String, SourceId, Span)> = Vec::new();
        self.image_uses(&mut |src, source, span, _| {
            if !self.media.sources.contains_key(src)
                && !self.media.pictures.contains_key(src)
                && !srcs.iter().any(|(s, ..)| s == src)
            {
                srcs.push((src.to_string(), source, span));
            }
        });
        srcs
    }

    /// Whether `node`'s `src` is no address yet but a binding, `{item.icon}`, whose value names the file once a model
    /// gives it one. In a component's `<template>` it stays a binding.
    #[cfg(feature = "bind")]
    fn waits_for_value(&self, node: NodeId, src: &str) -> bool {
        let template = |n| self.tag_name(n) == Some("template");
        let mut around = std::iter::successors(Some(node), |&n| self.tree.node(n).parent());
        lint::unheard::bound(src) && (!self.was_bound() || around.any(template))
    }

    #[cfg(not(feature = "bind"))]
    fn waits_for_value(&self, _node: NodeId, _src: &str) -> bool {
        false
    }

    /// Calls `f` with every image file the page names (without its `#` fragment), where, and whether a border image
    /// names it. The image files of the animations `lottie` elements play are named beside the animation's own.
    fn image_uses(&self, f: &mut dyn FnMut(&str, SourceId, Span, bool)) {
        let mut want = |src: &str, source, span, border| {
            f(src.split_once('#').map_or(src, |(file, _)| file), source, span, border)
        };
        for n in self.lotties() {
            let Some(src) = self.attr(n, "src") else { continue };
            let Some(anim) = self.media.animations.get(src) else {
                continue;
            };
            for file in anim.image_files() {
                want(&animation_image(src, file), self.page, self.tree.node(n).span, false);
            }
        }
        for &n in &self.imgs {
            // A button's picture is no file: Ruin has it.
            let file = |s: &&str| !pads::pictures::is_address(s) && !self.waits_for_value(n, s);
            if let Some(src) = self.attr(n, "src").filter(file) {
                // A component's is in its own file.
                let node = self.tree.node(n);
                want(src, node.source.unwrap_or(self.page), node.span, false);
            }
        }
        // Background, mask, border, list marker, content and shape images, in the sheets (whether a rule matches yet or not) and
        // in inline styles, some of which name them through custom properties.
        let styles: Vec<(Span, &str)> = match self.atoms.get("style") {
            Some(style) => {
                let all = self.tree.descendants(self.tree.root());
                all.filter_map(|n| Some((n, &*self.tree.element(n)?.attr(style)?.value)))
                    .filter(|(_, text)| may_name(text) || text.contains("--"))
                    .map(|(n, text)| (self.tree.node(n).span, text))
                    .collect()
            }
            None => Vec::new(),
        };
        // One that only sets or uses a custom property is read just where one may name a file.
        let any = styles.iter().any(|(_, text)| may_name(text))
            || !styles.is_empty() && Named::gather(&self.sheets, [].into_iter(), &self.registered).any();
        let parse = |text| crate::style::read_inline(text, self.imports.web);
        let inline: Vec<_> = styles
            .iter()
            .filter(|_| any)
            .map(|&(span, text)| (span, parse(text)))
            .collect();
        let named = Named::gather(&self.sheets, inline.iter().map(|(_, d)| &d[..]), &self.registered);
        let mut files = named.files();
        for sheet in &self.sheets {
            for d in sheet.rules.iter().flat_map(|r| r.declarations.iter()) {
                files.each(&d.decl, sheet.address.as_ref(), &mut |src, border| {
                    want(src, sheet.source, d.span, border)
                });
            }
            // The addresses in keyframes are the page's already.
            for d in sheet
                .keyframes
                .iter()
                .flat_map(|k| &k.frames)
                .flat_map(|k| k.declarations.iter())
            {
                files.each(&d.decl, None, &mut |src, border| {
                    want(src, sheet.source, d.span, border)
                });
            }
        }
        for (span, decls) in &inline {
            for d in decls {
                files.each(&d.decl, None, &mut |src, border| want(src, self.page, *span, border));
            }
        }
    }

    /// Loads (or replaces) the image that `img` elements with `src`, and backgrounds with `url(src)`, show, from an
    /// image file's bytes, in any format [`ruin::image::Image::decode`] reads, or an SVG file, drawn as the shapes
    /// it is at whatever size it's shown. An animated GIF, WebP or PNG plays while it's in view. What an SVG file has
    /// that Ruin doesn't draw, and a texture file's frames after its first, are warnings where it's named.
    pub fn load_image(&mut self, src: &str, bytes: &[u8]) -> Result<(), image::Error> {
        if svg_image::is_svg(bytes) {
            let text = String::from_utf8_lossy(bytes);
            let picture = svg_image::picture(src, &text)?;
            for w in &picture.warnings {
                self.warn_where_named(
                    src,
                    false,
                    "svg-image",
                    format!("the SVG image `{}` has what Ruin doesn't draw: {w}", short(src)),
                );
            }
            let message = format!(
                "a border image doesn't draw the SVG file `{}` yet; use a PNG, or a gradient",
                short(src)
            );
            self.warn_where_named(src, true, "svg-image", message);
            self.set_picture(src, Arc::new(picture));
            return Ok(());
        }
        let image = image::Image::decode(bytes)?;
        if image.is_animated() && image.animation().is_none() {
            let message = format!(
                "`{}` shows only its first frame: Ruin plays GIF, WebP and PNG files of up to 4096 by 2048 pixels",
                short(src)
            );
            self.warn_where_named(src, false, "animated-image", message);
        }
        self.set_image(src, Arc::new(image));
        Ok(())
    }

    /// Warns, once however often the file is loaded, where the page first names image file `src`, or with
    /// `borders`, at each border image that names it.
    fn warn_where_named(&mut self, src: &str, borders: bool, code: &'static str, message: String) {
        let mut sites = Vec::new();
        self.image_uses(&mut |s, source, span, border| {
            if s == src && (border || !borders) && (borders || sites.is_empty()) {
                sites.push((source, span));
            }
        });
        if sites.is_empty() && !borders {
            sites.push((self.page, Span::new(0, 0)));
        }
        for (source, span) in sites {
            let d = Diagnostic::warning(code, source, span, message.clone());
            let d = match data_address::help(src).filter(|_| message.ends_with("(unclosed-tag)")) {
                Some(help) => d.with_help(help),
                None => d,
            };
            if !self.parse_diagnostics.contains(&d) {
                self.parse_diagnostics.push(d);
            }
        }
    }

    /// Sets (or replaces) the image that `img` elements with `src`, and backgrounds, border images and list markers with
    /// `url(src)`, show: one decoded already, or made from pixels ([`ruin::image::Image::from_rgba8`]), or shared
    /// with other documents. Addresses that add a `#xywh=` fragment to `src` show regions of it.
    pub fn set_image(&mut self, src: &str, image: Arc<image::Image>) -> Change {
        self.set_animation_images(src, &image);
        let picture = self.media.pictures.remove(src);
        self.films.add(&image, self.media.time);
        let before = self.media.sources.insert(src.to_string(), image);
        if before.as_ref().is_some_and(|b| b.is_animated()) {
            self.films.keep(self.media.sources.values());
        }
        let changed = picture.is_some() || before.is_none_or(|b| !Arc::ptr_eq(&b, &self.media.sources[src]));
        if changed {
            self.find_shown();
            self.repaint_backgrounds(src);
        }
        Change::when(changed)
    }

    /// Forgets the image `img` elements with `src`, and backgrounds with `url(src)`, show: they're empty until
    /// it's set again.
    pub fn remove_image(&mut self, src: &str) {
        let picture = self.media.pictures.remove(src);
        if self.media.sources.remove(src).is_some() || picture.is_some() {
            self.films.keep(self.media.sources.values());
            self.find_shown();
            self.repaint_backgrounds(src);
        }
    }

    /// Gives the animations whose image layers show image file `src` its pixels, and repaints the `lottie` elements
    /// that play them.
    fn set_animation_images(&mut self, src: &str, image: &Arc<image::Image>) {
        let mut changed = Vec::new();
        for (anim_src, anim) in &mut self.media.animations {
            let files: Vec<String> = anim
                .image_files()
                .into_iter()
                .filter(|f| animation_image(anim_src, f) == src)
                .map(str::to_string)
                .collect();
            if !files.is_empty() {
                let anim = Arc::make_mut(anim);
                for file in &files {
                    anim.set_image(file, Arc::clone(image));
                }
                changed.push(anim_src.clone());
            }
        }
        if changed.is_empty() {
            return;
        }
        for anim_src in changed {
            let nodes: Vec<NodeId> = self
                .lotties()
                .filter(|&n| self.attr(n, "src") == Some(&anim_src))
                .collect();
            self.svgs_changed.extend(nodes);
        }
        self.find_playing();
    }

    /// Repaints the boxes whose background, mask or border image shows the image `src` names (or a region of it), and lays
    /// out again the lines beside those whose shape it is, at the next update.
    pub(crate) fn repaint_backgrounds(&mut self, src: &str) {
        self.shape_images.follow(&self.media, src);
        let Some((frame, _)) = &self.current else {
            return;
        };
        let styles = &frame.styles;
        let names = |u: &str| u == src || u.split_once('#').is_some_and(|(file, _)| file == src);
        let named = |i: &crate::style::values::BgImage| i.picture().is_some_and(|(u, _)| names(u));
        let masks = |s: &ComputedStyle| {
            let layers = s.mask_image.as_deref().unwrap_or(&[]);
            layers.iter().any(|l| matches!(l, MaskImage::Image(i) if named(i)))
        };
        let shows = |n: NodeId| {
            styles.get(n).is_some_and(|s| {
                masks(s)
                    || s.background_image.as_ref().is_some_and(|l| l.iter().any(named))
                    || s.border_image.as_ref().and_then(|b| b.url()).is_some_and(names)
            })
        };
        let shaped = |n: NodeId| {
            styles.get(n).is_some_and(|s| {
                let outside = s.shape.as_ref().map(|f| &f.outside);
                matches!(outside, Some(ShapeOutside::Image(i)) if i.picture().is_some_and(|(src, _)| names(src)))
            })
        };
        for n in self.tree.descendants(self.tree.root()) {
            if shows(n) {
                self.repainted.push(n);
                // A masked element of an svg has no box: its svg draws it.
                if frame.layout.box_index(n).is_none() {
                    self.svgs_changed.extend(svg_root(&self.tree, &self.atoms, n));
                }
            }
            if shaped(n) {
                self.texts_changed.push(n);
            }
        }
        // Those on their way from it or to it, or that a keyframe shows it in.
        let tracks = self.media.tracks.iter().filter(|t| {
            matches!(
                t.property,
                Animatable::BackgroundImage | Animatable::BorderImageSource | Animatable::MaskImage
            ) && t.shows_image(names)
        });
        for t in tracks {
            self.repainted.push(t.node);
            if frame.layout.box_index(t.node).is_none() {
                self.svgs_changed.extend(svg_root(&self.tree, &self.atoms, t.node));
            }
        }
        // Markers can change between text and image, or change natural size. Re-enter generated
        // content through the normal style/layout path, including images that were missing before.
        let uses_marker = |n: NodeId| {
            styles.get(n).is_some_and(|s| {
                s.display.is_list_item()
                    && s.list_style_image
                        .as_ref()
                        .and_then(|i| i.picture())
                        .is_some_and(|(u, _)| names(u))
            })
        };
        for owner in self.tree.generated_owners() {
            for generated in self.tree.generated(owner).into_iter().flatten() {
                self.repainted
                    .extend(self.tree.descendants(generated).filter(|&n| shows(n)));
                self.texts_changed
                    .extend(self.tree.descendants(generated).filter(|&n| shaped(n)));
            }
        }
        // Images in `content`: one in the place of a box is laid out and drawn again, and one among other parts is made
        // again with its box, which may have gone without it.
        let (mut replaced, mut markers) = (Vec::new(), Vec::new());
        let boxes = (self.tree.descendants(self.tree.root()))
            .chain(self.tree.generated_boxes())
            .chain(self.tree.scroll_parts());
        for n in boxes {
            let Some(content) = styles.get(n).map(|s| &s.content) else {
                continue;
            };
            if content.replacement().is_some_and(|i| named(i)) {
                replaced.push(n);
            } else if uses_marker(n) || content.images().any(|i| named(i)) {
                let owner = self.tree.scroll_part_of(n);
                markers.push(owner.unwrap_or_else(|| self.tree.outside_generated(n)));
            }
        }
        if !replaced.is_empty()
            && let Some((frame, _)) = &mut self.current
        {
            self.svgs_changed.extend(&replaced);
            self.texts_changed.extend(&replaced);
            frame.styles.replaced.extend(replaced);
            size_content(&mut frame.styles, &self.media);
        }
        markers.sort_unstable();
        markers.dedup();
        for n in markers {
            self.history.cause(n, RestyleCause::ImageLoaded);
            self.queue_restyle(n, false);
        }
    }

    /// Finds the image each `img` element just added shows: those from index `from` of [`Document::imgs`] on. The next
    /// update styles and lays them out as it does what's added.
    pub(crate) fn show_images(&mut self, from: usize) {
        if from == self.imgs.len() {
            return;
        }
        let Some(src) = self.atoms.get("src") else { return };
        for &n in &self.imgs[from..] {
            let src = self.tree.element(n).and_then(|e| e.attr(src));
            let Some(sprite) = src.and_then(|s| self.img_sprite(n, s.value.as_str())) else {
                continue;
            };
            if let Some((frame, _)) = &mut self.current {
                set_natural_size(&mut frame.styles, n, &sprite);
            }
            self.media.images.insert(n, sprite);
        }
    }

    /// Finds again the image each `img` element shows, for paint and layout (see [`Media::images`]): those whose
    /// image changed are laid out and painted again, sized by their new image's natural size.
    pub(crate) fn find_shown(&mut self) {
        let Some(src) = self.atoms.get("src") else {
            return;
        };
        let mut shown = std::mem::take(&mut self.media.images);
        let before = std::mem::take(&mut shown);
        for &n in &self.imgs {
            let sprite = self
                .tree
                .element(n)
                .and_then(|e| e.attr(src))
                .and_then(|s| self.img_sprite(n, s.value.as_str()));
            if let Some(sprite) = sprite {
                shown.insert(n, sprite);
            }
        }
        let styles = self.current.as_mut().map(|c| &mut c.0.styles);
        let mut changed: Vec<NodeId> = Vec::new();
        for (&n, image) in &shown {
            if before.get(&n).is_none_or(|b| b != image) {
                changed.push(n);
            }
        }
        changed.extend(before.keys().filter(|n| !shown.contains_key(n)));
        if let Some(styles) = styles {
            for &n in &changed {
                match shown.get(&n) {
                    Some(image) => set_natural_size(styles, n, image),
                    None if content_image(styles, n).is_some() => {}
                    None => {
                        styles.natural_sizes.remove(&n);
                    }
                }
            }
        }
        for &n in &changed {
            self.svgs_changed.push(n);
            self.texts_changed.push(n);
        }
        self.media.images = shown;
    }
}

impl Document {
    /// Loads component files and style sheets linked relative to `dir`, including sheets named by `@import`.
    pub fn load_links(&mut self, dir: &Path) {
        let mut linked = Vec::new();
        self.load_links_with(|href| {
            let file: PathBuf = dir.join(href);
            let css = text_file(&file).map_err(|e| e.to_string());
            let name = file.display().to_string();
            linked.push(file);
            css.map(|css| (name, css))
        });
        self.linked.extend(linked);
    }

    /// Loads component files and style sheets that `link` elements name and sheets they `@import`, as [`Document::load_links`] does, from
    /// `read`, which returns a file's name (what its diagnostics call it) and text from its address, or why it can't:
    /// for a host that keeps its files somewhere other than a directory. An address is a `link`'s `href`, or as the page
    /// would write it for one that another sheet names. Ruin's own sheets (`ruin:native`, `ruin:touch`) are
    /// there from the start, and aren't asked for.
    pub fn load_links_with(&mut self, mut read: impl FnMut(&str) -> Result<(String, String), String>) {
        let mut read = |href: &str| match data_address(href) {
            Some(bytes) => bytes.and_then(as_text).map(|css| (href.to_owned(), css)),
            None => read(href),
        };
        for href in self.wanted_components() {
            self.component_file(&href, read(&href));
        }
        while !self.pending_links.is_empty() || !self.imports.waiting.is_empty() {
            self.load_wanted(&mut read);
        }
    }

    /// Loads what [`Document::wanted_stylesheets`] names now, and not what those import in turn.
    pub(crate) fn load_wanted(&mut self, mut read: impl FnMut(&str) -> Result<(String, String), String>) {
        let imported: Vec<String> = self.imports.wanted().map(str::to_string).collect();
        for link in std::mem::take(&mut self.pending_links) {
            if self.tree.get(link.node).is_none() {
                continue;
            }
            let sheet = read(&link.href);
            self.link_read(&link, sheet);
        }
        // Read once, however many import it.
        for address in imported {
            self.import_read(&address, &read(&address));
        }
    }

    /// Loads the style sheet that `link` elements name as `href`, or that a sheet imports, and that isn't loaded yet, from
    /// its text: for a host that reads them in its own time (see [`Document::wanted_stylesheets`]).
    pub fn load_stylesheet(&mut self, href: &str, css: &str) {
        self.sheet_came(href, &Ok((href.to_owned(), css.to_owned())));
    }

    fn sheet_came(&mut self, href: &str, sheet: &Result<(String, String), String>) {
        for link in self.take_links(href) {
            self.link_read(&link, sheet.clone());
        }
        self.import_read(href, sheet);
    }

    /// Notes that the style sheet `href` couldn't be had, for `why`: an error on each `link` or `@import` that names it,
    /// for a host that reads them in its own time (see [`Document::wanted_stylesheets`], which no longer names it).
    pub fn stylesheet_failed(&mut self, href: &str, why: &str) {
        self.sheet_came(href, &Err(why.to_owned()));
    }

    /// Takes the links to `href` out of those waiting for their sheets.
    fn take_links(&mut self, href: &str) -> Vec<StyleLink> {
        let (taken, left) = std::mem::take(&mut self.pending_links)
            .into_iter()
            .partition(|l| l.href == href && self.tree.get(l.node).is_some());
        self.pending_links = left;
        taken
    }

    /// Installs the sheet `link` names, its name and text, or says why there's none.
    fn link_read(&mut self, link: &StyleLink, sheet: Result<(String, String), String>) {
        match sheet {
            // In the page's order among its `<style>` blocks (after the user agent's sheet), not after them all.
            Ok((name, css)) => {
                self.put_stylesheet(&name, css.into(), Some(link), Origin::Author);
            }
            Err(e) => self.parse_diagnostics.push(Diagnostic::error(
                "missing-stylesheet",
                self.page,
                link.span,
                format!("can't read the style sheet `{}`: {e}", short(&link.href)),
            )),
        }
    }

    /// Adds an author style sheet, or replaces every occurrence already loaded under `name`.
    /// Linked occurrences retain their individual media conditions and document order.
    /// Addresses in it are from the page, or from where the sheet it replaces was linked or imported.
    /// It may `@import` others: load them as a page's own ([`Document::load_links_with`]).
    pub fn set_stylesheet(&mut self, name: &str, css: &str) -> Change {
        self.set_stylesheet_with_origin(name, css, Origin::Author)
    }

    /// Adds or replaces a named sheet with an explicit cascade origin. Normal author rules beat
    /// user rules, which beat user-agent rules; important declarations reverse that order.
    /// Replacing a sheet may change its origin. Linked and markup sheets remain author-origin.
    pub fn set_stylesheet_with_origin(&mut self, name: &str, css: &str, origin: Origin) -> Change {
        self.put_stylesheet(name, css.into(), None, origin);
        Change::Changed
    }

    /// [`set_stylesheet`](Document::set_stylesheet), for a sheet that's a constant in the program: its text isn't copied.
    pub(crate) fn set_built_in_stylesheet(&mut self, name: &str, css: &'static str) {
        self.put_stylesheet(name, SourceText::BuiltIn(css), None, Origin::Author);
    }

    /// Whether a style sheet was added under `name`, through a stylesheet setter or a `link`.
    pub fn has_stylesheet(&self, name: &str) -> bool {
        self.sheet_info.iter().any(|s| s.name == name)
    }

    /// The component, style sheet, animation and font files the page links to, whether or not they could be read: what a live
    /// host watches, along with the page.
    pub fn linked_files(&self) -> &[PathBuf] {
        &self.linked
    }

    /// Adds a font face for `font-family: <family>`, from a TrueType, OpenType, WOFF or WOFF2 file's bytes. False if
    /// they aren't a font.
    pub fn add_font(&mut self, family: &str, data: Vec<u8>, info: FaceInfo) -> bool {
        let data = match crate::text::font_file(&data) {
            Ok(std::borrow::Cow::Owned(decoded)) => decoded,
            Ok(std::borrow::Cow::Borrowed(_)) => data,
            Err(_) => return false,
        };
        self.current = None;
        let added = self.engine.add_face(family, data, info).is_some();
        if added {
            self.set_animation_fonts();
        }
        added
    }

    /// Adds a font for characters no font the page chose has, looked in before the platform's fallback fonts
    /// (see [`TextEngine::add_fallback_face`]): how a host without installed fonts, as on the web, draws
    /// Arabic or Hebrew. False if it isn't a font or was added already.
    pub fn add_fallback_font(&mut self, font: &FallbackFont) -> bool {
        let added = self.engine.add_fallback_face(font);
        if added {
            self.current = None;
            self.set_animation_fonts();
        }
        added
    }

    /// Sets the text of animations in fonts their files carry no glyphs for again, in the fonts the page has now,
    /// and repaints the `lottie` elements that play them.
    pub(crate) fn set_animation_fonts(&mut self) {
        let mut changed = Vec::new();
        for (src, anim) in &mut self.media.animations {
            if anim.uses_fonts() {
                Arc::make_mut(anim).set_fonts(&mut self.engine);
                changed.push(src.clone());
            }
        }
        if changed.is_empty() {
            return;
        }
        for src in changed {
            let nodes: Vec<NodeId> = self.lotties().filter(|&n| self.attr(n, "src") == Some(&src)).collect();
            self.svgs_changed.extend(nodes);
        }
        self.find_playing();
    }

    /// Whether font families are also looked for among the fonts installed on the machine, as a browser looks for
    /// them, with the platform's fallback fonts for characters the chosen font lacks. Off by default, so every
    /// machine draws a page the same way; see [`TextEngine::set_system_fonts`].
    pub fn set_system_fonts(&mut self, on: bool) -> Change {
        let change = self.engine.set_system_fonts(on);
        if change.changed() {
            self.current = None;
            self.set_animation_fonts();
        }
        change
    }

    /// Keeps room for classic scrollbars `width` pixels wide, as a browser does on Windows and Linux (about 15): a
    /// box with `overflow: scroll`, or `auto` once it overflows, lays its content out that much narrower or
    /// shorter, and its scrollbar is drawn in that room. The default, 0, is overlay scrollbars, drawn over the
    /// content as on macOS and phones.
    pub fn set_scrollbar_width(&mut self, width: f32) -> Change {
        let change = self.layouter.set_scrollbar_width(width);
        if change.changed() {
            self.current = None;
        }
        change
    }

    pub fn scrollbar_width(&self) -> f32 {
        self.layouter.scrollbar_width()
    }

    /// Takes back the ranges a [`Damage::Paint`] handed out, once drawn, for the next update to fill rather
    /// than allocate its own: a host that gives them back makes no allocation for them frame to frame.
    pub fn give_back(&mut self, ranges: Vec<Range<usize>>) {
        if let Some((_, index)) = &mut self.current {
            index.give_back(ranges);
        }
    }

    /// Takes back what a [`Damage::Splice`] handed out, as [`Document::give_back`] does ranges.
    pub fn give_back_splice(&mut self, splice: Splice) {
        if let Some((_, index)) = &mut self.current {
            index.give_back_splice(splice);
        }
    }

    /// Which document this is, of all the program made, and which of the pictures its updates came to it shows: what a
    /// renderer compares to know that it has the last one.
    pub(crate) fn picture(&self) -> (u64, u64) {
        (self.handle_scope, self.pictures)
    }

    /// Takes back whatever `damage` handed out ([`Document::give_back`], [`Document::give_back_splice`]).
    pub fn give_back_damage(&mut self, damage: Damage) {
        match damage {
            Damage::Paint(ranges) => self.give_back(ranges),
            Damage::Splice(splice) => self.give_back_splice(splice),
            Damage::None | Damage::Full => {}
        }
    }

    /// Shared scheduler for eligible text batches. Clone it to share across documents.
    pub fn jobs(&self) -> &Pool {
        self.layouter.jobs()
    }

    /// What the document splits big batches of work across threads with (a thousand texts changing at once, a
    /// first layout): rayon's global pool by default (feature `threads`), or your engine's own job system, or
    /// [`Pool::serial`] to keep everything on the thread that updates the document. Small changes run on that
    /// thread whatever this is.
    pub fn set_jobs(&mut self, jobs: Pool) -> Change {
        self.layouter.set_jobs(jobs)
    }

    /// The fonts and shaper, for a GPU renderer to rasterize glyphs with.
    pub fn engine_mut(&mut self) -> &mut TextEngine {
        &mut self.engine
    }

    /// Problems in the markup, in the elements and attributes code made ([`Document::create_element`],
    /// [`Document::set_attr`]), while they have them, in the style sheets and in the scene files.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut all = self.parse_diagnostics.clone();
        #[cfg(feature = "bind")]
        all.extend(self.field_warnings());
        all.extend(self.code_problems());
        for s in &self.sheet_info {
            all.extend(s.diagnostics.iter().cloned());
            all.extend(s.media_diagnostics.iter().cloned());
        }
        all.extend(self.scene_problems());
        all
    }

    pub fn sources(&self) -> &Sources {
        &self.sources
    }

    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    pub fn atoms(&self) -> &Atoms {
        &self.atoms
    }

    /// Diagnostics as compiler-style text.
    pub fn render_diagnostics(&self, diagnostics: &[Diagnostic]) -> String {
        diag::render_text(diagnostics, &self.sources)
    }

    /// Diagnostics as JSON.
    pub fn render_diagnostics_json(&self, diagnostics: &[Diagnostic]) -> String {
        diag::render_json(diagnostics, &self.sources)
    }
}

/// The address of image file `file`, which the animation at `src` names, relative to it: beside it, unless it's a
/// full address or a path from the root.
fn animation_image(src: &str, file: &str) -> String {
    if file.contains("://") || file.starts_with('/') || file.starts_with("data:") {
        return file.to_string();
    }
    match src.rfind(['/', '\\']) {
        Some(k) => format!("{}{file}", &src[..=k]),
        None => file.to_string(),
    }
}

/// The text of a page's or a style sheet's file. It's UTF-8, or the UTF-16 that some of Windows' own programs write, whose
/// first two bytes say so; what marks the start of either isn't part of the text.
fn text_file(path: &Path) -> std::io::Result<String> {
    let mut bytes = std::fs::read(path)?;
    let wide = |of: fn([u8; 2]) -> u16, bytes: &[u8]| {
        let units: Vec<u16> = bytes[2..].as_chunks().0.iter().map(|&two| of(two)).collect();
        String::from_utf16(&units).map_err(std::io::Error::other)
    };
    match &bytes[..] {
        [0xff, 0xfe, ..] => return wide(u16::from_le_bytes, &bytes),
        [0xfe, 0xff, ..] => return wide(u16::from_be_bytes, &bytes),
        [0xef, 0xbb, 0xbf, ..] => drop(bytes.drain(..3)),
        _ => {}
    }
    String::from_utf8(bytes).map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "it isn't text in UTF-8"))
}
