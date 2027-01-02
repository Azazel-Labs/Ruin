//! VS Code's color themes: what color, weight and slant each scope has, and the editor's own colors.

use std::collections::HashMap;

use super::grammar::selector::is_in;
use super::grammar::{Highlighter, Scopes};
use super::json::Json;

/// How a piece of code looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// Its color, as red, green, blue and how solid it is.
    pub color: [u8; 4],
    /// Bold.
    pub bold: bool,
    /// Slanted.
    pub italic: bool,
    /// A line under it.
    pub underline: bool,
    /// A line through it.
    pub strikethrough: bool,
}

/// What a theme's rule sets: what it leaves out is as it was around it.
#[derive(Clone, Copy, Debug, Default)]
struct Sets {
    color: Option<[u8; 4]>,
    /// Bold, italic, underline and strikethrough, a bit each.
    font: Option<u8>,
}

const BOLD: u8 = 1;
const ITALIC: u8 = 2;
const UNDERLINE: u8 = 4;
const STRIKETHROUGH: u8 = 8;

impl Sets {
    /// These, with `other`'s where it has some.
    fn with(self, other: Sets) -> Sets {
        Sets {
            color: other.color.or(self.color),
            font: other.font.or(self.font),
        }
    }
}

/// A rule for a scope that's in others.
#[derive(Clone, Debug)]
struct Within {
    /// The scopes around it, the nearest first, with `>` before one that must be right around.
    parents: Vec<String>,
    /// How many names the scope it's written for has: more is more exact.
    depth: usize,
    sets: Sets,
}

/// The rules for a scope, and for the kinds of it.
#[derive(Clone, Debug, Default)]
struct Rules {
    any: Sets,
    /// How many names the scope that `any` was last written for has.
    depth: usize,
    within: Vec<Within>,
    kinds: HashMap<String, Rules>,
}

impl Rules {
    fn add(&mut self, scope: &str, parents: &[String], depth: usize, sets: Sets) {
        if !scope.is_empty() {
            let (first, rest) = scope.split_once('.').unwrap_or((scope, ""));
            if !self.kinds.contains_key(first) {
                // A kind has what's been said of all of them.
                let new = Rules {
                    any: self.any,
                    depth: self.depth,
                    within: self.within.clone(),
                    kinds: HashMap::new(),
                };
                self.kinds.insert(first.to_owned(), new);
            }
            if let Some(kind) = self.kinds.get_mut(first) {
                kind.add(rest, parents, depth + 1, sets);
            }
            return;
        }
        if parents.is_empty() {
            self.any = self.any.with(sets);
            self.depth = depth;
            return;
        }
        match self.within.iter_mut().find(|w| w.parents == parents) {
            Some(known) => {
                known.depth = depth;
                known.sets = known.sets.with(sets);
            }
            None => self.within.push(Within {
                parents: parents.to_vec(),
                depth,
                sets: self.any.with(sets),
            }),
        }
    }

    /// The rules for a scope's own kind, or the nearest that has some.
    fn of(&self, scope: &str) -> &Rules {
        let mut rules = self;
        for name in scope.split('.') {
            match rules.kinds.get(name) {
                Some(kind) => rules = kind,
                None => break,
            }
        }
        rules
    }
}

/// Which of VS Code's four sets of colors a theme starts from: what it doesn't say is as in that one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Base {
    /// `vs-dark`.
    #[default]
    Dark,
    /// `vs`.
    Light,
    /// `hc-black`, for people who need more contrast.
    DarkContrast,
    /// `hc-light`.
    LightContrast,
}

impl Base {
    /// By the name an extension's `uiTheme` has for it.
    pub(super) fn named(name: &str) -> Base {
        match name {
            "vs" => Base::Light,
            "hc-black" => Base::DarkContrast,
            "hc-light" => Base::LightContrast,
            _ => Base::Dark,
        }
    }

