//! A color theme as a style sheet: the editor's own colors are custom properties with the names VS Code gives them, and
//! each color a theme has for code is a class.

use super::*;
use crate::code::{Base, Highlighter, Look, Scopes, Theme};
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
        let css = sheet(theme);
        match self.code.themes.iter_mut().find(|(name, _)| name == theme.name()) {
            Some((_, had)) if *had == css => return,
            // Another of the same name was read since.
            Some((_, had)) => had.clone_from(&css),
            None => self.code.themes.push((theme.name().to_owned(), css.clone())),
        }
        let name = format!("code-editor theme {}", theme.name());
        self.set_stylesheet_with_origin(&name, &css, Origin::UserAgent);
    }
}

fn sheet(theme: &Theme) -> String {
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
