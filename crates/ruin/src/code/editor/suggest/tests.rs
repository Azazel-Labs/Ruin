//! Most are VS Code's own, from `suggestModel.test.ts`, `suggestController.test.ts` and `snippetsService.test.ts`.

use super::*;
use crate::code::{Answers, Extensions, SuggestionKind};

const CSS_WORDS: &str = r"(#?-?\d*\.\d\w*%?)|(::?[\w-]*(?=[^,{;]*[,{]))|(([@#.!])?[\w\-?]+%?|[@#!.])";

/// An editor whose app suggests, and nothing else does. Places are as VS Code has them, from 1.
fn open(text: &str, column: usize) -> Editor {
    let mut e = Editor::new(text);
    e.set_suggesting(Suggesting {
        app: true,
        words: false,
        snippets: false,
        characters: ".".into(),
        ..Default::default()
    });
    e.set_selections([Selection::at(Place::new(0, column - 1))]);
    e
}

fn item(label: &str) -> Suggestion {
    Suggestion::new(label, SuggestionKind::Property)
}

/// One that replaces so much before the cursor.
fn over(label: &str, before: usize, e: &Editor) -> Suggestion {
    let to = e.cursors[0].caret;
    Suggestion {
        range: Some(Place::new(to.line, to.at - before)..to),
        ..item(label)
    }
}

/// The app answers, and says what it was asked for.
fn answer(e: &mut Editor, all: impl IntoIterator<Item = Suggestion>, given: Suggested) -> SuggestReason {
    let wanted = e.suggestions_wanted().expect("it asks");
    assert_eq!(wanted.place, e.cursors[0].caret);
    assert!(e.suggest(wanted.id, all, given).changed());
    wanted.reason
}

fn labels(e: &Editor) -> Vec<String> {
    (0..e.suggestion_count())
        .map(|row| e.suggestion(row).unwrap().label.clone())
        .collect()
}

fn is_closed(e: &Editor) -> bool {
    !e.is_suggesting() && e.suggestions_wanted().is_none() && e.offer().is_none()
}

fn text(e: &Editor) -> String {
    e.text().to_string()
}

#[test]
fn says_when_theres_nothing_if_it_was_asked_for() {
    let mut e = open("foo", 1);
    e.ask(Ask::new(true, SuggestReason::Typing));
    answer(&mut e, [], Suggested::All);
    assert!(is_closed(&e));

    e.run(Command::TriggerSuggest);
    assert_eq!(e.suggestions_message(), Some(Message::Loading));
    assert_eq!(answer(&mut e, [], Suggested::All), SuggestReason::Command);
    assert_eq!(e.suggestions_message(), Some(Message::Nothing));
    assert!(!e.suggestions_are_frozen());
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "foo");
}

#[test]
fn comes_as_a_word_is_typed() {
    let mut e = open("abc def", 4);
    e.type_text("d");
    assert_eq!(answer(&mut e, [item("abcd")], Suggested::All), SuggestReason::Typing);
    assert_eq!(labels(&e), ["abcd"]);
    // An answer to what isn't asked any more is for nothing.
    assert!(!e.suggest(1, [item("abcde")], Suggested::All).changed());

    // What was there stays till there's an answer.
    e.run(Command::DeleteLeft);
    assert_eq!(labels(&e), ["abcd"]);
    assert_eq!(answer(&mut e, [item("abcd")], Suggested::All), SuggestReason::Typing);
    assert_eq!(labels(&e), ["abcd"]);

    // Not in a word, for a number, or when it isn't to.
    for (text, column, typed) in [("abcdef", 4, "x"), ("", 1, "1"), ("", 1, " "), ("", 1, "0x1f")] {
        let mut e = open(text, column);
        e.type_text(typed);
        assert!(is_closed(&e), "{text} {typed}");
    }
    let mut e = open("", 1);
    let settings = Suggesting {
        as_typed: false,
        ..e.suggesting().clone()
    };
    assert!(e.set_suggesting(settings).changed());
    e.type_text("d");
    assert!(is_closed(&e));

    let mut e = Editor::new("d");
    e.set_suggesting(open("", 1).suggesting().clone());
    e.set_selections([Selection::new(Place::new(0, 0), Place::new(0, 1))]);
    e.type_text("e");
    assert_eq!(answer(&mut e, [item("ee")], Suggested::All), SuggestReason::Typing);
}