    /// VS Code's own color where a theme has none.
    fn color(self, name: &str) -> Option<[u8; 4]> {
        // Dark, light, and the two with more contrast.
        let all = match name {
            "editor.foreground" => ["#bbbbbb", "#333333", "#ffffff", "#292929"],
            "editor.background" => ["#1e1e1e", "#ffffff", "#000000", "#ffffff"],
            "editor.lineHighlightBorder" => ["#282828", "#eeeeee", "#f38518", "#0f4a85"],
            "editor.selectionBackground" => ["#264f78", "#add6ff", "#f3f518", "#0f4a85"],
            "editorCursor.foreground" => ["#aeafad", "#000000", "#ffffff", "#0f4a85"],
            "editorLineNumber.foreground" => ["#858585", "#237893", "#ffffff", "#292929"],
            "editorLineNumber.activeForeground" => ["#c6c6c6", "#0b216f", "#f38518", "#0f4a85"],
            _ => return self.box_color(name),
        };
        read_color(all[self as usize])
    }

    /// The same for what's found in the text, and for the find box. Where one is empty, VS Code has none.
    fn box_color(self, name: &str) -> Option<[u8; 4]> {
        let all = match name {
            "editor.findMatchBackground" => ["#515c6a", "#a8ac94", "", ""],
            "editor.findMatchHighlightBackground" => ["#ea5c0055", "#ea5c0055", "", ""],
            "editor.findRangeHighlightBackground" => ["#3a3d4166", "#b4b4b44d", "", ""],
            "editor.findMatchBorder" | "editor.findMatchHighlightBorder" => ["", "", "#f38518", "#0f4a85"],
            "editorBracketMatch.background" => ["#0064001a", "#0064001a", "#0064001a", "#0000"],
            "editorBracketMatch.border" => ["#888888", "#b9b9b9", "#6fc3df", "#0f4a85"],
            "editor.snippetTabstopHighlightBackground" => ["#7c7c7c4d", "#0a326433", "#7c7c7c4d", "#0a326433"],
            "editor.snippetFinalTabstopHighlightBorder" => ["#525252", "#0a326480", "#525252", "#292929"],
            "editorWidget.background" => ["#252526", "#f3f3f3", "#0c141f", "#ffffff"],
            "editorWidget.foreground" | "input.foreground" => ["#cccccc", "#616161", "#ffffff", "#292929"],
            "editorStickyScrollHover.background" => ["#2a2d2e", "#f0f0f0", "", "#0f4a851a"],
            "editorStickyScroll.border" => ["", "", "#6fc3df", "#0f4a85"],
            "scrollbar.shadow" => ["#000000", "#dddddd", "", ""],
            "scrollbarSlider.background" => ["#79797966", "#64646466", "#6fc3df99", "#0f4a8566"],
            "scrollbarSlider.hoverBackground" => ["#646464b3", "#646464b3", "#6fc3dfcc", "#0f4a85cc"],
            "scrollbarSlider.activeBackground" => ["#bfbfbf66", "#00000099", "#6fc3df", "#0f4a85"],
            "minimap.foregroundOpacity" => ["#000f"; 4],
            "editorOverviewRuler.findMatchForeground" => ["#d186167e", "#d186167e", "#ab5a00", "#ab5a00"],
            "widget.border" | "input.border" => ["", "", "#6fc3df", "#0f4a85"],
            "widget.shadow" => ["#0000005c", "#00000029", "", ""],
            "input.background" => ["#3c3c3c", "#ffffff", "#000000", "#ffffff"],
            "input.placeholderForeground" => ["#cccccc80", "#61616180", "#ffffffb3", "#292929b3"],
            "inputOption.activeBackground" => ["#007fd466", "#0090f133", "", ""],
            "inputOption.activeForeground" => ["#ffffff", "#000000", "#ffffff", "#292929"],
            "inputOption.activeBorder" => ["#007acc", "#007acc", "#6fc3df", "#0f4a85"],
            "inputValidation.errorBorder" => ["#be1100", "#be1100", "#6fc3df", "#0f4a85"],
            "inputValidation.infoBorder" => ["#007acc", "#007acc", "#6fc3df", "#0f4a85"],
            "editorLink.activeForeground" => ["#4e94ce", "#0000ff", "#00ffff", "#292929"],
            "toolbar.hoverBackground" => ["#5a5d5e50", "#b8b8b850", "", ""],
            "focusBorder" => ["#007fd4", "#0090f1", "#f38518", "#006bbd"],
            "disabledForeground" => ["#cccccc80", "#61616180", "#a5a5a5", "#7f7f7f"],
            "errorForeground" => ["#f48771", "#a1260d", "#f48771", "#b5200d"],
            "icon.foreground" => ["#c5c5c5", "#424242", "#ffffff", "#292929"],
            "foreground" => ["#cccccc", "#616161", "#ffffff", "#292929"],
            "list.activeSelectionBackground" => ["#04395e", "#0060c0", "", ""],
            "list.activeSelectionForeground" => ["#ffffff", "#ffffff", "", ""],
            "list.highlightForeground" => ["#2aaaff", "#0066bf", "#f38518", "#006bbd"],
            "editorSuggestWidget.focusOutline" => ["", "", "#f38518", "#006bbd"],
            "symbolIcon.classForeground" | "symbolIcon.enumeratorForeground" | "symbolIcon.eventForeground" => {
                ["#ee9d28", "#d67e00", "#ee9d28", "#d67e00"]
            }
            "symbolIcon.constructorForeground" | "symbolIcon.functionForeground" | "symbolIcon.methodForeground" => {
                ["#b180d7", "#652d90", "#b180d7", "#652d90"]
            }
            "symbolIcon.enumeratorMemberForeground"
            | "symbolIcon.fieldForeground"
            | "symbolIcon.interfaceForeground"
            | "symbolIcon.variableForeground" => ["#75beff", "#007acc", "#75beff", "#007acc"],
            _ => return self.problem_color(name),
        };
        read_color(all[self as usize])
    }

