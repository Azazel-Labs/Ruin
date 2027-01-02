//! A color theme as a style sheet: the editor's own colors are custom properties with the names VS Code gives them, and
//! each color a theme has for code is a class.

use super::*;
use crate::code::{Base, Highlighter, Look, Scopes, Theme};
use crate::document::data_address;
use crate::hash::FastMap;

/// The colors the editor's own sheet has a use for.
const COLORS: &[&str] = &[
    "editor.foreground",
    "editor.background",
    "editor.lineHighlightBackground",
    "editor.lineHighlightBorder",
    "editor.selectionBackground",
    "editor.inactiveSelectionBackground",
    "editorCursor.foreground",
    "editorGutter.background",
    "editorGutter.foldingControlForeground",
    "editor.foldBackground",
    "editor.foldPlaceholderForeground",
    "editorLineNumber.foreground",
    "editorLineNumber.activeForeground",
    "editorStickyScroll.background",
    "editorStickyScroll.border",
    "editorStickyScroll.shadow",
    "editorStickyScrollGutter.background",
    "editorStickyScrollHover.background",
    "scrollbar.shadow",
    "minimap.background",
    "minimap.foregroundOpacity",
    "minimap.selectionHighlight",
    "minimap.findMatchHighlight",
    "minimapSlider.background",
    "minimapSlider.hoverBackground",
    "minimapSlider.activeBackground",
    "editor.findMatchBackground",
    "editor.findMatchBorder",
    "editor.findMatchHighlightBackground",
    "editor.findMatchHighlightBorder",
    "editor.findRangeHighlightBackground",
    "editor.snippetTabstopHighlightBackground",
    "editor.snippetTabstopHighlightBorder",
    "editor.snippetFinalTabstopHighlightBackground",
    "editor.snippetFinalTabstopHighlightBorder",
    "editorBracketMatch.background",
    "editorBracketMatch.border",
    "editorWidget.background",
    "editorWidget.foreground",
    "widget.border",
    "widget.shadow",
    "input.background",
    "input.foreground",
    "input.border",
    "input.placeholderForeground",
    "inputOption.activeBackground",
    "inputOption.activeForeground",
    "inputOption.activeBorder",
    "inputValidation.errorBorder",
    "toolbar.hoverBackground",
    "focusBorder",
    "disabledForeground",
    "errorForeground",
    "icon.foreground",
    "editorWidget.border",
    "editorSuggestWidget.background",
    "editorSuggestWidget.border",
    "editorSuggestWidget.foreground",
    "editorSuggestWidget.focusOutline",
    "editorSuggestWidget.highlightForeground",
    "editorSuggestWidget.focusHighlightForeground",
    "editorSuggestWidget.selectedBackground",
    "editorSuggestWidget.selectedForeground",
    "editorSuggestWidget.selectedIconForeground",
    "symbolIcon.methodForeground",
    "symbolIcon.functionForeground",
    "symbolIcon.constructorForeground",
    "symbolIcon.fieldForeground",
    "symbolIcon.variableForeground",
    "symbolIcon.classForeground",
    "symbolIcon.structForeground",
    "symbolIcon.interfaceForeground",
    "symbolIcon.moduleForeground",
    "symbolIcon.propertyForeground",
    "symbolIcon.eventForeground",
    "symbolIcon.operatorForeground",
    "symbolIcon.unitForeground",
    "symbolIcon.valueForeground",
    "symbolIcon.constantForeground",
    "symbolIcon.enumeratorForeground",
    "symbolIcon.enumeratorMemberForeground",
    "symbolIcon.keywordForeground",
    "symbolIcon.textForeground",
    "symbolIcon.colorForeground",
    "symbolIcon.fileForeground",
    "symbolIcon.referenceForeground",
    "symbolIcon.folderForeground",
    "symbolIcon.typeParameterForeground",
    "symbolIcon.snippetForeground",
    "editorError.foreground",
    "editorError.background",
    "editorError.border",
    "editorWarning.foreground",
    "editorWarning.background",
    "editorWarning.border",
    "editorInfo.foreground",
    "editorInfo.background",
    "editorInfo.border",
    "editorHint.foreground",
    "editorHint.border",
    "editorUnnecessaryCode.border",
    "minimap.errorHighlight",
    "minimap.warningHighlight",
    "minimap.infoHighlight",
    "editorOverviewRuler.border",
    "editorOverviewRuler.errorForeground",
    "editorOverviewRuler.warningForeground",
    "editorOverviewRuler.infoForeground",
    "editorOverviewRuler.findMatchForeground",
    "editorMarkerNavigation.background",
    "editorMarkerNavigationError.background",
    "editorMarkerNavigationError.headerBackground",
    "editorMarkerNavigationWarning.background",
    "editorMarkerNavigationWarning.headerBackground",
    "editorMarkerNavigationInfo.background",
    "editorMarkerNavigationInfo.headerBackground",
    "problemsErrorIcon.foreground",
    "problemsWarningIcon.foreground",
    "problemsInfoIcon.foreground",
    "peekViewTitleLabel.foreground",
    "peekViewTitleDescription.foreground",
    "editorLink.activeForeground",
    "editor.symbolHighlightBackground",
    "editor.symbolHighlightBorder",
    "inputValidation.infoBorder",
];