#[test]
fn not_in_comments_and_strings() {
    let mut e = Editor::new("\"a\" ");
    e.set_language(&crate::code::editor::colors::tests::plain_language(), "plain");
    e.set_suggesting(open("", 1).suggesting().clone());
    for (at, comes) in [(2, false), (5, true)] {
        e.set_selections([Selection::at(Place::new(0, at))]);
        e.type_text("b");
        assert_eq!(e.suggestions_wanted().is_some(), comes, "{at}");
    }
}

#[test]
fn goes_on_after_a_space() {
    let mut e = open("", 1);
    e.ask(Ask::new(true, SuggestReason::Typing));
    answer(&mut e, [item("My Table")], Suggested::All);
    for typed in ["My", " "] {
        e.type_text(typed);
        assert_eq!(labels(&e), ["My Table"]);
    }
}

#[test]
fn asks_again_at_a_character() {
    let mut e = open("", 1);
    e.type_text("foo");
    let foo = over("foo.bar", 3, &e);
    answer(&mut e, [foo], Suggested::All);
    assert_eq!(labels(&e), ["foo.bar"]);
    e.type_text(".");
    // The old list is there till the new one is.
    assert_eq!(labels(&e), ["foo.bar"]);
    let all = [over("foo.bar", 4, &e), item("boom")];
    assert_eq!(answer(&mut e, all, Suggested::All), SuggestReason::Character('.'));
    assert_eq!(labels(&e), ["foo.bar", "boom"]);

    let mut e = open("", 1);
    e.type_text("foo.");
    assert_eq!(answer(&mut e, [], Suggested::All), SuggestReason::Character('.'));
}

#[test]
fn closes_when_nothing_fits_and_theres_no_word() {
    for typed in ["+", " "] {
        let mut e = open("fo", 3);
        e.run(Command::TriggerSuggest);
        answer(&mut e, [item("foo")], Suggested::All);
        assert_eq!(labels(&e), ["foo"]);
        e.type_text(typed);
        assert!(is_closed(&e), "{typed}");
    }

    for (label, stays) in [("foo", false), ("foo;", true)] {
        let mut e = open("foo", 4);
        e.run(Command::TriggerSuggest);
        let foo = over(label, 3, &e);
        answer(&mut e, [foo], Suggested::Part);
        e.type_text(";");
        assert_eq!(!is_closed(&e), stays, "{label}");
        assert!(e.suggestions_wanted().is_none());
    }
}

#[test]
fn stays_as_it_was_when_a_word_no_longer_fits() {
    let mut e = open("fo", 3);
    e.run(Command::TriggerSuggest);
    answer(&mut e, [item("foo")], Suggested::All);
    e.type_text("x");
    assert_eq!(labels(&e), ["foo"]);
    assert!(e.suggestions_are_frozen());
    e.run(Command::DeleteLeft);
    assert!(!e.suggestions_are_frozen());

    // One that came by itself goes.
    let mut e = open("", 1);
    e.type_text("f");
    answer(&mut e, [item("foo")], Suggested::All);
    e.type_text("x");
    assert!(e.suggestion_count() == 0 && e.suggestions_wanted().is_some());
}

#[test]
fn asks_again_for_what_was_left_out() {
    let mut e = open("", 1);
    e.type_text("c");
    answer(&mut e, [item("CompleteNot")], Suggested::Part);
    e.type_text("o");
    assert_eq!(labels(&e), ["CompleteNot"]);
    assert_eq!(
        answer(&mut e, [item("Complete")], Suggested::All),
        SuggestReason::Incomplete
    );
    assert_eq!(labels(&e), ["Complete"]);
    e.type_text("m");
    assert!(e.suggestions_wanted().is_none());
}

