//! `<ErrorBoundary>`: what goes wrong in a part of the page stays there.

use crate::{Disk, assert_said, play, problems_of};

const SHOP: &str = r#"
pub fn App() {
    let broken = use_state(false);
    let ends = use_state(0);
    <>
        <button onclick={|| broken.toggle()}>Switch</button>
        <p id="ends">{ends.value}</p>
        <ErrorBoundary fallback={|e| <p role="alert">Sorry: {e.message} <button onclick={|| e.reset()}>Again</button></p>}>
            <b>Shop</b>
            <Shelf broken={broken.value} ends={ends}/>
        </ErrorBoundary>
        <p>Footer</p>
    </>
}
fn Shelf({ broken, ends }) {
    let n = use_state(0);
    use_effect(|| || ends.value += 1, []);
    if broken { return Err("no shelf"); }
    <button onclick={|| n.value += 1}>Taken {n.value}</button>
}
"#;

#[test]
fn what_fails_shows_the_fallback_until_its_reset() {
    let mut p = play(SHOP);
    p.click("Taken 0");
    p.shows("Taken 1");
    p.click("Switch");
    p.shows("Sorry: no shelf");
    p.shows("Footer");
    assert!(!p.has("Shop"));
    // What was in it is gone, with what its effects began.
    assert_eq!(p.text("ends"), "1");
    // It's tried again only when asked.
    p.click("Switch");
    p.shows("Sorry: no shelf");
    p.click("Again");
    p.shows("Taken 0");
    assert!(!p.has("Sorry"));
    assert_eq!(p.text("ends"), "1");
}

#[test]
fn a_reset_that_fails_again_shows_the_fallback_again() {
    let mut p = play(SHOP);
    p.click("Switch");
    p.click("Again");
    p.shows("Sorry: no shelf");
    p.click("Switch");
    p.click("Again");
    p.shows("Taken 0");
}

#[test]
fn another_key_begins_anew() {
    let mut p = play(
        r#"
pub fn App() {
    let page = use_state(1);
    <>
        <button onclick={|| page.value += 1}>Next</button>
        <ErrorBoundary key={page.value} fallback="Torn out"><Page n={page.value}/></ErrorBoundary>
    </>
}
fn Page({ n }) { if n == 2 { Err("torn") } else { <p>Page {n}</p> } }
"#,
    );
    p.click("Next");
    p.shows("Torn out");
    p.click("Next");
    p.shows("Page 3");
    assert!(!p.has("Torn out"));
}