/// What goes under a problem, over and over along it: how large a piece is, and its shapes. A hint has three dots, once.
const WAVE: (&str, &str) = (
    "width='6' height='3' viewBox='0 0 6 3'",
    "%3Cpath d='M5.5 0L2.5 3H1.1L4.1 0ZM4 0L6 2V0.6L5.4 0ZM0 2L1 3H2.4L0 0.6Z'/%3E",
);
const DOTS: (&str, &str) = (
    "width='12' height='3' viewBox='0 0 12 3'",
    "%3Ccircle cx='1' cy='1' r='1'/%3E%3Ccircle cx='5' cy='1' r='1'/%3E%3Ccircle cx='9' cy='1' r='1'/%3E",
);

/// The kinds of problem, and what's drawn under each.
const KINDS: [(&str, (&str, &str)); 4] = [("Error", WAVE), ("Warning", WAVE), ("Info", WAVE), ("Hint", DOTS)];

/// The color of each without a theme, seen on light and dark alike.
const PLAIN: [[u8; 4]; 4] = [
    [0xe5, 0x14, 0, 255],
    [0xbf, 0x88, 3, 255],
    [0x1a, 0x85, 0xff, 255],
    [0x80, 0x80, 0x80, 255],
];

/// How the pieces of one editor's text look. Each has a number, and 0 is as the editor's own color has it.
pub(super) struct Looks {
    all: Vec<(Look, String)>,
    /// The number each of the highlighter's kinds of pieces has.
    known: FastMap<Scopes, u16>,
}

impl Default for Looks {
    fn default() -> Looks {
        Looks {
            all: vec![(Look::default(), String::new())],
            known: FastMap::default(),
        }
    }
}

impl Looks {
    /// The number of how a piece looks.
    pub(super) fn of(&mut self, theme: &Theme, highlighter: &Highlighter, scopes: Scopes) -> u16 {
        if let Some(&known) = self.known.get(&scopes) {
            return known;
        }
        let mut look = theme.look(highlighter, scopes);
        let plain = theme.color("editor.foreground") == Some(look.color);
        if plain {
            look.color = Look::default().color;
        }
        let number = match self.all.iter().position(|(l, _)| *l == look) {
            Some(number) => number,
            None => {
                let mut class = String::new();
                if !plain {
                    class += &color_class(look.color);
                }
                for (on, name) in [
                    (look.bold, " b"),
                    (look.italic, " i"),
                    (look.underline, " u"),
                    (look.strikethrough, " s"),
                ] {
                    if on {
                        class += name;
                    }
                }
                self.all.push((look, class.trim_start().to_owned()));
                self.all.len() - 1
            }
        };
        // A theme has far fewer than that.
        let number = u16::try_from(number).unwrap_or(0);
        self.known.insert(scopes, number);
        number
    }

    /// Its color, when it isn't the editor's own.
    pub(super) fn color(&self, number: u16) -> Option<[u8; 4]> {
        let (look, _) = self.all.get(usize::from(number))?;
        (look.color != Look::default().color).then_some(look.color)
    }

    /// The classes for it.
    pub(super) fn class(&self, number: u16) -> &str {
        self.all.get(usize::from(number)).map_or("", |(_, class)| class)
    }
}

fn color_class([r, g, b, a]: [u8; 4]) -> String {
    format!("c{r:02x}{g:02x}{b:02x}{a:02x}")
}

impl Document {
    /// Adds a theme's style sheet, when the page doesn't have it.
    pub(super) fn style_code_theme(&mut self, theme: &Theme) {
        let mut pictures = Vec::new();
        let css = sheet(theme, &mut pictures);
        match self.code.themes.iter_mut().find(|(name, _)| name == theme.name()) {
            Some((_, had)) if *had == css => return,
            // Another of the same name was read since.
            Some((_, had)) => had.clone_from(&css),
            None => self.code.themes.push((theme.name().to_owned(), css.clone())),
        }
        self.add_code_sheet(&format!("code-editor theme {}", theme.name()), &css, &pictures);
    }