#[test]
fn a_new_word_asks_those_who_had_nothing() {
    let mut e = open("", 1);
    let settings = Suggesting {
        words: true,
        ..e.suggesting().clone()
    };
    e.set_suggesting(settings);
    e.set_text("\naaa");
    e.type_text("Z");
    let z = over("Z aaa", 1, &e);
    answer(&mut e, [z], Suggested::All);
    assert_eq!(labels(&e), ["Z aaa"]);
    e.type_text(" a");
    // The app's are kept, so it isn't asked.
    assert!(e.suggestions_wanted().is_none());
    assert_eq!(labels(&e), ["Z aaa"]);
}

#[test]
fn what_it_doesnt_follow_closes_it() {
    let list = || {
        let mut e = open("fo bar", 3);
        e.run(Command::TriggerSuggest);
        answer(&mut e, [item("foo")], Suggested::All);
        assert_eq!(e.suggestion_count(), 1);
        e
    };
    use Command as C;
    for command in [
        C::Undo,
        C::DeleteRight,
        C::CursorDown,
        C::CursorHome,
        C::SelectAll,
        C::HideSuggestions,
        C::DeleteWordLeft,
    ] {
        let mut e = list();
        if command == C::Undo {
            e.type_text("o");
            assert_eq!(e.suggestion_count(), 1);
        }
        e.run(command);
        let stays = matches!(command, C::CursorDown | C::DeleteRight);
        assert_eq!(is_closed(&e), !stays, "{command:?}");
    }
    let mut e = list();
    e.edit([Edit::new(Place::new(0, 3)..Place::new(0, 3), "x")]);
    assert!(is_closed(&e));
    let mut e = list();
    e.set_selections([Selection::at(Place::new(0, 1))]);
    assert!(is_closed(&e));
    let mut e = list();
    assert!(e.close_suggestions().changed());
    assert!(is_closed(&e) && !e.close_suggestions().changed());
}

#[test]
fn goes_through_the_list() {
    let mut e = open("", 1);
    e.run(Command::TriggerSuggest);
    let all = (0..30).map(|i| item(&format!("a{i:02}")));
    answer(&mut e, all, Suggested::All);
    let mut go = |command| {
        e.run(command);
        e.chosen_row().unwrap()
    };
    use Command as C;
    assert_eq!(go(C::SelectPreviousSuggestion), 29);
    assert_eq!(go(C::SelectNextSuggestion), 0);
    assert_eq!(go(C::SelectNextPageSuggestion), PAGE);
    assert_eq!(go(C::SelectLastSuggestion), 29);
    assert_eq!(go(C::SelectNextPageSuggestion), 29);
    assert_eq!(go(C::SelectPreviousPageSuggestion), 29 - PAGE);
    assert_eq!(go(C::SelectFirstSuggestion), 0);
    assert_eq!(go(C::SelectPreviousPageSuggestion), 0);
    assert!(e.choose_suggestion(7).changed());
    assert!(!e.choose_suggestion(7).changed() && !e.choose_suggestion(30).changed());
    assert_eq!(e.chosen_suggestion().unwrap().label, "a07");
    e.run(C::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "a07");
}

#[test]
fn takes_the_chosen_one() {
    // What fits all of it is before what was chosen.
    let mut e = open("filte", 6);
    e.run(Command::TriggerSuggest);
    answer(&mut e, ["filter", "filterBankSize"].map(item), Suggested::All);
    e.type_text("r");
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "filter");

    let mut e = open("f", 2);
    e.run(Command::TriggerSuggest);
    answer(&mut e, ["false", "float", "for", "foreach"].map(item), Suggested::All);
    assert_eq!(labels(&e), ["false", "float", "for", "foreach"]);
    e.type_text("o");
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "for");
    e.run(Command::Undo);
    assert_eq!(text(&e), "fo");

    // The rest of the word stays, or goes too.
    for (command, expected) in [
        (Command::AcceptSelectedSuggestion, "foobar x"),
        (Command::AcceptAlternativeSelectedSuggestion, "foo x"),
    ] {
        let mut e = open("fbar x", 2);
        e.run(Command::TriggerSuggest);
        answer(&mut e, [item("foo")], Suggested::All);
        e.run(command);
        assert_eq!(text(&e), expected);
    }
}