    /// The same for what's wrong with the text.
    fn problem_color(self, name: &str) -> Option<[u8; 4]> {
        let all = match name {
            "editorError.foreground" => ["#f14c4c", "#e51400", "#f48771", "#b5200d"],
            "editorError.border" => ["", "", "#e47777cc", "#b5200d"],
            "editorWarning.foreground" => ["#cca700", "#bf8803", "#ffd370", "#895503"],
            "editorWarning.border" => ["", "", "#ffcc00cc", "#ffcc00cc"],
            "editorInfo.foreground" => ["#59a4f9", "#0063d3", "#59a4f9", "#0063d3"],
            "editorInfo.border" => ["", "", "#59a4f9cc", "#292929"],
            "editorHint.foreground" => ["#eeeeeeb3", "#6c6c6c", "", ""],
            "editorHint.border" => ["", "", "#eeeeeecc", "#292929"],
            "editorUnnecessaryCode.border" => ["", "", "#ffffffcc", "#0f4a85"],
            "editorUnnecessaryCode.opacity" => ["#000a", "#0007", "", ""],
            "minimap.errorHighlight" | "editorOverviewRuler.errorForeground" => {
                ["#ff1212b3", "#ff1212b3", "#ff3232", "#b5200d"]
            }
            "editorOverviewRuler.border" => ["#7f7f7f4d", "#7f7f7f4d", "#7f7f7f4d", "#666666"],
            "editorMarkerNavigationWarning.headerBackground" => ["", "", "#0c141f", "#0f4a8533"],
            "peekViewTitleLabel.foreground" => ["#ffffff", "#000000", "#ffffff", "#292929"],
            "peekViewTitleDescription.foreground" => ["#ccccccb3", "#616161", "#ffffff99", "#292929"],
            _ => return None,
        };
        read_color(all[self as usize])
    }
}

/// A color theme, read from VS Code's file.
#[derive(Clone, Debug)]
pub struct Theme {
    name: String,
    base: Base,
    /// What text that no rule is for has.
    plain: Sets,
    rules: Rules,
    /// The editor's own colors: `editor.background`, `editorLineNumber.foreground` and so on.
    colors: HashMap<String, [u8; 4]>,
}

/// How many files a theme may include, one from another.
const MOST_FILES: usize = 16;

