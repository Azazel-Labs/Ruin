//! `ref`: the elements of the page in handlers and effects, and what they can be told.

use ruin::User;

use super::{play, problems_of};

#[test]
fn a_ref_has_its_element_and_gives_it_the_focus() {
    let mut p = play(
        "pub fn App() {
            let input = use_ref();
            <>
                <input id=\"name\" ref={input} />
                <button onclick={|| input.current.focus()}>Name</button>
            </>
        }",
    );
    let name = p.by_id("name");
    p.click("Name");
    assert_eq!(p.page.focused(), Some(name));
}

#[test]
fn an_effect_has_the_elements_that_were_just_added() {
    let mut p = play(
        "fn Search() {
            let input = use_ref();
            use_effect(|| { input.current.focus(); }, []);
            <input id=\"search\" ref={input} />
        }
        pub fn App() {
            let open = use_state(false);
            <>
                <button onclick={|| open.value = true}>Search</button>
                {open.value && <Search />}
            </>
        }",
    );
    p.click("Search");
    assert_eq!(p.page.focused(), Some(p.by_id("search")));
}

#[test]
fn a_ref_is_empty_once_its_element_is_gone() {
    let mut p = play(
        "pub fn App() {
            let there = use_state(true);
            let box = use_ref();
            let said = use_state(\"\");
            <>
                {there.value && <div id=\"box\" ref={box}></div>}
                <p id=\"said\">{said.value}</p>
                <button onclick={|| there.value = !there.value}>Toggle</button>
                <button onclick={|| said.value = if box.current == () { \"nothing\" } else { box.current.id }}>Ask</button>
            </>
        }",
    );
    p.click("Ask");
    assert_eq!(p.text("said"), "box");
    p.click("Toggle");
    p.click("Ask");
    assert_eq!(p.text("said"), "nothing");
    p.click("Toggle");
    p.click("Ask");
    assert_eq!(p.text("said"), "box");
}

#[test]
fn what_was_just_added_can_be_measured() {
    let mut p = play(
        "pub fn App() {
            let boxes = use_state(1);
            let list = use_ref();
            let tall = use_state(0);
            use_effect(|| { tall.value = list.current.rect().height; }, [boxes.value]);
            <>
                <div ref={list}>{for i in 0..boxes.value { <div key={i} style=\"height: 30px\"></div> }}</div>
                <p id=\"tall\">{tall.value}</p>
                <button onclick={|| boxes.value += 1}>More</button>
            </>
        }",
    );
    assert_eq!(p.text("tall"), "30");
    p.click("More");
    assert_eq!(p.text("tall"), "60");
}

#[test]
fn a_log_follows_its_last_line() {
    let mut p = play(
        "pub fn App() {
            let lines = use_state(3);
            let log = use_ref();
            use_effect(|| { log.current.scroll_top = log.current.scroll_height; }, [lines.value]);
            <>
                <div id=\"log\" ref={log} style=\"height: 50px; overflow: auto\">
                    {for i in 0..lines.value { <div key={i} style=\"height: 20px\">{i}</div> }}
                </div>
                <button onclick={|| lines.value += 1}>Say</button>
                <button onclick={|| log.current.scroll_to(0, 5)}>Up</button>
                <button onclick={|| log.current.scroll_by(0, 2.5)}>Down</button>
            </>
        }",
    );
    let log = p.by_id("log");
    assert_eq!(p.page.document().scroll_offset(log), (0.0, 10.0));
    p.click("Say");
    assert_eq!(p.page.document().scroll_offset(log), (0.0, 30.0));
    p.click("Up");
    p.click("Down");
    assert_eq!(p.page.document().scroll_offset(log), (0.0, 7.5));
}

#[test]
fn a_dialog_opens_and_says_how_it_closed() {
    let mut p = play(
        "pub fn App() {
            let dialog = use_ref();
            let said = use_state(\"\");
            <>
                <dialog id=\"sure\" ref={dialog} onclose={|e| said.value = `closed with ${e.value}`}>
                    <button onclick={|| dialog.current.close(\"yes\")}>Yes</button>
                </dialog>
                <button onclick={|| dialog.current.show_modal()}>Sell</button>
                <p id=\"said\">{said.value}</p>
            </>
        }",
    );
    p.click("Sell");
    let sure = p.by_id("sure");
    assert!(p.page.document().is_modal(sure));
    p.click("Yes");
    assert!(!p.page.document().is_modal(sure));
    assert_eq!(p.text("said"), "closed with yes");
    // Once, and it opens again.
    p.step();
    p.click("Sell");
    assert!(p.page.document().is_modal(sure));
}

#[test]
fn popovers_open_and_tell() {
    let mut p = play(
        "pub fn App() {
            let menu = use_ref();
            let open = use_state(false);
            <>
                <div popover=\"manual\" ref={menu} ontoggle={|e| open.value = e.open}>Menu</div>
                <button onclick={|| menu.current.toggle_popover()}>Toggle</button>
                <p id=\"open\">{if open.value { \"open\" } else { \"closed\" }}</p>
            </>
        }",
    );
    p.click("Toggle");
    assert_eq!(p.text("open"), "open");
    p.click("Toggle");
    assert_eq!(p.text("open"), "closed");
}

#[test]
fn a_field_is_read_and_written_without_a_state() {
    let mut p = play(
        "pub fn App() {
            let name = use_ref();
            let tick = use_ref();
            let said = use_state(\"\");
            <>
                <input id=\"name\" ref={name} />
                <input id=\"tick\" type=\"checkbox\" ref={tick} />
                <button onclick={|| {
                    said.value = `${name.current.value} ${tick.current.checked}`;
                    name.current.value = \"\";
                    tick.current.checked = !tick.current.checked;
                }}>Send</button>
                <p id=\"said\">{said.value}</p>
            </>
        }",
    );
    p.type_in("name", "Ada");
    p.click("Send");
    assert_eq!(p.text("said"), "Ada false");
    let doc = p.page.document();
    assert_eq!(doc.value(p.by_id("name")), Some(""));
    assert_eq!(doc.checked(p.by_id("tick")), Some(true));
}

#[test]
fn a_fields_text_is_selected() {
    let mut p = play(
        "pub fn App() {
            let name = use_ref();
            <>
                <input id=\"name\" value=\"Low Tide\" ref={name} />
                <button onclick={|| { name.current.select_all(); }}>All</button>
                <button onclick={|| { name.current.select_range(0, 3); }}>Some</button>
            </>
        }",
    );
    for (button, range) in [("All", 0..8), ("Some", 0..3)] {
        p.click(button);
        let selection = p.page.document().selection(User::FIRST).unwrap();
        assert_eq!((selection.field, selection.range()), (p.by_id("name"), range));
    }
}

#[test]
fn a_function_is_given_each_element_once_and_what_it_returns_runs_when_that_goes() {
    let mut p = play(
        "pub fn App() {
            let ids = use_state([1, 2, 3]);
            let rows = use_ref(#{});
            let log = use_state([]);
            <>
                <ul>{for id in ids.value {
                    <li key={id} id={`row-${id}`} tabindex=\"-1\" ref={|el| {
                        rows.current.insert(`${id}`, el);
                        log.update(|all| { all.push(`+${id}`); all });
                        || log.update(|all| { all.push(`-${id}`); all })
                    }}>{id}</li>
                }}</ul>
                <button onclick={|| { ids.value = [3, 1]; }}>Fewer</button>
                <button onclick={|| { rows.current[\"3\"].focus(); }}>Third</button>
                <button onclick={|| ()}>Again</button>
                <p id=\"log\">{log.value.len()}</p>
            </>
        }",
    );
    assert_eq!(p.text("log"), "3");
    p.click("Again");
    assert_eq!(p.text("log"), "3");
    p.click("Fewer");
    assert_eq!(p.text("log"), "4");
    p.click("Third");
    assert_eq!(p.page.focused(), Some(p.by_id("row-3")));
}

#[test]
fn an_event_has_the_element_it_happened_to_and_the_one_that_hears_of_it() {
    let mut p = play(
        "pub fn App() {
            let said = use_state(\"\");
            <>
                <div id=\"all\" onclick={|e| said.value = `${e.target.id} in ${e.current_target.id}`}>
                    <button id=\"one\">One</button>
                </div>
                <p id=\"said\">{said.value}</p>
            </>
        }",
    );
    p.click("One");
    assert_eq!(p.text("said"), "one in all");
}

#[test]
fn a_press_outside_is_told_by_what_contains_it() {
    let mut p = play(
        "pub fn App() {
            let menu = use_ref();
            let inside = use_state(\"\");
            <>
                <div onpointerdown={|e| inside.value = if menu.current.contains(e.target) { \"in\" } else { \"out\" }}>
                    <div ref={menu}><button>In</button></div>
                    <button>Out</button>
                </div>
                <p id=\"inside\">{inside.value}</p>
            </>
        }",
    );
    p.click("In");
    assert_eq!(p.text("inside"), "in");
    p.click("Out");
    assert_eq!(p.text("inside"), "out");
}

#[test]
fn clicking_and_events_of_its_own_reach_the_handlers() {
    let mut p = play(
        "pub fn App() {
            let save = use_ref();
            let said = use_state([]);
            <>
                <div on:app-saved={|e| said.value.push(e.detail)}>
                    <button ref={save} onclick={|| { said.value.push(\"click\"); save.current.emit(\"app-saved\", \"draft\"); }}>Save</button>
                    <button onclick={|| save.current.click()}>Shortcut</button>
                </div>
                <p id=\"said\">{for s in said.value { <b>{s}</b> }}</p>
            </>
        }",
    );
    p.click("Shortcut");
    assert_eq!(p.text("said"), "clickdraft");
}

#[test]
fn a_component_passes_a_ref_on() {
    let mut p = play(
        "fn Field({ label, input }) { <label>{label}<input id=\"field\" ref={input} /></label> }
        pub fn App() {
            let input = use_ref();
            <>
                <Field label=\"Name\" input={input} />
                <button onclick={|| { input.current.focus(); }}>Go</button>
            </>
        }",
    );
    p.click("Go");
    assert_eq!(p.page.focused(), Some(p.by_id("field")));
}

#[test]
fn an_element_is_told_only_what_it_can_do() {
    let wrong = |call: &str| {
        let mut p = play(&format!(
            "pub fn App() {{
                let box = use_ref();
                let none = use_ref();
                <>
                    <div ref={{box}}>Box</div>
                    <button onclick={{|| {{ {call}; }}}}>Go</button>
                </>
            }}"
        ));
        p.click_wrong("Go")
    };
    for (call, said) in [
        ("box.current.show_modal()", "this `<div>` isn't a `<dialog>`"),
        ("box.current.show_popover()", "this `<div>` has no `popover` attribute"),
        (
            "box.current.focus()",
            "a `<div>` can't have the focus: give it a `tabindex`",
        ),
        ("box.current.scroll_to(0, 5)", "this `<div>` doesn't scroll"),
        (
            "box.current.scroll_to(0)",
            "`scroll_to` takes how far to the right and how far down, as two numbers",
        ),
        ("box.current.value = 1", "this `<div>` has no `value` of its own"),
        ("box.current.emit(\"saved\")", "has a `-` in its name"),
        ("box.current.fly()", "an element has no method `fly`"),
        ("box.focus()", "`box` is a ref, and its element is `box.current`"),
        (
            "none.current.focus()",
            "`none.current` is empty, so it has no method `focus`",
        ),
        ("none.current.value", "`none.current` is empty, so it has no `value`"),
    ] {
        let all = wrong(call);
        assert!(all.contains(said), "{call}: {all}");
    }
    let built = problems_of(
        "pub fn App() { let b = use_ref(); let s = use_state(0); use_effect(|| { s.value = 1; }, []); <p ref={b}>{if s.value == 1 { b.current.rect().x } else { 0 }}</p> }",
    );
    assert!(built.contains("in a handler or an effect"), "{built}");
    let text = problems_of("pub fn App() { <p ref=\"box\"></p> }");
    assert!(text.contains("`ref`"), "{text}");
}

#[test]
fn handlers_that_set_each_other_off_without_end_are_told() {
    let mut p = play(
        "pub fn App() {
            let d = use_ref();
            <>
                <dialog ref={d} onclose={|| { d.current.show(); d.current.close(); }}>Again</dialog>
                <button onclick={|| { d.current.show(); d.current.close(); }}>Go</button>
            </>
        }",
    );
    let said = p.click_wrong("Go");
    assert!(said.contains("has it run again"), "{said}");
}