#[test]
fn is_put_in_as_it_is_or_as_a_snippet() {
    let mut e = open("  f", 4);
    let call = |is_snippet| Suggestion {
        text: Some("f($1)\n\\$0}".into()),
        is_snippet,
        ..item("f")
    };
    e.run(Command::TriggerSuggest);
    answer(&mut e, [call(false)], Suggested::All);
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "  f($1)\n  \\$0}");
    e.run(Command::Undo);
    e.run(Command::TriggerSuggest);
    answer(&mut e, [call(true)], Suggested::All);
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "  f()\n  $0}");
    assert_eq!(e.cursors[0].caret, Place::new(0, 4));
}

#[test]
fn has_edits_elsewhere() {
    let mut e = open("ba; import { foo } from \"./b\"", 3);
    e.run(Command::TriggerSuggest);
    let at = Place::new(0, 16);
    let bar = Suggestion {
        edits: vec![Edit::new(at..at, ", bar")],
        ..over("bar", 2, &e)
    };
    answer(&mut e, [bar], Suggested::Part);
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "bar; import { foo, bar } from \"./b\"");
    e.run(Command::Undo);
    assert_eq!(text(&e), "ba; import { foo } from \"./b\"");

    // They're where they were when more was typed since.
    for typed in ["", "aa"] {
        let mut e = open("123456789123456789", 1);
        e.run(Command::TriggerSuggest);
        let (here, there) = (Place::new(0, 0), Place::new(0, 10));
        let aaa = Suggestion {
            range: Some(here..here),
            edits: vec![Edit::new(there..there, "aaa")],
            ..item("aaa")
        };
        answer(&mut e, [aaa], Suggested::All);
        e.type_text(typed);
        e.run(Command::AcceptSelectedSuggestion);
        assert_eq!(text(&e), "aaa1234567891aaa23456789", "{typed}");
    }
}

#[test]
fn a_character_takes_it_and_is_typed() {
    let mut e = open("", 1);
    e.type_text("f");
    let foo = Suggestion {
        commit_characters: "(;".into(),
        ..item("foo")
    };
    answer(&mut e, [foo.clone()], Suggested::All);
    e.type_text("(");
    assert_eq!(text(&e), "foo(");
    assert!(is_closed(&e));

    // Not when it's only still there.
    let mut e = open("fo", 3);
    e.run(Command::TriggerSuggest);
    answer(&mut e, [foo], Suggested::All);
    e.type_text("x");
    e.type_text("(");
    assert_eq!(text(&e), "fox(");
}

#[test]
fn does_something_after_it() {
    let mut e = open("", 1);
    e.type_text("f");
    let mut foo = Suggestion {
        then: Some(Command::TriggerSuggest),
        ..item("foo")
    };
    answer(&mut e, [foo.clone()], Suggested::All);
    e.run(Command::AcceptSelectedSuggestion);
    assert!(e.suggestions_wanted().is_some());
    foo.then = Some(Command::CursorHome);
    answer(&mut e, [foo], Suggested::All);
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(e.cursors[0].caret, Place::new(0, 0));
}

#[test]
fn goes_in_at_every_cursor() {
    let mut e = open("f\nf\ng", 2);
    e.set_selections([(0, 1), (1, 1), (2, 1)].map(|(line, at)| Selection::at(Place::new(line, at))));
    e.run(Command::TriggerSuggest);
    answer(&mut e, [item("foo")], Suggested::All);
    e.type_text("o");
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "foo\nfoo\ngofoo");
}

fn with_words(text: &str, column: usize) -> Editor {
    let mut e = Editor::new(text);
    e.set_selections([Selection::at(Place::new(0, column - 1))]);
    e
}