impl Theme {
    /// Reads a theme's file, which starts from `base`. One that's built on another asks `read` for it, by the path it has in the file, which is
    /// relative to it: `./dark_vs.json`. When that's `None`, the theme is what it says itself.
    pub fn new(text: &str, base: Base, mut read: impl FnMut(&str) -> Option<String>) -> Result<Theme, String> {
        let mut files = vec![Json::read(text)?];
        while let Some(path) = files.last().and_then(|f| f.text_of("include"))
            && files.len() < MOST_FILES
            && let Some(text) = read(path)
        {
            let path = path.to_owned();
            files.push(Json::read(&text).map_err(|e| format!("{path}: {e}"))?);
        }
        let name = files[0].text_of("name").unwrap_or_default().to_owned();
        let mut colors = HashMap::new();
        let mut all: Vec<(String, Vec<String>, Sets)> = Vec::new();
        for file in files.iter().rev() {
            for (name, value) in file.get("colors").map_or(&[][..], Json::map) {
                match value.text().and_then(read_color) {
                    Some(color) => _ = colors.insert(name.clone(), color),
                    // `null` and `"default"` take a color away.
                    None => _ = colors.remove(name),
                }
            }
            for rule in file
                .get("tokenColors")
                .or_else(|| file.get("settings"))
                .map_or(&[][..], Json::list)
            {
                read_rule(rule, &mut all);
            }
        }
        // Each scope before its kinds, so that they have what it sets; those written later win.
        all.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let mut rules = Rules::default();
        let mut plain = Sets::default();
        for (scope, parents, sets) in &all {
            if scope.is_empty() {
                plain = plain.with(*sets);
                continue;
            }
            rules.add(scope, parents, 0, *sets);
        }
        Ok(Theme {
            name,
            base,
            plain,
            rules,
            colors,
        })
    }