#[test]
fn runes_own_mistakes_are_still_told() {
    let mut p = crate::Player::new(crate::app(
        r#"
pub fn App() {
    <><ErrorBoundary fallback={|e| <i id="why">{e.message}{if e.value == () { "!" }}</i>}><Boat boat={#{}}/></ErrorBoundary><p>Harbour</p></>
}
fn Boat({ boat }) { <b>{boat.name}</b> }
"#,
    ));
    p.shows("Harbour");
    assert!(p.text("why").contains("`boat` has no `name`"), "{}", p.text("why"));
    assert!(p.text("why").ends_with('!'));
    assert_said(p.ui.problems(), "ui/main.rnx:5:", "`boat` has no `name`");
    p.step();
    assert!(p.ui.problems().contains("`boat` has no `name`"));
}

#[test]
fn the_nearest_one_has_it_and_a_fallback_that_fails_goes_to_the_next() {
    let p = play(
        r#"
pub fn App() {
    <ErrorBoundary fallback={|e| <p>Outer {e.message}</p>}>
        <ErrorBoundary fallback={|e| <p>Inner {e.message}</p>}><Bad why="one"/></ErrorBoundary>
        <ErrorBoundary fallback={|e| <p>Left {e.message}</p>}><b>Fine</b></ErrorBoundary>
    </ErrorBoundary>
}
fn Bad({ why }) { Err(why) }
"#,
    );
    p.shows("Inner one");
    p.shows("Fine");
    assert!(!p.has("Outer"));
    let p = play(
        r#"
pub fn App() {
    <ErrorBoundary fallback={|e| <p>Outer {e.message}</p>}>
        text before
        <ErrorBoundary fallback={|e| <Bad why="two"/>}><Bad why="one"/></ErrorBoundary>
    </ErrorBoundary>
}
fn Bad({ why }) { Err(why) }
"#,
    );
    p.shows("Outer two");
    assert!(!p.has("text before"));
}

#[test]
fn an_error_of_an_effect_goes_there_and_one_of_a_handler_doesnt() {
    let mut p = play(
        r#"
pub fn App() {
    <ErrorBoundary fallback={|e| <p>Caught {e.value.code}</p>}><Chart/></ErrorBoundary>
}
fn Chart() {
    let n = use_state(0);
    use_effect(|| if n.value == 1 { Err(#{ code: 42 }) } else { Ok(()) }, [n.value]);
    <>
        <button onclick={|| Err("not that")}>Fail</button>
        <button onclick={|| n.value = 1}>Draw</button>
    </>
}
"#,
    );
    let said = p.click_wrong("Fail");
    assert!(
        said.contains("a handler of this `<button>` returned an error: not that"),
        "{said}"
    );
    p.shows("Draw");
    p.click("Draw");
    p.shows("Caught 42");
    assert!(!p.has("Fail"));
}

#[test]
fn texts_around_one_stay_one_text() {
    let p = play(
        r#"
pub fn App() { <p id="p">a<ErrorBoundary fallback="x"><>b<Bad/></></ErrorBoundary>c</p> }
fn Bad() { Err("") }
"#,
    );
    assert_eq!(p.text("p"), "axc");
    let p = play(r#"pub fn App() { <p id="p">a<ErrorBoundary fallback="x">b</ErrorBoundary>c</p> }"#);
    assert_eq!(p.text("p"), "abc");
    assert_eq!(p.page.document().tree().children(p.by_id("p")).count(), 1);
}

#[test]
fn a_saved_file_is_another_try() {
    let text = |name: &str| {
        format!(
            "pub fn App() {{\n    <ErrorBoundary fallback=\"Oh\"><Boat boat={{#{{ name: \"Tern\" }}}}/></ErrorBoundary>\n}}\n\
             fn Boat({{ boat }}) {{ <b>{{boat.{name}}}</b> }}\n"
        )
    };
    let mut files = Disk::new("boundary", &text("nam"));
    let mut p = files.open();
    p.shows("Oh");
    files.save("main.rnx", &text("name"));
    p.reload();
    p.shows("Tern");
    assert_eq!(p.ui.problems(), "");
}

#[test]
fn a_mistake_thats_just_saved_leaves_the_page_as_it_was() {
    let text = |name: &str| {
        format!(
            "pub fn App() {{\n    <ErrorBoundary fallback=\"Oh\"><Boat boat={{#{{ name: \"Tern\" }}}}/></ErrorBoundary>\n}}\n\
             fn Boat({{ boat }}) {{\n    let n = use_state(0);\n    \
             <button onclick={{|| n.value += 1}}>{{boat.{name}}} {{n.value}}</button>\n}}\n"
        )
    };
    let mut files = Disk::new("boundary-saved", &text("name"));
    let mut p = files.open();
    p.click("Tern 0");
    files.save("main.rnx", &text("nam"));
    p.reload();
    assert_said(p.ui.problems(), "ui/main.rnx:6:", "`boat` has no `nam`");
    p.shows("Tern 1");
    files.save("main.rnx", &text("name"));
    p.reload();
    p.click("Tern 1");
    p.shows("Tern 2");
}

#[test]
fn what_it_needs_is_told_before_it_runs() {
    assert_said(
        &problems_of("pub fn App() {\n    <ErrorBoundary><p>x</p></ErrorBoundary>\n}"),
        "ui/main.rnx:2:5: error[component]",
        "`<ErrorBoundary>` needs `fallback`",
    );
    assert_said(
        &problems_of("pub fn App() {\n    <ErrorBoundary fallback=\"x\" onerror={|e| ()}><p>x</p></ErrorBoundary>\n}"),
        "ui/main.rnx:2:",
        "`<ErrorBoundary>` has no `onerror`: it takes `fallback`",
    );
}