#[test]
fn suggests_the_words_there_are() {
    let mut e = with_words("foo food 12 0x1F 1.5\nfoo bar1 fo", 1);
    e.run(Command::TriggerSuggest);
    assert_eq!(labels(&e), ["bar1", "fo", "food"]);
    e.close_suggestions();
    e.type_text("f ");
    e.run(Command::CursorLeft);
    e.run(Command::TriggerSuggest);
    assert_eq!(labels(&e), ["fo", "foo", "food"]);

    // Those of the app are instead of them.
    let settings = Suggesting {
        app: true,
        ..e.suggesting().clone()
    };
    e.set_suggesting(settings);
    e.close_suggestions();
    for (all, expected) in [(vec![item("fa")], vec!["fa"]), (Vec::new(), vec!["fo", "foo", "food"])] {
        e.run(Command::TriggerSuggest);
        answer(&mut e, all, Suggested::All);
        assert_eq!(labels(&e), expected);
        // Asked for while it's there, it stays as it is.
        e.run(Command::TriggerSuggest);
        assert!(e.suggestions_wanted().is_none());
        assert_eq!(labels(&e), expected);
        e.close_suggestions();
    }
}

#[test]
fn suggests_what_a_snippets_place_can_have() {
    let mut e = with_words("bar", 1);
    e.insert_snippet("${1|one,two,three|} ${2|x,y|}$0;");
    assert_eq!(labels(&e), ["one", "two", "three"]);
    e.run(Command::SelectNextSuggestion);
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "two x;bar");
    assert_eq!(labels(&e), ["x", "y"]);
    e.type_text("y");
    assert_eq!(labels(&e), ["y"]);
    e.run(Command::PreviousSnippetPlaceholder);
    assert_eq!(labels(&e), ["one", "two", "three"]);
    e.type_text("x");
    assert_eq!(e.suggestions_message(), Some(Message::Nothing));
    e.run(Command::NextSnippetPlaceholder);
    assert_eq!(labels(&e), ["x", "y"]);
    // Another snippet in that place has other texts.
    e.insert_snippet("${1|a,b|}");
    assert_eq!(labels(&e), ["a", "b"]);
    e.run(Command::NextSnippetPlaceholder);
    e.run(Command::NextSnippetPlaceholder);
    assert!(is_closed(&e));
}

/// What's offered of snippets by name and prefix: the label, where it begins, and the ends of what it replaces.
fn offers(
    line: &str,
    column: usize,
    snippets: &[(&str, &str)],
    words: Option<&str>,
) -> Vec<(String, usize, usize, usize)> {
    let mut extensions = Extensions::new();
    let quoted = |text: &str| format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""));
    let pattern = words.map_or(String::new(), |words| format!(", \"wordPattern\": {}", quoted(words)));
    let rules = format!("{{\"brackets\": [[\"{{\", \"}}\"], [\"[\", \"]\"], [\"(\", \")\"]]{pattern}}}");
    extensions.add_rules("foo", &rules).unwrap();
    let entries = snippets.iter().map(|(name, prefix)| {
        format!(
            "{}: {{\"prefix\": {}, \"body\": \"{name} body\"}}",
            quoted(name),
            quoted(prefix)
        )
    });
    extensions
        .add_snippets(Some("foo"), &format!("{{{}}}", entries.collect::<Vec<_>>().join(",")))
        .unwrap();
    let mut e = Editor::new(line);
    e.set_language(&extensions, "foo");
    let at = line.char_indices().nth(column - 1).map_or(line.len(), |(at, _)| at);
    e.set_selections([Selection::at(Place::new(0, at))]);
    e.run(Command::TriggerSuggest);
    let asked = e.offer().unwrap().asked.clone();
    let count = |place: Place| line[..place.at].chars().count() + 1;
    let offer = |s: Suggestion| {
        let (insert, wide) = (s.range.unwrap(), s.wide_range.unwrap());
        (s.label, count(insert.start), count(insert.end), count(wide.end))
    };
    e.snippets_for(&asked, SuggestReason::Command)
        .into_iter()
        .map(offer)
        .collect()
}