    /// The name it has in its file.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn rename(&mut self, name: &str) {
        name.clone_into(&mut self.name);
    }

    /// The colors it starts from.
    pub fn base(&self) -> Base {
        self.base
    }

    /// One of the editor's own colors by VS Code's name for it, such as `editor.background`: the theme's, or else what
    /// VS Code has for its base.
    pub fn color(&self, name: &str) -> Option<[u8; 4]> {
        let own = || self.colors.get(name).copied();
        match name {
            // Where these aren't given they're others that may be.
            "editorGutter.background" | "editorStickyScroll.background" | "editorStickyScrollGutter.background" => {
                own().or_else(|| self.color("editor.background"))
            }
            "editorStickyScroll.shadow" => own().or_else(|| self.color("scrollbar.shadow")),
            "editor.inactiveSelectionBackground" => {
                own().or_else(|| self.selection(if self.base == Base::DarkContrast { 0.7 } else { 0.5 }))
            }
            "editor.foldBackground" => own().or_else(|| match self.base {
                Base::Dark | Base::Light => self.selection(0.3),
                Base::DarkContrast | Base::LightContrast => None,
            }),
            "editorGutter.foldingControlForeground" => own().or_else(|| self.color("icon.foreground")),
            // VS Code has none for the two with more contrast, which leaves the text's own.
            "editor.foldPlaceholderForeground" => own().or_else(|| match self.base {
                Base::Dark | Base::Light => Some([0x80, 0x80, 0x80, 0xff]),
                Base::DarkContrast | Base::LightContrast => self.color("editor.foreground"),
            }),
            "editor.symbolHighlightBackground" => own().or_else(|| self.color("editor.findMatchHighlightBackground")),
            "editor.symbolHighlightBorder" => own().or_else(|| self.color("editor.findMatchHighlightBorder")),
            "minimap.background" => own().or_else(|| self.color("editor.background")),
            "minimap.selectionHighlight" => own().or_else(|| self.color("editor.selectionBackground")),
            "minimap.findMatchHighlight" => own().or_else(|| match self.base {
                Base::Dark | Base::Light => {
                    let [r, g, b, _] = self.color("editorOverviewRuler.findMatchForeground")?;
                    Some([r, g, b, 204])
                }
                Base::DarkContrast | Base::LightContrast => self.color("editor.findMatchHighlightBorder"),
            }),
            "minimapSlider.background" | "minimapSlider.hoverBackground" | "minimapSlider.activeBackground" => own()
                .or_else(|| {
                    let bar = name.replacen("minimap", "scrollbar", 1);
                    self.color(&bar).map(|[r, g, b, a]| [r, g, b, a.div_ceil(2)])
                }),
            _ => own()
                .or_else(|| self.base.color(name))
                .or_else(|| self.list_color(name))
                .or_else(|| self.derived_problem_color(name)),
        }
    }

    /// A color of the list of suggestions that the theme doesn't give, and VS Code takes from another.
    fn list_color(&self, name: &str) -> Option<[u8; 4]> {
        let contrast = matches!(self.base, Base::DarkContrast | Base::LightContrast);
        let first = |names: &[&str]| names.iter().find_map(|name| self.color(name));
        match name {
            "editorWidget.border" if contrast => self.color("widget.border"),
            "editorWidget.border" => {
                let [r, g, b, a] = self.color("editorWidget.foreground")?;
                Some([r, g, b, (f32::from(a) * 0.2).round() as u8])
            }
            "editorSuggestWidget.background" => self.color("editorWidget.background"),
            "editorSuggestWidget.border" => self.color("editorWidget.border"),
            "editorSuggestWidget.foreground" => self.color("editor.foreground"),
            "editorSuggestWidget.highlightForeground" => self.color("list.highlightForeground"),
            "editorSuggestWidget.selectedBackground" if contrast => self.color("editorSuggestWidget.foreground"),
            "editorSuggestWidget.selectedBackground" => {
                first(&["quickInputList.focusBackground", "list.activeSelectionBackground"])
            }
            "editorSuggestWidget.selectedForeground" | "editorSuggestWidget.selectedIconForeground" if contrast => {
                self.color("editorSuggestWidget.background")
            }
            "editorSuggestWidget.selectedForeground" => {
                first(&["quickInputList.focusForeground", "list.activeSelectionForeground"])
            }
            "editorSuggestWidget.selectedIconForeground" => first(&[
                "quickInputList.focusIconForeground",
                "list.activeSelectionIconForeground",
                "editorSuggestWidget.selectedForeground",
            ]),
            "editorSuggestWidget.focusHighlightForeground" => match self.base {
                _ if self.colors.contains_key("list.focusHighlightForeground") => {
                    self.color("list.focusHighlightForeground")
                }
                Base::DarkContrast | Base::LightContrast => self.color("editorSuggestWidget.selectedForeground"),
                // On VS Code's own blue the usual color couldn't be read.
                Base::Light if !self.colors.contains_key("list.activeSelectionBackground") => {
                    Some([0xbb, 0xe7, 0xff, 0xff])
                }
                Base::Dark | Base::Light => self.color("editorSuggestWidget.highlightForeground"),
            },
            _ if name.starts_with("symbolIcon.") => self.color("foreground"),
            _ => None,
        }
    }

    /// A color of what's wrong with the text that the theme doesn't give, and VS Code takes from another.
    fn derived_problem_color(&self, name: &str) -> Option<[u8; 4]> {
        let contrast = matches!(self.base, Base::DarkContrast | Base::LightContrast);
        let of = |kind: &str| {
            let part = if contrast { "border" } else { "foreground" };
            self.color(&format!("editor{kind}.{part}"))
        };
        match name {
            "minimap.warningHighlight" | "editorOverviewRuler.warningForeground" => of("Warning"),
            "minimap.infoHighlight" | "editorOverviewRuler.infoForeground" => of("Info"),
            "editorMarkerNavigation.background" => self.color("editor.background"),
            "problemsErrorIcon.foreground" => self.color("editorError.foreground"),
            "problemsWarningIcon.foreground" => self.color("editorWarning.foreground"),
            "problemsInfoIcon.foreground" => self.color("editorInfo.foreground"),
            _ => {
                let (kind, part) = name.strip_prefix("editorMarkerNavigation")?.split_once('.')?;
                match (kind, part) {
                    ("Error" | "Warning" | "Info", "background") if contrast => self.color("widget.border"),
                    ("Error" | "Warning" | "Info", "background") => of(kind),
                    ("Error" | "Warning" | "Info", "headerBackground") if !contrast => {
                        let [r, g, b, a] = self.color(&format!("editorMarkerNavigation{kind}.background"))?;
                        Some([r, g, b, (f32::from(a) * 0.1).round() as u8])
                    }
                    _ => None,
                }
            }
        }
    }

    /// The color of what's selected, seen through to this part.
    fn selection(&self, part: f32) -> Option<[u8; 4]> {
        let [r, g, b, a] = self.color("editor.selectionBackground")?;
        Some([r, g, b, (f32::from(a) * part).round() as u8])
    }

    /// Every color it has for a piece of code, each once.
    pub(crate) fn token_colors(&self) -> Vec<[u8; 4]> {
        fn of(rules: &Rules, all: &mut Vec<[u8; 4]>) {
            all.extend(rules.any.color);
            all.extend(rules.within.iter().filter_map(|w| w.sets.color));
            for kind in rules.kinds.values() {
                of(kind, all);
            }
        }
        let mut all = Vec::from_iter(self.plain.color);
        of(&self.rules, &mut all);
        all.sort_unstable();
        all.dedup();
        all
    }

    /// How a piece that `highlighter` found looks.
    pub fn look(&self, highlighter: &Highlighter, scopes: Scopes) -> Look {
        let mut chain = Vec::new();
        let mut at = scopes;
        while let Some((outer, name)) = highlighter.innermost(at) {
            chain.push(name);
            at = outer;
        }
        self.look_of(&chain)
    }

    /// How text in these scopes looks, the most exact first.
    fn look_of(&self, scopes: &[&str]) -> Look {
        let mut sets = self.plain;
        for i in (0..scopes.len()).rev() {
            let rules = self.rules.of(scopes[i]);
            // A rule for more of the scope's own names goes before one that says what's around it.
            let within = rules
                .within
                .iter()
                .filter(|w| w.depth >= rules.depth && is_within(&scopes[i + 1..], &w.parents))
                .max_by(|a, b| more_exact(a, b));
            sets = sets.with(within.map_or(rules.any, |w| w.sets));
        }
        let font = sets.font.unwrap_or(0);
        Look {
            color: sets
                .color
                .or_else(|| self.color("editor.foreground"))
                .unwrap_or([128, 128, 128, 255]),
            bold: font & BOLD != 0,
            italic: font & ITALIC != 0,
            underline: font & UNDERLINE != 0,
            strikethrough: font & STRIKETHROUGH != 0,
        }
    }
}

