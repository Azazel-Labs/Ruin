//! VS Code's own keys.

use super::{Binding, act, read_keys};

/// A command and its keys: on every system, where `mod` is Ctrl, or Command on a Mac, then those that only Windows, Linux and
/// Macs have. `Keys` has the condition for some.
type Keys = (&'static str, &'static str, [&'static str; 3]);

/// Some may be meant for another command when their condition isn't so: a later one goes before.
pub(super) const WHEN: &[(&str, &str)] = &[
    ("tab", "!editorReadonly && !editorTabMovesFocus"),
    ("outdent", "!editorReadonly && !editorTabMovesFocus"),
    ("cancelSelection", "editorHasSelection"),
    ("removeSecondaryCursors", "editorHasMultipleSelections"),
];

const NONE: [&str; 3] = [""; 3];

#[rustfmt::skip]
const KEYS: &[Keys] = &[
    ("cursorLeft", "left", ["", "", "ctrl+b"]),
    ("cursorLeftSelect", "shift+left", ["", "", "ctrl+shift+b"]),
    ("cursorRight", "right", ["", "", "ctrl+f"]),
    ("cursorRightSelect", "shift+right", ["", "", "ctrl+shift+f"]),
    ("cursorUp", "up", ["", "", "ctrl+p"]),
    ("cursorUpSelect", "shift+up", ["ctrl+shift+up", "", "ctrl+shift+p"]),
    ("cursorDown", "down", ["", "", "ctrl+n"]),
    ("cursorDownSelect", "shift+down", ["ctrl+shift+down", "", "ctrl+shift+n"]),
    ("cursorPageUp", "pageup", NONE),
    ("cursorPageUpSelect", "shift+pageup", NONE),
    ("cursorPageDown", "pagedown", ["", "", "ctrl+v"]),
    ("cursorPageDownSelect", "shift+pagedown", NONE),
    ("cursorHome", "home", ["", "", "cmd+left"]),
    ("cursorHomeSelect", "shift+home", ["", "", "cmd+shift+left"]),
    ("cursorEnd", "end", ["", "", "cmd+right"]),
    ("cursorEndSelect", "shift+end", ["", "", "cmd+shift+right"]),
    ("cursorLineStart", "", ["", "", "ctrl+a"]),
    ("cursorLineStartSelect", "", ["", "", "ctrl+shift+a"]),
    ("cursorLineEnd", "", ["", "", "ctrl+e"]),
    ("cursorLineEndSelect", "", ["", "", "ctrl+shift+e"]),
    ("cursorTop", "", ["ctrl+home", "ctrl+home", "cmd+up"]),
    ("cursorTopSelect", "", ["ctrl+shift+home", "ctrl+shift+home", "cmd+shift+up"]),
    ("cursorBottom", "", ["ctrl+end", "ctrl+end", "cmd+down"]),
    ("cursorBottomSelect", "", ["ctrl+shift+end", "ctrl+shift+end", "cmd+shift+down"]),
    ("cursorWordLeft", "", ["ctrl+left", "ctrl+left", "alt+left"]),
    ("cursorWordLeftSelect", "", ["ctrl+shift+left", "ctrl+shift+left", "alt+shift+left"]),
    ("cursorWordEndRight", "", ["ctrl+right", "ctrl+right", "alt+right"]),
    ("cursorWordEndRightSelect", "", ["ctrl+shift+right", "ctrl+shift+right", "alt+shift+right"]),
    ("cursorWordPartLeft", "", ["", "", "ctrl+alt+left"]),
    ("cursorWordPartLeftSelect", "", ["", "", "ctrl+alt+shift+left"]),
    ("cursorWordPartRight", "", ["", "", "ctrl+alt+right"]),
    ("cursorWordPartRightSelect", "", ["", "", "ctrl+alt+shift+right"]),
    ("cursorColumnSelectLeft", "", ["ctrl+alt+shift+left", "", "cmd+alt+shift+left"]),
    ("cursorColumnSelectRight", "", ["ctrl+alt+shift+right", "", "cmd+alt+shift+right"]),
    ("cursorColumnSelectUp", "", ["ctrl+alt+shift+up", "", "cmd+alt+shift+up"]),
    ("cursorColumnSelectPageUp", "", ["ctrl+alt+shift+pageup", "", "cmd+alt+shift+pageup"]),
    ("cursorColumnSelectDown", "", ["ctrl+alt+shift+down", "", "cmd+alt+shift+down"]),
    ("cursorColumnSelectPageDown", "", ["ctrl+alt+shift+pagedown", "", "cmd+alt+shift+pagedown"]),
    ("editor.action.selectAll", "mod+a", NONE),
    ("expandLineSelection", "mod+l", NONE),
    ("cancelSelection", "escape or shift+escape", NONE),
    ("removeSecondaryCursors", "escape or shift+escape", NONE),
    ("editor.action.insertCursorAbove", "", ["ctrl+alt+up", "alt+shift+up or ctrl+shift+up", "cmd+alt+up"]),
    ("editor.action.insertCursorBelow", "", ["ctrl+alt+down", "alt+shift+down or ctrl+shift+down", "cmd+alt+down"]),
    ("editor.action.insertCursorAtEndOfEachLineSelected", "alt+shift+i", NONE),
    ("editor.action.addSelectionToNextFindMatch", "mod+d", NONE),
    ("editor.action.moveSelectionToNextFindMatch", "mod+k mod+d", NONE),
    ("editor.action.selectHighlights", "mod+shift+l or mod+f2", NONE),
    ("editor.action.jumpToBracket", "mod+shift+\\", NONE),
    ("editor.fold", "", ["ctrl+shift+[", "ctrl+shift+[", "cmd+alt+["]),
    ("editor.unfold", "", ["ctrl+shift+]", "ctrl+shift+]", "cmd+alt+]"]),
    ("editor.toggleFold", "mod+k mod+l", NONE),
    ("editor.toggleFoldRecursively", "mod+k mod+shift+l", NONE),
    ("editor.foldRecursively", "mod+k mod+[", NONE),
    ("editor.unfoldRecursively", "mod+k mod+]", NONE),
    ("editor.foldAll", "mod+k mod+0", NONE),
    ("editor.unfoldAll", "mod+k mod+j", NONE),
    ("editor.foldLevel1", "mod+k mod+1", NONE),
    ("editor.foldLevel2", "mod+k mod+2", NONE),
    ("editor.foldLevel3", "mod+k mod+3", NONE),
    ("editor.foldLevel4", "mod+k mod+4", NONE),
    ("editor.foldLevel5", "mod+k mod+5", NONE),
    ("editor.foldLevel6", "mod+k mod+6", NONE),
    ("editor.foldLevel7", "mod+k mod+7", NONE),
    ("editor.foldAllExcept", "mod+k mod+-", NONE),
    ("editor.unfoldAllExcept", "mod+k mod+=", NONE),
    ("editor.foldAllBlockComments", "mod+k mod+/", NONE),
    ("editor.foldAllMarkerRegions", "mod+k mod+8", NONE),
    ("editor.unfoldAllMarkerRegions", "mod+k mod+9", NONE),
    ("editor.createFoldingRangeFromSelection", "mod+k mod+,", NONE),
    ("editor.removeManualFoldingRanges", "mod+k mod+.", NONE),
    ("undo", "mod+z", NONE),
    ("redo", "mod+shift+z", ["ctrl+y", "ctrl+y", ""]),
    ("tab", "tab", NONE),
    ("outdent", "shift+tab", NONE),
    ("deleteLeft", "backspace or shift+backspace", ["", "", "ctrl+h or ctrl+backspace"]),
    ("deleteRight", "delete", ["", "", "ctrl+d or ctrl+delete"]),
    ("deleteWordLeft", "", ["ctrl+backspace", "ctrl+backspace", "alt+backspace"]),
    ("deleteWordRight", "", ["ctrl+delete", "ctrl+delete", "alt+delete"]),
    ("deleteWordPartLeft", "", ["", "", "ctrl+alt+backspace"]),
    ("deleteWordPartRight", "", ["", "", "ctrl+alt+delete"]),
    ("deleteAllLeft", "", ["", "", "cmd+backspace"]),
    ("deleteAllRight", "", ["", "", "ctrl+k or cmd+delete"]),
    ("lineBreakInsert", "", ["", "", "ctrl+o"]),
    ("editor.action.insertLineBefore", "mod+shift+enter", NONE),
    ("editor.action.insertLineAfter", "mod+enter", NONE),
    ("editor.action.indentLines", "mod+]", NONE),
    ("editor.action.outdentLines", "mod+[", NONE),
    ("editor.action.copyLinesUpAction", "", ["alt+shift+up", "ctrl+alt+shift+up", "alt+shift+up"]),
    ("editor.action.copyLinesDownAction", "", ["alt+shift+down", "ctrl+alt+shift+down", "alt+shift+down"]),
    ("editor.action.moveLinesUpAction", "alt+up", NONE),
    ("editor.action.moveLinesDownAction", "alt+down", NONE),
    ("editor.action.deleteLines", "mod+shift+k", NONE),
    ("editor.action.joinLines", "", ["", "", "ctrl+j"]),
    ("editor.action.trimTrailingWhitespace", "mod+k mod+x", NONE),
    ("editor.action.transposeLetters", "", ["", "", "ctrl+t"]),
    ("cursorUndo", "mod+u", NONE),
    (
        "editor.action.smartSelect.expand",
        "",
        ["alt+shift+right", "alt+shift+right", "ctrl+cmd+shift+right or ctrl+shift+right"],
    ),
    (
        "editor.action.smartSelect.shrink",
        "",
        ["alt+shift+left", "alt+shift+left", "ctrl+cmd+shift+left or ctrl+shift+left"],
    ),
    ("editor.action.commentLine", "mod+/", NONE),
    ("editor.action.addCommentLine", "mod+k mod+c", NONE),
    ("editor.action.removeCommentLine", "mod+k mod+u", NONE),
    ("editor.action.blockComment", "", ["alt+shift+a", "ctrl+shift+a", "alt+shift+a"]),
    ("editor.action.removeBrackets", "mod+alt+backspace", NONE),
    ("editor.action.clipboardCopyAction", "mod+c", ["ctrl+insert", "ctrl+insert", ""]),
    ("editor.action.clipboardCutAction", "mod+x", ["shift+delete", "shift+delete", ""]),
    ("editor.action.clipboardPasteAction", "mod+v", ["shift+insert", "shift+insert", ""]),
    ("scrollLineUp", "", ["ctrl+up", "ctrl+up", "ctrl+pageup"]),
    ("scrollLineDown", "", ["ctrl+down", "ctrl+down", "ctrl+pagedown"]),
    ("scrollPageUp", "", ["alt+pageup", "alt+pageup", "cmd+pageup"]),
    ("scrollPageDown", "", ["alt+pagedown", "alt+pagedown", "cmd+pagedown"]),
    ("editor.action.toggleTabFocusMode", "", ["ctrl+m", "ctrl+m", "ctrl+shift+m"]),
];

/// The bindings of a system: 0 is Windows, 1 is Linux and 2 is a Mac.
pub(super) fn bindings(system: usize) -> Vec<Binding> {
    let held = if system == 2 { "cmd" } else { "ctrl" };
    let mut all = Vec::with_capacity(KEYS.len() * 2);
    let usual = KEYS.iter().map(|&(command, every, own)| {
        let when = WHEN.iter().find(|w| w.0 == command).map_or("", |w| w.1);
        (command, when, every, own)
    });
    let over = SNIPPET
        .iter()
        .chain(FIND)
        .chain(PROBLEMS)
        .chain(HOVER)
        .chain(GO)
        .chain(SUGGEST)
        .copied();
    for (command, when, every, own) in usual.chain(over) {
        for keys in [every, own[system]].into_iter().flat_map(|keys| keys.split(" or ")) {
            // A test has read each of them on each system, so none is left out.
            if let (Some(act), Ok(keys)) = (act(command), read_keys(&keys.replace("mod", held))) {
                all.push(Binding {
                    keys,
                    act,
                    when: when.into(),
                });
            }
        }
    }
    all
}

/// The find box's keys: what each is for, when, on every system, and on each. They're tried before the others, as closing it
/// comes before taking back a selection.
type FindKeys = (&'static str, &'static str, &'static str, [&'static str; 3]);

/// The same for a snippet that's being filled in: Tab goes to its next place before it indents.
#[rustfmt::skip]
const SNIPPET: &[FindKeys] = &[
    ("jumpToNextSnippetPlaceholder", "editorTextFocus && hasNextTabstop && inSnippetMode", "tab", NONE),
    ("jumpToPrevSnippetPlaceholder", "editorTextFocus && hasPrevTabstop && inSnippetMode", "shift+tab", NONE),
    ("leaveSnippet", "editorTextFocus && inSnippetMode", "escape or shift+escape", NONE),
];

const SHOWN: &str = "findWidgetVisible";
const IN_TEXT: &str = "editorTextFocus";
const IN_FIND: &str = "findInputFocussed";
const IN_REPLACE: &str = "replaceInputFocussed";

#[rustfmt::skip]
const FIND: &[FindKeys] = &[
    ("actions.find", "", "mod+f", NONE),
    ("actions.findWithSelection", "", "", ["", "", "cmd+e"]),
    ("editor.action.startFindReplaceAction", "", "", ["ctrl+h", "ctrl+h", "alt+cmd+f"]),
    ("editor.action.nextMatchFindAction", "", "f3", ["", "", "cmd+g"]),
    ("editor.action.previousMatchFindAction", "", "shift+f3", ["", "", "shift+cmd+g"]),
    ("editor.action.nextMatchFindAction", IN_FIND, "enter", NONE),
    ("editor.action.previousMatchFindAction", IN_FIND, "shift+enter", NONE),
    ("editor.action.nextSelectionMatchFindAction", IN_TEXT, "mod+f3", NONE),
    ("editor.action.previousSelectionMatchFindAction", IN_TEXT, "mod+shift+f3", NONE),
    ("closeFindWidget", SHOWN, "escape or shift+escape", NONE),
    ("toggleFindCaseSensitive", "", "", ["alt+c", "alt+c", "alt+cmd+c"]),
    ("toggleFindWholeWord", "", "", ["alt+w", "alt+w", "alt+cmd+w"]),
    ("toggleFindRegex", "", "", ["alt+r", "alt+r", "alt+cmd+r"]),
    ("toggleFindInSelection", "", "", ["alt+l", "alt+l", "alt+cmd+l"]),
    ("togglePreserveCase", "", "", ["alt+p", "alt+p", "alt+cmd+p"]),
    ("editor.action.replaceOne", SHOWN, "mod+shift+1", NONE),
    ("editor.action.replaceOne", IN_REPLACE, "enter", NONE),
    ("editor.action.replaceAll", SHOWN, "mod+alt+enter", NONE),
    ("editor.action.replaceAll", IN_REPLACE, "", ["", "", "cmd+enter"]),
    ("editor.action.selectAllMatches", SHOWN, "alt+enter", NONE),
];

/// The keys that go through what's wrong with the text. Escape closes the box that says it before it closes the find box.
#[rustfmt::skip]
const PROBLEMS: &[FindKeys] = &[
    ("editor.action.marker.next", "editorFocus", "alt+f8", NONE),
    ("editor.action.marker.prev", "editorFocus", "shift+alt+f8", NONE),
    ("editor.action.marker.nextInFiles", "editorFocus", "f8", NONE),
    ("editor.action.marker.prevInFiles", "editorFocus", "shift+f8", NONE),
    ("closeMarkersNavigation", "editorFocus && markersNavigationVisible", "escape or shift+escape", NONE),
];

/// The keys of the box that says what something is. Escape has it go away wherever it is.
#[rustfmt::skip]
const HOVER: &[FindKeys] = &[
    ("editor.action.showHover", IN_TEXT, "mod+k mod+i", NONE),
    ("editor.action.scrollUpHover", "editorHoverFocused", "up", NONE),
    ("editor.action.scrollDownHover", "editorHoverFocused", "down", NONE),
    ("editor.action.scrollLeftHover", "editorHoverFocused", "left", NONE),
    ("editor.action.scrollRightHover", "editorHoverFocused", "right", NONE),
    ("editor.action.pageUpHover", "editorHoverFocused", "pageup or alt+up", NONE),
    ("editor.action.pageDownHover", "editorHoverFocused", "pagedown or alt+down", NONE),
    ("editor.action.goToTopHover", "editorHoverFocused", "home or mod+up", NONE),
    ("editor.action.goToBottomHover", "editorHoverFocused", "end or mod+down", NONE),
    ("editor.action.hideHover", "editorHoverFocused", "escape", NONE),
];

/// The keys that go to what's defined and give it another name, and those of the field for that and of the message at the cursor.
#[rustfmt::skip]
const GO: &[FindKeys] = &[
    ("editor.action.revealDefinition", "editorHasDefinitionProvider && editorTextFocus", "f12", NONE),
    ("editor.action.rename", "editorHasRenameProvider && editorTextFocus && !editorReadonly", "f2", NONE),
    ("acceptRenameInput", "editorFocus && renameInputVisible", "enter", NONE),
    ("cancelRenameInput", "editorFocus && renameInputVisible", "escape or shift+escape", NONE),
    ("leaveEditorMessage", "editorFocus && messageVisible", "escape", NONE),
];

const LISTED: &str = "editorTextFocus && suggestWidgetVisible && suggestWidgetHasFocusedSuggestion";
const SEVERAL: &str = "editorTextFocus && suggestWidgetVisible && suggestWidgetMultipleSuggestions";

/// The keys of the list of suggestions, which come before all the others while it's open.
#[rustfmt::skip]
const SUGGEST: &[FindKeys] = &[
    ("editor.action.triggerSuggest", IN_TEXT, "mod+i", ["ctrl+space", "ctrl+space", "ctrl+space or alt+escape"]),
    ("toggleSuggestionDetails", LISTED, "mod+i", ["ctrl+space", "ctrl+space", "ctrl+space"]),
    ("acceptSelectedSuggestion", LISTED, "tab", NONE),
    ("acceptSelectedSuggestion", "editorTextFocus && suggestWidgetVisible && suggestWidgetHasFocusedSuggestion && \
        acceptSuggestionOnEnter && suggestionMakesTextEdit", "enter", NONE),
    ("acceptAlternativeSelectedSuggestion", LISTED, "shift+enter or shift+tab", NONE),
    ("hideSuggestWidget", "editorTextFocus && suggestWidgetVisible", "escape or shift+escape", NONE),
    ("selectNextSuggestion", SEVERAL, "down or mod+down", ["", "", "ctrl+n"]),
    ("selectPrevSuggestion", SEVERAL, "up or mod+up", ["", "", "ctrl+p"]),
    ("selectNextPageSuggestion", SEVERAL, "pagedown or mod+pagedown", NONE),
    ("selectPrevPageSuggestion", SEVERAL, "pageup or mod+pageup", NONE),
    // The words that a snippet's place is one of are a list too.
    ("jumpToPrevSnippetPlaceholder", "editorTextFocus && hasPrevTabstop && inSnippetChoice", "shift+tab", NONE),
];

/// Each key as it's written, for the test that reads them all.
#[cfg(test)]
pub(super) fn written() -> impl Iterator<Item = (&'static str, &'static str)> {
    let find = FIND
        .iter()
        .chain(SNIPPET)
        .chain(PROBLEMS)
        .chain(HOVER)
        .chain(GO)
        .chain(SUGGEST)
        .map(|&(command, _, every, own)| (command, every, own));
    KEYS.iter().copied().chain(find).flat_map(|(command, every, own)| {
        let all = [every, own[0], own[1], own[2]];
        (all.into_iter().flat_map(|keys| keys.split(" or ")))
            .filter(|k| !k.is_empty())
            .map(move |k| (command, k))
    })
}