#[test]
fn suggests_the_snippets_that_could_be_meant() {
    let two = [("barTest", "bar"), ("bazzTest", "bazz")];
    assert_eq!(offers("", 1, &two, None).len(), 2);
    assert_eq!(offers("hello ", 6, &two, None).len(), 0);
    assert_eq!(offers("hello ", 7, &two, None).len(), 2);
    assert_eq!(offers("bar", 4, &two, None), [("bar".into(), 1, 4, 4)]);

    let dash = [("barTest", "bar"), ("name", "bar-bar")];
    let starts = |column| {
        offers("bar-bar", column, &dash, None)
            .iter()
            .map(|o| o.1)
            .collect::<Vec<_>>()
    };
    assert_eq!([3, 5, 6].map(starts), [[1, 1], [5, 1], [5, 1]]);

    let one = |line: &str, column, prefix: &str| {
        let found = offers(line, column, &[("name", prefix)], None);
        assert!(found.len() < 2);
        found.into_iter().next().map(|(_, start, end, wide)| (start, end, wide))
    };
    assert_eq!(one("p-", 2, "p-a"), Some((1, 2, 2)));
    assert_eq!(one("p-", 3, "p-a"), Some((1, 3, 3)));
    assert_eq!(one(":", 2, "bug"), None);
    assert!(one("template", 9, "mytemplate").is_some());
    assert!(one("a ", 3, "bug").is_some());
    assert_eq!(one(" <", 3, "<<"), Some((2, 3, 3)));
    assert_eq!(one("1", 2, "11"), Some((1, 2, 2)));
    assert_eq!(one("not wordFoo bar", 3, "not word"), Some((1, 3, 9)));
    assert_eq!(one("not woFoo bar", 3, "not word"), Some((1, 3, 3)));
    assert_eq!(one("not word", 1, "not word"), Some((1, 1, 9)));
    assert_eq!(one("filler e KEEP ng filler", 9, "eng"), Some((8, 9, 9)));
    assert_eq!(one("[psc]", 5, "[PSCustomObject]"), Some((1, 5, 6)));
    assert_eq!(one(" ci", 4, " cite"), Some((1, 4, 4)));
    assert_eq!(one("    bar", 8, "bar"), Some((5, 8, 8)));
    assert_eq!(one("foo.12.b", 9, "12.b"), Some((5, 9, 9)));
    assert_eq!(one("xzoo.b", 7, "oo.b"), Some((5, 7, 7)));

    let long = "Thisisaverylonglinegoingwithmore100bcharacters ".repeat(4) + "b";
    assert_eq!(
        one(&long, long.len() + 1, "bug"),
        Some((long.len(), long.len() + 1, long.len() + 1))
    );
    assert!(one(&(long.clone() + " text_after_b"), long.len() + 1, "bug").is_some());
    let dots = ":".repeat(600);
    assert_eq!(
        one(&format!("{dots}a"), 602, &format!("{dots}abc")),
        Some((1, 602, 602))
    );

    let emoji = offers(".\u{1f437}-a-b", 7, &[("bug", "-a-bug")], Some(CSS_WORDS));
    assert_eq!(emoji.len(), 1);
}

#[test]
fn snippets_with_one_prefix_say_which_each_is() {
    let same = [("One", "fo"), ("Two", "fo"), ("Three", "foo")];
    let labels = offers("f", 2, &same, None).into_iter().map(|o| o.0).collect::<Vec<_>>();
    assert_eq!(labels, ["fo, One", "fo, Two", "foo"]);
}

#[test]
fn takes_a_snippet() {
    let mut extensions = Extensions::new();
    extensions.add_rules("c", "{}").unwrap();
    let snippets = "{\"For\": {\"prefix\": \"for\", \"body\": [\"for ($1) {\", \"\\t$0\", \"}\"]}}";
    extensions.add_snippets(Some("c"), snippets).unwrap();
    let mut e = Editor::new("\t");
    e.set_language(&extensions, "c");
    e.run(Command::CursorEnd);
    e.type_text("fo");
    assert_eq!(labels(&e), ["for"]);
    let for_loop = e.chosen_suggestion().unwrap();
    assert_eq!(
        (&*for_loop.description, &*for_loop.documentation),
        ("For", "for () {\n\t\n}")
    );
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "\tfor () {\n        \n    }");
    assert_eq!(e.cursors[0].caret, Place::new(0, 6));
    assert!(is_closed(&e));
}

