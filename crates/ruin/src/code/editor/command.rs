//! What keys do: every command by VS Code's name for it, so that its keybindings can be used as they are.

use super::Editor;
use super::cases::Case;
use super::comments::Commenting;
use super::cursor::{Cursor, SelectBy};
use super::folds::Seen;
use super::matches::Way;
use super::motion::{self, Columns};
use super::text::{Place, Selection};
use super::words::{self, Spaces, Stop};

macro_rules! commands {
    ($($(#[$doc:meta])* $name:ident $id:literal,)*) => {
        /// Something that a key does in the editor. [`named`](Self::named) finds one by VS Code's name for it, which
        /// keybindings have.
        ///
        /// Those that end with `Select` keep what's selected and grow it.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Command {
            $($(#[$doc])* $name,)*
        }

        impl Command {
            /// All of them.
            pub const ALL: &[Command] = &[$(Command::$name,)*];

            /// VS Code's name for it, such as `cursorLeft` or `editor.action.commentLine`.
            pub fn name(self) -> &'static str {
                match self {
                    $(Command::$name => $id,)*
                }
            }
        }
    };
}

commands! {
    CursorLeft "cursorLeft",
    CursorLeftSelect "cursorLeftSelect",
    CursorRight "cursorRight",
    CursorRightSelect "cursorRightSelect",
    CursorUp "cursorUp",
    CursorUpSelect "cursorUpSelect",
    CursorDown "cursorDown",
    CursorDownSelect "cursorDownSelect",
    CursorPageUp "cursorPageUp",
    CursorPageUpSelect "cursorPageUpSelect",
    CursorPageDown "cursorPageDown",
    CursorPageDownSelect "cursorPageDownSelect",
    /// To the start of the line's text or, from there, of the line.
    CursorHome "cursorHome",
    CursorHomeSelect "cursorHomeSelect",
    CursorEnd "cursorEnd",
    CursorEndSelect "cursorEndSelect",
    CursorLineStart "cursorLineStart",
    CursorLineStartSelect "cursorLineStartSelect",
    CursorLineEnd "cursorLineEnd",
    CursorLineEndSelect "cursorLineEndSelect",
    /// To the text's start.
    CursorTop "cursorTop",
    CursorTopSelect "cursorTopSelect",
    CursorBottom "cursorBottom",
    CursorBottomSelect "cursorBottomSelect",
    CursorWordLeft "cursorWordLeft",
    CursorWordLeftSelect "cursorWordLeftSelect",
    CursorWordStartLeft "cursorWordStartLeft",
    CursorWordStartLeftSelect "cursorWordStartLeftSelect",
    CursorWordEndLeft "cursorWordEndLeft",
    CursorWordEndLeftSelect "cursorWordEndLeftSelect",
    /// To the left by a word of letters, as screen readers say them.
    CursorWordAccessibilityLeft "cursorWordAccessibilityLeft",
    CursorWordAccessibilityLeftSelect "cursorWordAccessibilityLeftSelect",
    CursorWordRight "cursorWordRight",
    CursorWordRightSelect "cursorWordRightSelect",
    CursorWordStartRight "cursorWordStartRight",
    CursorWordStartRightSelect "cursorWordStartRightSelect",
    CursorWordEndRight "cursorWordEndRight",
    CursorWordEndRightSelect "cursorWordEndRightSelect",
    CursorWordAccessibilityRight "cursorWordAccessibilityRight",
    CursorWordAccessibilityRightSelect "cursorWordAccessibilityRightSelect",
    /// To the left by a part of a name, such as `Case` in `camelCase`.
    CursorWordPartLeft "cursorWordPartLeft",
    CursorWordPartLeftSelect "cursorWordPartLeftSelect",
    CursorWordPartRight "cursorWordPartRight",
    CursorWordPartRightSelect "cursorWordPartRightSelect",
    /// Selects a box of columns over several lines, or grows it.
    CursorColumnSelectLeft "cursorColumnSelectLeft",
    CursorColumnSelectRight "cursorColumnSelectRight",
    CursorColumnSelectUp "cursorColumnSelectUp",
    CursorColumnSelectPageUp "cursorColumnSelectPageUp",
    CursorColumnSelectDown "cursorColumnSelectDown",
    CursorColumnSelectPageDown "cursorColumnSelectPageDown",
    SelectAll "editor.action.selectAll",
    ExpandLineSelection "expandLineSelection",
    /// Lets go of what's selected, and of every cursor but the main one.
    CancelSelection "cancelSelection",
    RemoveSecondaryCursors "removeSecondaryCursors",
    InsertCursorAbove "editor.action.insertCursorAbove",
    InsertCursorBelow "editor.action.insertCursorBelow",
    InsertCursorAtEndOfEachLineSelected "editor.action.insertCursorAtEndOfEachLineSelected",
    AddCursorsToBottom "editor.action.addCursorsToBottom",
    AddCursorsToTop "editor.action.addCursorsToTop",
    /// Selects the word that the cursor is in and then, each time, the next place that has the same text too.
    AddSelectionToNextFindMatch "editor.action.addSelectionToNextFindMatch",
    AddSelectionToPreviousFindMatch "editor.action.addSelectionToPreviousFindMatch",
    MoveSelectionToNextFindMatch "editor.action.moveSelectionToNextFindMatch",
    MoveSelectionToPreviousFindMatch "editor.action.moveSelectionToPreviousFindMatch",
    /// Selects every place that has the text that's selected, or the word that the cursor is in.
    SelectHighlights "editor.action.selectHighlights",
    /// Opens the find box, which looks for what's selected or the word at the cursor.
    StartFind "actions.find",
    /// Opens it for what's selected, though that's several lines, and leaves the keys where they go.
    StartFindWithSelection "actions.findWithSelection",
    /// Opens it with a field for the replacement.
    StartFindReplace "editor.action.startFindReplaceAction",
    /// Goes to the next match of what the find box looks for, and opens it if it isn't.
    NextMatchFind "editor.action.nextMatchFindAction",
    PreviousMatchFind "editor.action.previousMatchFindAction",
    /// Goes to the next place that has what's selected, or the word at the cursor, which the find box then looks for.
    NextSelectionMatchFind "editor.action.nextSelectionMatchFindAction",
    PreviousSelectionMatchFind "editor.action.previousSelectionMatchFindAction",
    CloseFind "closeFindWidget",
    ToggleFindCaseSensitive "toggleFindCaseSensitive",
    ToggleFindWholeWord "toggleFindWholeWord",
    ToggleFindRegex "toggleFindRegex",
    /// Looks only in what's selected now or, when it does already, everywhere.
    ToggleFindInSelection "toggleFindInSelection",
    TogglePreserveCase "togglePreserveCase",
    SelectAllMatches "editor.action.selectAllMatches",
    /// Replaces the match that's selected and goes to the next one. When none is, it only goes there.
    ReplaceOne "editor.action.replaceOne",
    ReplaceAll "editor.action.replaceAll",
    /// Goes to the other bracket of the pair at the cursor, to the end of the pair it's in or, outside of any, to the next.
    JumpToBracket "editor.action.jumpToBracket",
    /// Selects that pair and what's in it.
    SelectToBracket "editor.action.selectToBracket",
    /// Goes to the next problem, the worst ones first, and shows what it says under its line.
    NextProblem "editor.action.marker.next",
    PreviousProblem "editor.action.marker.prev",
    /// An editor has one file, so that this is the same.
    NextProblemInFiles "editor.action.marker.nextInFiles",
    PreviousProblemInFiles "editor.action.marker.prevInFiles",
    CloseProblem "closeMarkersNavigation",
    /// Goes to where what's at the cursor is defined, when the app says where that is: see [`Answers`](super::Answers).
    RevealDefinition "editor.action.revealDefinition",
    /// Asks for another name for what's at the cursor, when the app can rename it.
    Rename "editor.action.rename",
    AcceptRename "acceptRenameInput",
    CancelRename "cancelRenameInput",
    /// Takes away the message at the cursor, such as that there's no definition.
    LeaveMessage "leaveEditorMessage",
    /// Puts the cursors back where they were before they last moved, and the text stays as it is.
    CursorUndo "cursorUndo",
    CursorRedo "cursorRedo",
    /// Selects what's next around each cursor: a part of a word, the word, what's in brackets, lines, and then all.
    ExpandSelection "editor.action.smartSelect.expand",
    /// Goes back to what was selected before that.
    ShrinkSelection "editor.action.smartSelect.shrink",
    Undo "undo",
    Redo "redo",
    /// Indents what's selected or, with nothing selected, goes to the next tab stop.
    Tab "tab",
    Outdent "outdent",
    DeleteLeft "deleteLeft",
    DeleteRight "deleteRight",
    DeleteWordLeft "deleteWordLeft",
    DeleteWordStartLeft "deleteWordStartLeft",
    DeleteWordEndLeft "deleteWordEndLeft",
    DeleteWordRight "deleteWordRight",
    DeleteWordStartRight "deleteWordStartRight",
    DeleteWordEndRight "deleteWordEndRight",
    /// Deletes the word that the cursor is in.
    DeleteInsideWord "deleteInsideWord",
    DeleteWordPartLeft "deleteWordPartLeft",
    DeleteWordPartRight "deleteWordPartRight",
    /// Deletes to the line's start.
    DeleteAllLeft "deleteAllLeft",
    DeleteAllRight "deleteAllRight",
    /// Breaks the line, and the cursor stays before it.
    LineBreakInsert "lineBreakInsert",
    /// Begins a new line above this one.
    InsertLineBefore "editor.action.insertLineBefore",
    InsertLineAfter "editor.action.insertLineAfter",
    IndentLines "editor.action.indentLines",
    OutdentLines "editor.action.outdentLines",
    CopyLinesUp "editor.action.copyLinesUpAction",
    CopyLinesDown "editor.action.copyLinesDownAction",
    /// Puts in what's selected once more or, with nothing selected, the line.
    DuplicateSelection "editor.action.duplicateSelection",
    MoveLinesUp "editor.action.moveLinesUpAction",
    MoveLinesDown "editor.action.moveLinesDownAction",
    DeleteLines "editor.action.deleteLines",
    JoinLines "editor.action.joinLines",
    /// Puts the lines that are selected in a dictionary's order, or all of them.
    SortLinesAscending "editor.action.sortLinesAscending",
    SortLinesDescending "editor.action.sortLinesDescending",
    /// Keeps the first of the lines that read the same, among those that are selected or all.
    RemoveDuplicateLines "editor.action.removeDuplicateLines",
    ReverseLines "editor.action.reverseLines",
    /// Takes away the spaces and tabs at the ends of all lines.
    TrimTrailingWhitespace "editor.action.trimTrailingWhitespace",
    /// Gives all lines the indentation that the language's rules say, or those that are selected.
    ReindentLines "editor.action.reindentlines",
    ReindentSelectedLines "editor.action.reindentselectedlines",
    /// Writes what's selected in capitals, or the word that the cursor is at.
    TransformToUppercase "editor.action.transformToUppercase",
    TransformToLowercase "editor.action.transformToLowercase",
    TransformToTitlecase "editor.action.transformToTitlecase",
    TransformToSnakecase "editor.action.transformToSnakecase",
    TransformToCamelcase "editor.action.transformToCamelcase",
    TransformToPascalcase "editor.action.transformToPascalcase",
    TransformToKebabcase "editor.action.transformToKebabcase",
    /// Puts the characters on both sides of the cursor in each other's place.
    Transpose "editor.action.transpose",
    /// The same as a Mac does it: at a line's end, the last two.
    TransposeLetters "editor.action.transposeLetters",
    /// Moves what's selected in a line past the character before it, or the one after.
    MoveCaretLeft "editor.action.moveCarretLeftAction",
    MoveCaretRight "editor.action.moveCarretRightAction",
    /// Makes comments of the lines or, when they all are, takes that away.
    CommentLine "editor.action.commentLine",
    AddCommentLine "editor.action.addCommentLine",
    RemoveCommentLine "editor.action.removeCommentLine",
    /// Puts what's selected in a comment that has an end, or takes it out of one.
    BlockComment "editor.action.blockComment",
    /// Takes away the pair of brackets that the cursor is at or in, and leaves what's between them.
    RemoveBrackets "editor.action.removeBrackets",
    /// Folds the innermost lines at the cursor that aren't yet.
    Fold "editor.fold",
    Unfold "editor.unfold",
    ToggleFold "editor.toggleFold",
    /// Folds the lines at the cursor, and those in there that can be folded too.
    FoldRecursively "editor.foldRecursively",
    UnfoldRecursively "editor.unfoldRecursively",
    ToggleFoldRecursively "editor.toggleFoldRecursively",
    FoldAll "editor.foldAll",
    UnfoldAll "editor.unfoldAll",
    /// Folds all but what the cursor is in and what's in there.
    FoldAllExcept "editor.foldAllExcept",
    UnfoldAllExcept "editor.unfoldAllExcept",
    /// Folds what's this deep in others and doesn't have the cursor in it.
    FoldLevel1 "editor.foldLevel1",
    FoldLevel2 "editor.foldLevel2",
    FoldLevel3 "editor.foldLevel3",
    FoldLevel4 "editor.foldLevel4",
    FoldLevel5 "editor.foldLevel5",
    FoldLevel6 "editor.foldLevel6",
    FoldLevel7 "editor.foldLevel7",
    FoldAllBlockComments "editor.foldAllBlockComments",
    /// Folds what the language's own marks are around, such as `#region`.
    FoldAllMarkerRegions "editor.foldAllMarkerRegions",
    UnfoldAllMarkerRegions "editor.unfoldAllMarkerRegions",
    /// Folds the lines that are selected, whatever they are.
    CreateFoldingRangeFromSelection "editor.createFoldingRangeFromSelection",
    /// Forgets those that were made of a selection.
    RemoveManualFoldingRanges "editor.removeManualFoldingRanges",
    GotoParentFold "editor.gotoParentFold",
    GotoPreviousFold "editor.gotoPreviousFold",
    GotoNextFold "editor.gotoNextFold",
    /// To the next place of the snippet that's being filled in.
    NextSnippetPlaceholder "jumpToNextSnippetPlaceholder",
    PreviousSnippetPlaceholder "jumpToPrevSnippetPlaceholder",
    /// Goes through the rest of a snippet to its end.
    AcceptSnippet "acceptSnippet",
    /// Stops filling a snippet in, with one cursor.
    LeaveSnippet "leaveSnippet",
    /// Suggests what could go at the cursor.
    TriggerSuggest "editor.action.triggerSuggest",
    /// Puts the chosen suggestion in the text.
    AcceptSelectedSuggestion "acceptSelectedSuggestion",
    /// Puts the chosen suggestion in the place of the whole word that the cursor is in.
    AcceptAlternativeSelectedSuggestion "acceptAlternativeSelectedSuggestion",
    HideSuggestions "hideSuggestWidget",
    SelectNextSuggestion "selectNextSuggestion",
    SelectPreviousSuggestion "selectPrevSuggestion",
    SelectNextPageSuggestion "selectNextPageSuggestion",
    SelectPreviousPageSuggestion "selectPrevPageSuggestion",
    SelectFirstSuggestion "selectFirstSuggestion",
    SelectLastSuggestion "selectLastSuggestion",
    /// Shows or hides what's known about the chosen suggestion.
    ToggleSuggestionDetails "toggleSuggestionDetails",
}

impl Command {
    /// The one that VS Code calls this, when Ruin has it. Copying, cutting and pasting aren't among them, as they need a
    /// clipboard: [`Editor::copy`].
    pub fn named(name: &str) -> Option<Command> {
        let same = match name {
            "lineInsertBefore" => "editor.action.insertLineBefore",
            "lineInsertAfter" => "editor.action.insertLineAfter",
            "editor.action.goToDeclaration" => "editor.action.revealDefinition",
            "editor.action.smartSelect.grow" => "editor.action.smartSelect.expand",
            "editor.action.changeAll" => "editor.action.selectHighlights",
            name => name,
        };
        Command::ALL.iter().copied().find(|command| command.name() == same)
    }

    /// Whether it's for changing the text: one that can only be read does nothing for it.
    pub fn edits(self) -> bool {
        use Command as C;
        matches!(
            self,
            C::Undo
                | C::Redo
                | C::Tab
                | C::Outdent
                | C::OutdentLines
                | C::IndentLines
                | C::DeleteLeft
                | C::DeleteRight
                | C::DeleteWordLeft
                | C::DeleteWordStartLeft
                | C::DeleteWordEndLeft
                | C::DeleteWordRight
                | C::DeleteWordStartRight
                | C::DeleteWordEndRight
                | C::DeleteInsideWord
                | C::DeleteWordPartLeft
                | C::DeleteWordPartRight
                | C::DeleteAllLeft
                | C::DeleteAllRight
                | C::LineBreakInsert
                | C::InsertLineBefore
                | C::InsertLineAfter
                | C::CopyLinesUp
                | C::CopyLinesDown
                | C::DuplicateSelection
                | C::MoveLinesUp
                | C::MoveLinesDown
                | C::DeleteLines
                | C::JoinLines
                | C::SortLinesAscending
                | C::SortLinesDescending
                | C::RemoveDuplicateLines
                | C::ReverseLines
                | C::TrimTrailingWhitespace
                | C::ReindentLines
                | C::ReindentSelectedLines
                | C::TransformToUppercase
                | C::TransformToLowercase
                | C::TransformToTitlecase
                | C::TransformToSnakecase
                | C::TransformToCamelcase
                | C::TransformToPascalcase
                | C::TransformToKebabcase
                | C::Transpose
                | C::TransposeLetters
                | C::MoveCaretLeft
                | C::MoveCaretRight
                | C::CommentLine
                | C::AddCommentLine
                | C::RemoveCommentLine
                | C::BlockComment
                | C::RemoveBrackets
                | C::ReplaceOne
                | C::ReplaceAll
                | C::Rename
                | C::AcceptRename
                | C::TriggerSuggest
                | C::AcceptSelectedSuggestion
                | C::AcceptAlternativeSelectedSuggestion
                | C::NextSnippetPlaceholder
                | C::PreviousSnippetPlaceholder
                | C::AcceptSnippet
        )
    }
}

/// Where a pointer is pressed or dragged to, and how.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Press {
    /// The place in the text that's nearest.
    pub place: Place,
    /// The column that the pointer is over, which goes on past the end of a line.
    pub column: usize,
    pub by: SelectBy,
    /// It's being dragged, or Shift is down: what's selected grows to there.
    pub grows: bool,
    /// Alt is down: the other cursors stay.
    pub adds: bool,
    /// It selects a box of columns, as with Shift and Alt down or the middle button.
    pub columns: bool,
}

impl Editor {
    /// Does what a key does.
    pub fn run(&mut self, command: Command) {
        self.check_suggestions();
        if self.run_in_list(command) {
            return;
        }
        let before = self.selections();
        let was = (self.version, before.clone());
        let spreads = matches!(
            command,
            Command::AddCursorsToTop | Command::AddCursorsToBottom | Command::InsertCursorAtEndOfEachLineSelected
        );
        let steps = self.select(command);
        if steps || self.select_words(command) {
            if !spreads {
                self.moved_from(&before);
            }
        } else if !self.select_found(command) && !self.fold(command) {
            self.change(command);
            self.settle();
        }
        self.suggest_after_command(command, was, steps && !spreads);
    }

    /// Tells the find box that someone put the cursor elsewhere, when they did.
    fn moved_from(&mut self, before: &[Selection]) {
        if self.selections() != before {
            self.finder.moved(self.cursors[0].caret);
        }
    }

    /// Does one that only moves and selects, if it's that.
    fn select(&mut self, command: Command) -> bool {
        use Command as C;
        let page = self.page as isize;
        match command {
            C::CursorLeft => self.go_sideways(false),
            C::CursorLeftSelect => self.go_in_sight(true, motion::left),
            C::CursorRight => self.go_sideways(true),
            C::CursorRightSelect => self.go_in_sight(true, motion::right),
            C::CursorUp => self.go_vertically(false, -1),
            C::CursorUpSelect => self.go_vertically(true, -1),
            C::CursorDown => self.go_vertically(false, 1),
            C::CursorDownSelect => self.go_vertically(true, 1),
            C::CursorPageUp => self.go_vertically(false, -page),
            C::CursorPageUpSelect => self.go_vertically(true, -page),
            C::CursorPageDown => self.go_vertically(false, page),
            C::CursorPageDownSelect => self.go_vertically(true, page),
            C::CursorHome | C::CursorHomeSelect => self.go_in_sight(command == C::CursorHomeSelect, motion::home),
            C::CursorEnd | C::CursorEndSelect => {
                self.go_in_sight(command == C::CursorEndSelect, |seen, from| seen.text.end_of(from.line));
            }
            C::CursorLineEnd | C::CursorLineEndSelect => {
                self.go(command == C::CursorLineEndSelect, |text, from| text.end_of(from.line));
            }
            C::CursorLineStart | C::CursorLineStartSelect => {
                self.go(command == C::CursorLineStartSelect, |_, from| Place::new(from.line, 0));
            }
            C::CursorTop | C::CursorTopSelect => self.go(command == C::CursorTopSelect, |_, _| Place::default()),
            C::CursorBottom | C::CursorBottomSelect => {
                self.go(command == C::CursorBottomSelect, |text, _| text.end());
            }
            C::CursorColumnSelectLeft => self.grow_columns(|columns, _| columns.to = columns.to.saturating_sub(1)),
            C::CursorColumnSelectRight => {
                self.grow_columns(|columns, widest| columns.to = (columns.to + 1).min(widest.max(columns.to)));
            }
            C::CursorColumnSelectUp => self.grow_columns_by_lines(-1),
            C::CursorColumnSelectPageUp => self.grow_columns_by_lines(-page),
            C::CursorColumnSelectDown => self.grow_columns_by_lines(1),
            C::CursorColumnSelectPageDown => self.grow_columns_by_lines(page),
            C::SelectAll => {
                let all = Selection::new(Place::default(), self.text.end());
                self.move_cursors(vec![Cursor::new(all)]);
            }
            C::ExpandLineSelection => {
                let grown = self
                    .cursors
                    .iter()
                    .map(|cursor| motion::expanded_to_lines(&self.text, cursor))
                    .collect();
                self.move_cursors(grown);
            }
            C::CancelSelection if !self.cursors[0].selection().is_empty() => {
                self.move_cursors(vec![Cursor::new(Selection::at(self.cursors[0].caret))]);
            }
            // With nothing selected, the first cursor stays as it is, with the column it goes back to.
            C::CancelSelection | C::RemoveSecondaryCursors => self.move_cursors(vec![self.cursors[0].clone()]),
            C::InsertCursorAbove => self.copy_cursors(-1),
            C::InsertCursorBelow => self.copy_cursors(1),
            C::InsertCursorAtEndOfEachLineSelected => {
                self.stop();
                self.put_cursors_at_ends();
            }
            C::AddCursorsToBottom | C::AddCursorsToTop => self.add_cursors_to_edge(command == C::AddCursorsToBottom),
            _ => return false,
        }
        true
    }

    /// Does one that looks for something and selects it, if it's that.
    fn select_found(&mut self, command: Command) -> bool {
        use Command as C;
        match command {
            C::AddSelectionToNextFindMatch => self.select_match(Way::Next, true),
            C::AddSelectionToPreviousFindMatch => self.select_match(Way::Previous, true),
            C::MoveSelectionToNextFindMatch => self.select_match(Way::Next, false),
            C::MoveSelectionToPreviousFindMatch => self.select_match(Way::Previous, false),
            C::SelectHighlights => self.select_matches(),
            C::JumpToBracket => self.jump_to_bracket(),
            C::SelectToBracket => self.select_to_bracket(),
            C::RemoveBrackets => self.remove_brackets(),
            C::StartFind => self.start_find(true),
            C::StartFindWithSelection => self.find_with_selection(),
            C::StartFindReplace => self.start_replace(true),
            C::NextMatchFind | C::PreviousMatchFind => self.find_next(command == C::PreviousMatchFind),
            C::NextSelectionMatchFind | C::PreviousSelectionMatchFind => {
                self.find_next_selected(command == C::PreviousSelectionMatchFind);
            }
            C::CloseFind => self.close_find(),
            C::NextProblem | C::NextProblemInFiles => self.go_to_problem(false),
            C::PreviousProblem | C::PreviousProblemInFiles => self.go_to_problem(true),
            C::CloseProblem => self.close_problem(),
            C::RevealDefinition => self.go_to_definition(),
            C::Rename => self.start_rename(),
            C::AcceptRename => self.accept_rename(),
            C::CancelRename => self.stop_renaming(),
            C::LeaveMessage => self.close_notice(),
            C::CursorUndo | C::CursorRedo => self.go_back_or_on(command == C::CursorUndo),
            C::ExpandSelection | C::ShrinkSelection => self.grow_selection(command == C::ShrinkSelection),
            C::ToggleFindCaseSensitive => self.toggle_find(|find| find.match_case = !find.match_case),
            C::ToggleFindWholeWord => self.toggle_find(|find| find.whole_words = !find.whole_words),
            C::ToggleFindRegex => self.toggle_find(|find| find.regex = !find.regex),
            C::TogglePreserveCase => self.toggle_find(|find| find.keep_case = !find.keep_case),
            C::ToggleFindInSelection => self.toggle_find_within(),
            C::SelectAllMatches => self.select_every_match(),
            C::LeaveSnippet => self.leave_snippet(),
            _ => return false,
        }
        true
    }

    fn select_words(&mut self, command: Command) -> bool {
        use Command as C;
        let several = self.cursors.len() > 1;
        let (left, stop) = match command {
            C::CursorWordLeft | C::CursorWordLeftSelect => (true, Stop::StartFast),
            C::CursorWordStartLeft | C::CursorWordStartLeftSelect => (true, Stop::Start),
            C::CursorWordEndLeft | C::CursorWordEndLeftSelect => (true, Stop::End),
            C::CursorWordAccessibilityLeft | C::CursorWordAccessibilityLeftSelect => (true, Stop::Spoken),
            C::CursorWordRight | C::CursorWordRightSelect => (false, Stop::End),
            C::CursorWordStartRight | C::CursorWordStartRightSelect => (false, Stop::Start),
            C::CursorWordEndRight | C::CursorWordEndRightSelect => (false, Stop::End),
            C::CursorWordAccessibilityRight | C::CursorWordAccessibilityRightSelect => (false, Stop::Spoken),
            C::CursorWordPartLeft | C::CursorWordPartLeftSelect => {
                self.go_by_word(command, |text, from| words::part_left(text, from, several));
                return true;
            }
            C::CursorWordPartRight | C::CursorWordPartRightSelect => {
                self.go_by_word(command, words::part_right);
                return true;
            }
            _ => return false,
        };
        if left {
            self.go_by_word(command, |text, from| words::left(text, from, stop, several));
        } else {
            self.go_by_word(command, |text, from| words::right(text, from, stop));
        }
        true
    }

    /// Does one that changes the text.
    fn change(&mut self, command: Command) {
        use Command as C;
        debug_assert!(command.edits(), "{command:?} isn't among those that edit");
        match command {
            C::Undo => _ = self.undo(),
            C::Redo => _ = self.redo(),
            C::Tab => self.tab(),
            C::Outdent | C::OutdentLines => self.indent(true),
            C::IndentLines => self.indent(false),
            C::DeleteLeft => self.delete_left(),
            C::DeleteRight => self.delete_right(),
            C::DeleteWordLeft => self.delete_word_left(Stop::Start, Spaces::Alone),
            C::DeleteWordStartLeft => self.delete_word_left(Stop::Start, Spaces::WithWord),
            C::DeleteWordEndLeft => self.delete_word_left(Stop::End, Spaces::WithWord),
            C::DeleteWordRight => self.delete_word_right(Stop::End, Spaces::Alone),
            C::DeleteWordStartRight => self.delete_word_right(Stop::Start, Spaces::WithWord),
            C::DeleteWordEndRight => self.delete_word_right(Stop::End, Spaces::WithWord),
            C::DeleteInsideWord => self.delete_word(),
            C::DeleteWordPartLeft => self.delete_part_left(),
            C::DeleteWordPartRight => self.delete_part_right(),
            C::DeleteAllLeft => self.delete_to_start(),
            C::DeleteAllRight => self.delete_to_end(),
            C::LineBreakInsert => self.break_line(),
            C::InsertLineBefore => self.insert_line(false),
            C::InsertLineAfter => self.insert_line(true),
            C::CopyLinesUp => self.copy_lines(false),
            C::CopyLinesDown => self.copy_lines(true),
            C::DuplicateSelection => self.duplicate(),
            C::MoveLinesUp => self.move_lines(false),
            C::MoveLinesDown => self.move_lines(true),
            C::DeleteLines => self.delete_lines(),
            C::JoinLines => self.join_lines(),
            C::CommentLine => self.comment_lines(Commenting::Toggle),
            C::AddCommentLine => self.comment_lines(Commenting::Add),
            C::RemoveCommentLine => self.comment_lines(Commenting::Remove),
            C::BlockComment => self.comment_selections(),
            C::ReplaceOne => self.replace_one(),
            C::ReplaceAll => self.replace_every(),
            C::NextSnippetPlaceholder if self.snippet_goes().0 => self.go_in_snippet(true),
            C::PreviousSnippetPlaceholder if self.snippet_goes().1 => self.go_in_snippet(false),
            C::NextSnippetPlaceholder | C::PreviousSnippetPlaceholder => {}
            C::AcceptSnippet => self.finish_snippet(),
            _ => self.change_lines_or_case(command),
        }
    }

    fn change_lines_or_case(&mut self, command: Command) {
        use Command as C;
        match command {
            C::SortLinesAscending => self.sort_lines(false),
            C::SortLinesDescending => self.sort_lines(true),
            C::RemoveDuplicateLines => self.remove_duplicate_lines(),
            C::ReverseLines => self.reverse_lines(),
            C::TrimTrailingWhitespace => self.trim_trailing_whitespace(),
            C::ReindentLines => self.reindent(false),
            C::ReindentSelectedLines => self.reindent(true),
            C::TransformToUppercase => self.change_case(Case::Upper),
            C::TransformToLowercase => self.change_case(Case::Lower),
            C::TransformToTitlecase => self.change_case(Case::Title),
            C::TransformToSnakecase => self.change_case(Case::Snake),
            C::TransformToCamelcase => self.change_case(Case::Camel),
            C::TransformToPascalcase => self.change_case(Case::Pascal),
            C::TransformToKebabcase => self.change_case(Case::Kebab),
            C::Transpose => self.transpose(),
            C::TransposeLetters => self.transpose_letters(),
            C::MoveCaretLeft => self.move_caret(true),
            C::MoveCaretRight => self.move_caret(false),
            moves => debug_assert!(false, "{moves:?} is done by `select`"),
        }
    }

    /// Moves every cursor from where it is.
    fn go(&mut self, selecting: bool, to: impl Fn(&super::Text, Place) -> Place) {
        let gone = self
            .cursors
            .iter()
            .map(|c| c.moved(selecting, to(&self.text, c.caret), 0))
            .collect();
        self.move_cursors(gone);
    }

    /// The same for what goes by the lines in sight.
    fn go_in_sight(&mut self, selecting: bool, to: impl Fn(Seen<'_>, Place) -> Place) {
        let seen = self.folds.seen(&self.text);
        let gone = self.cursors.iter().map(|c| c.in_sight(seen));
        let gone = gone.map(|c| c.moved(selecting, to(seen, c.caret), 0)).collect();
        self.move_cursors(gone);
    }

    fn go_by_word(&mut self, command: Command, to: impl Fn(&super::Text, Place) -> Place) {
        if command.name().ends_with("Select") {
            // What was selected by words or lines grows from its start now.
            let gone = self.cursors.iter().map(|cursor| {
                let anchor = cursor.selection().anchor;
                Cursor::new(Selection::new(anchor, to(&self.text, cursor.caret)))
            });
            let gone = gone.collect();
            self.move_cursors(gone);
        } else {
            self.go(false, to);
        }
    }

    /// Moves by a character or, when something is selected, to that side of it.
    fn go_sideways(&mut self, right: bool) {
        let seen = self.folds.seen(&self.text);
        let gone = self.cursors.iter().map(|cursor| {
            let cursor = cursor.in_sight(seen);
            let selection = cursor.selection();
            let to = match right {
                _ if selection.is_empty() && right => motion::right(seen, cursor.caret),
                _ if selection.is_empty() => motion::left(seen, cursor.caret),
                true => selection.end(),
                false => selection.start(),
            };
            cursor.moved(false, to, 0)
        });
        let gone = gone.collect();
        self.move_cursors(gone);
    }

    fn go_vertically(&mut self, selecting: bool, lines: isize) {
        let (seen, tab) = (self.folds.seen(&self.text), self.tabs.width);
        let gone = self
            .cursors
            .iter()
            .map(|c| motion::up_or_down(seen, tab, &c.in_sight(seen), selecting, lines))
            .collect();
        self.move_cursors(gone);
    }

    /// Adds a copy of each cursor, as many lines down.
    fn copy_cursors(&mut self, lines: isize) {
        // By every line, and what's folded there opens.
        let all = Seen::all(&self.text);
        let copied = |c: &Cursor| [c.clone(), motion::copied(all, self.tabs.width, c, lines)];
        let all = self.cursors.iter().flat_map(copied).collect();
        self.move_cursors(all);
    }

    fn put_cursors_at_ends(&mut self) {
        let mut ends = Vec::new();
        for selection in self.selections().into_iter().filter(|s| !s.is_empty()) {
            let end = selection.end();
            ends.extend((selection.start().line..end.line).map(|line| self.text.end_of(line)));
            if end.at > 0 {
                ends.push(end);
            }
        }
        if !ends.is_empty() {
            self.move_cursors(ends.into_iter().map(|end| Cursor::new(Selection::at(end))).collect());
        }
    }

    /// Has the main cursor's columns on every line from its own to the first or last.
    fn add_cursors_to_edge(&mut self, down: bool) {
        let selection = self.cursors[0].selection();
        let start = selection.start();
        let (from, to) = (self.text.units(start), self.text.units(selection.end()));
        let on = |line| {
            Cursor::new(Selection::new(
                self.text.at_units(line, from),
                self.text.at_units(line, to),
            ))
        };
        let all = if down {
            (start.line..self.text.line_count()).map(on).collect()
        } else {
            (0..=start.line).rev().map(on).collect()
        };
        self.move_cursors(all);
    }

    /// Changes the box that's selected, given the widest of its lines.
    fn grow_columns(&mut self, grow: impl FnOnce(&mut Columns, usize)) {
        let (seen, tab) = (self.folds.seen(&self.text), self.tabs.width);
        let cursor = || self.cursors[0].in_sight(seen);
        let mut columns = self.columns.unwrap_or_else(|| Columns::of(seen, tab, &cursor()));
        let widest = columns.widest(seen, tab);
        grow(&mut columns, widest);
        self.select_columns(columns);
    }

    fn grow_columns_by_lines(&mut self, lines: isize) {
        let (seen, tab) = (self.folds.seen(&self.text), self.tabs.width);
        let cursor = || self.cursors[0].in_sight(seen);
        let mut columns = self.columns.unwrap_or_else(|| Columns::of(seen, tab, &cursor()));
        let row = seen.row(columns.line).saturating_add_signed(lines);
        columns.line = seen.line_at(row.min(seen.rows() - 1));
        self.select_columns(columns);
    }

    fn select_columns(&mut self, columns: Columns) {
        self.move_cursors(columns.cursors(self.folds.seen(&self.text), self.tabs.width));
        self.columns = Some(columns);
    }

    /// Does what a pointer does that's pressed or dragged.
    pub fn press(&mut self, press: Press) {
        let before = self.selections();
        self.press_at(press);
        self.moved_from(&before);
    }

    fn press_at(&mut self, press: Press) {
        let place = self.text.nearest(press.place);
        if press.columns {
            let from = match self.columns {
                _ if !press.grows => Columns {
                    from_line: place.line,
                    from: press.column,
                    line: 0,
                    to: 0,
                },
                Some(columns) => columns,
                None => {
                    let seen = self.folds.seen(&self.text);
                    Columns::of(seen, self.tabs.width, &self.cursors[0].in_sight(seen))
                }
            };
            return self.select_columns(Columns {
                line: place.line,
                to: press.column,
                ..from
            });
        }
        if !press.adds {
            return self.move_cursors(vec![self.pressed(&self.cursors[0], press.grows, press.by, place)]);
        }
        let mut cursors = self.cursors.clone();
        let last = &mut cursors[self.last];
        if press.grows || press.by == SelectBy::Word {
            // The second click of a double one comes after the first, which has made the cursor.
            let grows = if press.by == SelectBy::Word {
                !last.selection().is_empty()
            } else {
                true
            };
            *last = self.pressed(last, grows, press.by, place);
        } else {
            let new = self.pressed(last, false, press.by, place);
            let at = new.caret;
            let under = cursors
                .iter()
                .position(|c| c.selection().start() <= at && at <= c.selection().end());
            match under {
                // Pressing a cursor once more takes it away.
                Some(under) if cursors.len() > 1 => _ = cursors.remove(under),
                _ => cursors.push(new),
            }
        }
        self.move_cursors(cursors);
    }

    fn pressed(&self, cursor: &Cursor, grows: bool, by: SelectBy, place: Place) -> Cursor {
        // A drag goes on by what it began with.
        let by = if grows && by == SelectBy::Character {
            cursor.unit
        } else {
            by
        };
        match by {
            SelectBy::Character => cursor.moved(grows, place, 0),
            SelectBy::Word => words::select(&self.text, cursor, grows, place),
            SelectBy::Line => motion::whole_line(self.folds.seen(&self.text), cursor, grows, place),
        }
    }
}