/// Which of two rules for a scope says more of where it is.
fn more_exact(a: &Within, b: &Within) -> std::cmp::Ordering {
    let names = |w: &Within| {
        let all = w.parents.iter().filter(|p| *p != ">");
        all.map(String::len).collect::<Vec<_>>()
    };
    let (an, bn) = (names(a), names(b));
    let nearest = an.iter().zip(&bn).map(|(a, b)| a.cmp(b)).find(|o| o.is_ne());
    a.depth
        .cmp(&b.depth)
        .then(nearest.unwrap_or_else(|| a.parents.len().cmp(&b.parents.len())))
}

/// Whether `parents` are around a scope, in order, whose outer scopes are `around`, the nearest first.
fn is_within(mut around: &[&str], parents: &[String]) -> bool {
    let mut parents = parents.iter();
    while let Some(mut parent) = parents.next() {
        let right_around = parent == ">";
        if right_around {
            match parents.next() {
                Some(next) => parent = next,
                None => return false,
            }
        }
        let Some(at) = around.iter().position(|scope| is_in(scope, parent)) else {
            return false;
        };
        if right_around && at > 0 {
            return false;
        }
        around = &around[at + 1..];
    }
    true
}

/// Adds a rule of a theme's file: one for each scope it's for.
fn read_rule(rule: &Json, all: &mut Vec<(String, Vec<String>, Sets)>) {
    let Some(settings) = rule.get("settings") else { return };
    let sets = Sets {
        color: settings.text_of("foreground").and_then(read_color),
        font: settings.text_of("fontStyle").map(|style| {
            style.split(' ').fold(0, |font, word| {
                font | match word {
                    "bold" => BOLD,
                    "italic" => ITALIC,
                    "underline" => UNDERLINE,
                    "strikethrough" => STRIKETHROUGH,
                    _ => 0,
                }
            })
        }),
    };
    let scopes: Vec<&str> = match rule.get("scope") {
        Some(Json::Text(text)) => text.trim_matches(',').split(',').collect(),
        Some(Json::List(list)) => list.iter().filter_map(Json::text).collect(),
        _ => vec![""],
    };
    for scope in scopes {
        let mut names: Vec<String> = scope.split_whitespace().map(str::to_owned).collect();
        let scope = names.pop().unwrap_or_default();
        names.reverse();
        all.push((scope, names, sets));
    }
}