/// An editor with a suggestion in its list, `foo` as far as the app has said, and the question that asks for its rest.
fn asks_for_rest() -> (Editor, Question) {
    let mut e = open("hello", 6);
    e.set_answers(Answers {
        suggestion_details: true,
        ..Answers::default()
    });
    e.type_text(" ");
    e.type_text("f");
    assert_eq!(e.take_question(), None, "nothing is chosen yet");
    let of = |id, label| Suggestion { id, ..item(label) };
    answer(&mut e, [of(7, "foo"), of(8, "fox")], Suggested::All);
    let question = e.take_question().unwrap();
    assert_eq!(question.ask, AppAsk::Suggestion(7));
    (e, question)
}

fn with_edit(at: Place, text: &str) -> Suggestion {
    Suggestion {
        detail: "more".into(),
        edits: vec![Edit::new(at..at, text)],
        ..item("another name")
    }
}

#[test]
fn the_app_says_more_about_the_chosen_one() {
    let (mut e, first) = asks_for_rest();
    assert!(e.waits_for_details());
    assert_eq!(e.take_question(), None, "it's asked once");
    e.run(Command::SelectNextSuggestion);
    let second = e.take_question().unwrap();
    assert_eq!(second.ask, AppAsk::Suggestion(8));
    // What's typed meanwhile leaves the answer to it as it is.
    e.type_text("o");
    let more = with_edit(Place::new(0, 0), "x");
    assert!(e.answer_suggestion(first.id, more.clone()).changed());
    assert!(!e.answer_suggestion(first.id, more).changed(), "it has its answer");
    assert_eq!(labels(&e), ["foo", "fox"]);
    assert_eq!(e.chosen_suggestion().unwrap().detail, "more");
    assert!(!e.waits_for_details());
    // It's known by now, so it's all done at once.
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!((text(&e), e.take_question()), ("xhello foo".to_owned(), None));
    e.run(Command::Undo);
    assert_eq!(text(&e), "hello fo");
}

/// VS Code's `additionalTextEdits are applied after the fact` and those after it.
#[test]
fn what_else_changes_can_come_after_it_was_taken() {
    let (mut e, question) = asks_for_rest();
    e.run(Command::AcceptSelectedSuggestion);
    assert_eq!(text(&e), "hello foo");
    assert!(
        e.answer_suggestion(question.id, with_edit(Place::new(0, 0), "use;\n"))
            .changed()
    );
    assert_eq!(text(&e), "use;\nhello foo");
    assert_eq!(e.selections(), [Selection::at(Place::new(1, 9))]);
    e.run(Command::Undo);
    assert_eq!(text(&e), "hello f", "both at once");

    // Typed on meanwhile: that's undone without them.
    let (mut e, question) = asks_for_rest();
    e.run(Command::AcceptSelectedSuggestion);
    e.type_text("b");
    assert!(
        e.answer_suggestion(question.id, with_edit(Place::new(0, 0), "use;\n"))
            .changed()
    );
    assert_eq!(text(&e), "use;\nhello foob");
    e.run(Command::Undo);
    assert_eq!(text(&e), "hello foob");
    e.run(Command::Undo);
    assert_eq!(text(&e), "hello foo");
    e.run(Command::Undo);
    assert_eq!(text(&e), "hello f");

    // Something before it changed, so it's no longer for this text.
    let (mut e, question) = asks_for_rest();
    e.run(Command::AcceptSelectedSuggestion);
    e.set_selections([Selection::at(Place::new(0, 0))]);
    e.type_text("a");
    let late = with_edit(Place::new(0, 1), "use;\n");
    assert!(!e.answer_suggestion(question.id, late).changed());
    assert_eq!(text(&e), "ahello foo");

    // One that's taken before the app was asked is asked about then, and not once it's undone.
    let (mut e, _) = asks_for_rest();
    e.run(Command::SelectNextSuggestion);
    e.run(Command::AcceptSelectedSuggestion);
    let question = e.take_question().unwrap();
    assert_eq!(question.ask, AppAsk::Suggestion(8));
    e.run(Command::Undo);
    assert!(
        !e.answer_suggestion(question.id, with_edit(Place::new(0, 0), "use;\n"))
            .changed()
    );
    assert_eq!(text(&e), "hello f");
}