    /// Adds the style sheet with what's under problems in an editor that has no theme, the first time.
    pub(super) fn style_code_problems(&mut self) {
        if std::mem::replace(&mut self.code.styled, true) {
            return;
        }
        let mut css = String::from("code-editor {");
        let mut pictures = Vec::new();
        write_pictures(&mut css, PLAIN.map(Some), &mut pictures);
        self.add_code_sheet("code-editor problems", &(css + " }"), &pictures);
    }

    /// A page's host loads the pictures that the page names. The editor's own are loaded here, so that they're there on
    /// every host.
    fn add_code_sheet(&mut self, name: &str, css: &str, pictures: &[String]) {
        self.set_stylesheet_with_origin(name, css, Origin::UserAgent);
        for address in pictures {
            if let Some(Ok(bytes)) = data_address(address) {
                let loaded = self.load_image(address, &bytes);
                debug_assert!(loaded.is_ok(), "{address}");
            }
        }
    }
}

/// Writes what's under each of [`KINDS`] of problem, and adds the addresses of the pictures to `pictures`. A picture has its
/// colors in it, so each theme has its own.
fn write_pictures(css: &mut String, colors: [Option<[u8; 4]>; 4], pictures: &mut Vec<String>) {
    for ((kind, (size, shape)), color) in KINDS.into_iter().zip(colors) {
        let kind = kind.to_lowercase();
        let Some([r, g, b, a]) = color else {
            let _ = write!(css, " --ruin-code-{kind}: none;");
            continue;
        };
        let see = f32::from(a) / 255.0;
        let address = format!(
            "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' {size} fill='%23{r:02x}{g:02x}{b:02x}' \
             fill-opacity='{see:.3}'%3E{shape}%3C/svg%3E"
        );
        let _ = write!(css, " --ruin-code-{kind}: url(\"{address}\");");
        pictures.push(address);
    }
}

fn sheet(theme: &Theme, pictures: &mut Vec<String>) -> String {
    let mut css = String::from("code-editor[theme=\"");
    for c in theme.name().chars() {
        if matches!(c, '"' | '\\') {
            css.push('\\');
        }
        css.push(c);
    }
    let scheme = match theme.base() {
        Base::Dark | Base::DarkContrast => "dark",
        Base::Light | Base::LightContrast => "light",
    };
    let _ = write!(css, "\"] {{ color-scheme: {scheme};");
    let hex = |[r, g, b, a]: [u8; 4]| format!("#{r:02x}{g:02x}{b:02x}{a:02x}");
    for name in COLORS {
        let color = theme.color(name).map_or_else(|| "transparent".to_owned(), hex);
        let _ = write!(css, " --vscode-{}: {color};", name.replace('.', "-"));
    }
    let colors = KINDS.map(|(kind, _)| theme.color(&format!("editor{kind}.foreground")));
    write_pictures(&mut css, colors, pictures);
    for (kind, _) in KINDS {
        let border = theme.color(&format!("editor{kind}.border")).map(hex);
        let border = border.map_or_else(|| "none".to_owned(), |color| format!("4px double {color}"));
        let _ = write!(css, " --ruin-code-{}-border: {border};", kind.to_lowercase());
    }
    let seen = theme
        .color("editorUnnecessaryCode.opacity")
        .map_or(1.0, |c| f32::from(c[3]) / 255.0);
    let _ = write!(css, " --ruin-code-faded: {seen:.3};");
    css += " }\n";
    for color in theme.token_colors() {
        let _ = writeln!(
            css,
            "ruin-code-piece.{} {{ color: {} }}",
            color_class(color),
            hex(color)
        );
    }
    css
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A color with no default is clear in a theme that doesn't have it, which nobody sees until they miss it.
    #[test]
    fn every_color_has_a_default_or_has_none_in_vs_code() {
        let theme = Theme::new("{}", Base::Dark, |_| None).unwrap();
        let none: Vec<&str> = COLORS
            .iter()
            .copied()
            .filter(|name| theme.color(name).is_none())
            .collect();
        let in_vs_code = [
            "editor.lineHighlightBackground",
            "editorStickyScroll.border",
            "editor.findMatchBorder",
            "editor.findMatchHighlightBorder",
            "editor.snippetTabstopHighlightBorder",
            "editor.snippetFinalTabstopHighlightBackground",
            "widget.border",
            "input.border",
            "editorSuggestWidget.focusOutline",
            "editorError.background",
            "editorError.border",
            "editorWarning.background",
            "editorWarning.border",
            "editorInfo.background",
            "editorInfo.border",
            "editorHint.border",
            "editorUnnecessaryCode.border",
            "editor.symbolHighlightBorder",
        ];
        assert_eq!(none, in_vs_code);
    }
}