/// `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`.
fn read_color(text: &str) -> Option<[u8; 4]> {
    let hex = text.trim().strip_prefix('#')?;
    let digits: Option<Vec<u8>> = hex.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect();
    match *digits? {
        [r, g, b] => Some([r * 17, g * 17, b * 17, 255]),
        [r, g, b, a] => Some([r * 17, g * 17, b * 17, a * 17]),
        [r, s, g, h, b, c] => Some([r * 16 + s, g * 16 + h, b * 16 + c, 255]),
        [r, s, g, h, b, c, a, d] => Some([r * 16 + s, g * 16 + h, b * 16 + c, a * 16 + d]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Base, Theme};

    const BASE: &str = r##"{"name": "base", "colors": {"editor.background": "#102030", "a": "#fff"}, "tokenColors": [
        {"settings": {"foreground": "#111111"}},
        {"scope": "string, comment", "settings": {"foreground": "#222222"}},
        {"scope": ["string.quoted", "text.html string"], "settings": {"fontStyle": "italic"}},
        {"scope": "a > b", "settings": {"foreground": "#444"}}]}"##;

    #[test]
    fn the_most_exact_rule_wins() {
        let t = Theme::new(BASE, Base::Dark, |_| None).unwrap();
        let color = |scopes: &[&str]| t.look_of(scopes).color[0];
        assert_eq!(color(&["source.a"]), 0x11);
        assert_eq!(color(&["string.other", "source.a"]), 0x22);
        // What a kind leaves out is what it's a kind of has.
        let quoted = t.look_of(&["string.quoted.double", "source.a"]);
        assert!(quoted.italic && quoted.color == [0x22, 0x22, 0x22, 255]);
        assert!(t.look_of(&["string", "x", "text.html"]).italic);
        assert!(!t.look_of(&["string", "x"]).italic);
        assert_eq!(color(&["b", "a"]), 0x44);
        assert_eq!(color(&["b", "x", "a"]), 0x11);
        // A piece has what's around it where nothing is said of it.
        assert_eq!(color(&["x", "comment.line"]), 0x22);
    }

    #[test]
    fn a_theme_is_built_on_another() {
        let text = r##"{"name": "t", "include": "./base.json", // on that
            "colors": {"a": null}, "tokenColors": [{"scope": "comment", "settings": {"foreground": "#33333380"}}]}"##;
        let t = Theme::new(text, Base::Light, |path| {
            (path == "./base.json").then(|| BASE.to_owned())
        })
        .unwrap();
        assert_eq!(t.name(), "t");
        assert_eq!(t.color("editor.background"), Some([0x10, 0x20, 0x30, 255]));
        assert_eq!(t.color("a"), None);
        assert_eq!(t.color("editor.foreground"), Some([0x33, 0x33, 0x33, 255]));
        assert_eq!(t.look_of(&["comment"]).color, [0x33, 0x33, 0x33, 0x80]);
        assert_eq!(t.look_of(&["string"]).color, [0x22, 0x22, 0x22, 255]);
    }
}
