//! Timers, code for each frame, `async` handlers and effects, and what's loaded.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Wake, Waker};

use ruin::rnx::{App, background};
use ruin::rune::{ContextError, Module};

use crate::{Disk, Player, app, assert_said, play, problems_of};

#[test]
fn a_timeout_happens_once() {
    let mut p = play(
        r#"pub fn App() {
            let shown = use_state(true);
            let n = use_state(0);
            use_timeout(|| { shown.value = false; n.value += 1; }, 1.5);
            <p id="n">{if shown.value { "saved" }}{n.value}</p>
        }"#,
    );
    p.wait(1.4);
    assert_eq!(p.text("n"), "saved0");
    p.wait(0.2);
    assert_eq!(p.text("n"), "1");
    p.wait(3.0);
    assert_eq!(p.text("n"), "1");
}

#[test]
fn an_interval_has_what_the_last_build_had_and_can_pause() {
    let mut p = play(
        r#"pub fn App() {
            let n = use_state(0);
            let by = use_state(1);
            let on = use_state(true);
            use_interval(|| n.value += by.value, if on.value { Some(1) } else { None });
            <><p id="n">{n.value}</p>
            <button onclick={|| by.value = 10}>ten</button>
            <button onclick={|| on.toggle()}>pause</button></>
        }"#,
    );
    p.wait(2.1);
    assert_eq!(p.text("n"), "2");
    p.click("ten");
    p.wait(1.0);
    assert_eq!(p.text("n"), "12");
    p.click("pause");
    p.wait(5.0);
    assert_eq!(p.text("n"), "12");
    // It counts from when it goes on.
    p.click("pause");
    p.wait(0.9);
    assert_eq!(p.text("n"), "12");
    p.wait(0.2);
    assert_eq!(p.text("n"), "22");
}

#[test]
fn a_component_that_leaves_takes_its_timers_along() {
    let mut p = play(
        r#"fn Clock({ n }) { use_interval(|| n.value += 1, 1); use_timeout(|| n.value += 100, 2.5); <p>tick</p> }
        pub fn App() {
            let n = use_state(0);
            let on = use_state(true);
            <><p id="n">{n.value}</p>
            {if on.value { <Clock n={n}/> }}
            <button onclick={|| on.toggle()}>toggle</button></>
        }"#,
    );
    p.wait(2.0);
    assert_eq!(p.text("n"), "2");
    p.click("toggle");
    p.wait(3.0);
    assert_eq!(p.text("n"), "2");
    assert_eq!(p.page.document().next_frame_at(), None);
}

#[test]
fn each_frame_has_the_time_since_the_last() {
    let mut p = play(
        r#"pub fn App() {
            let x = use_ref(0.0);
            let bar = use_ref();
            use_frame(|dt| { x.current += dt * 10.0; bar.current.set_style("width", `${x.current as i64}px`); });
            <div ref={bar} id="bar">x</div>
        }"#,
    );
    p.wait(1.0);
    let bar = p.by_id("bar");
    let style = p.page.document().attr(bar, "style").unwrap().to_owned();
    assert!(style == "width: 9px" || style == "width: 10px", "{style}");
    let now = p.page.document().time();
    assert_eq!(p.page.document().next_frame_at(), Some(now));
}

#[test]
fn the_window_is_told_when_the_next_is() {
    let mut p = play("pub fn App() { let n = use_state(0); use_interval(|| n.value += 1, 2); <p>{n.value}</p> }");
    let at = p.page.document().next_frame_at().unwrap();
    assert!((at - p.page.document().time() - 2.0).abs() < 0.001, "{at}");
    p.wait(2.0);
    p.wait(0.1);
    let next = p.page.document().next_frame_at().unwrap();
    assert!((next - at - 2.0).abs() < 0.001, "{next}");
}

#[test]
fn a_handler_begins_timers_and_stops_them() {
    let mut p = play(
        r#"pub fn App() {
            let n = use_state(0);
            let timer = use_ref();
            <><p id="n">{n.value}</p>
            <button onclick={|| after(1, || n.value += 1)}>once</button>
            <button onclick={|| timer.current = every(0.5, || n.value += 10)}>begin</button>
            <button onclick={|| timer.current.stop()}>stop</button></>
        }"#,
    );
    p.click("once");
    p.wait(3.0);
    assert_eq!(p.text("n"), "1");
    p.click("begin");
    p.wait(1.1);
    assert_eq!(p.text("n"), "21");
    p.click("stop");
    p.wait(2.0);
    assert_eq!(p.text("n"), "21");
}

#[test]
fn async_handlers_wait() {
    let mut p = play(
        r#"async fn count(n) { for i in 0..3 { sleep(1).await; n.value += 1; } "done" }
        pub fn App() {
            let n = use_state(0);
            let said = use_state("");
            <><p id="n">{n.value}{said.value}</p>
            <button onclick={async || { said.value = "go"; said.value = count(n).await; }}>count</button>
            <button onclick={|| { spawn(count(n)); spawn(count(n)); }}>both</button></>
        }"#,
    );
    p.click("count");
    assert_eq!(p.text("n"), "0go");
    p.wait(1.1);
    assert_eq!(p.text("n"), "1go");
    p.wait(2.1);
    assert_eq!(p.text("n"), "3done");
    p.click("both");
    p.wait(3.5);
    assert_eq!(p.text("n"), "9done");
    assert_eq!(p.page.document().next_frame_at(), None);
}

#[test]
fn an_async_effect_stops_when_it_runs_again() {
    let mut p = play(
        r#"pub fn App() {
            let id = use_state(1);
            let log = use_state("");
            use_effect(async || { let it = id.value; sleep(1).await; log.value = `${log.value}${it}`; }, [id.value]);
            <><p id="log">{log.value}</p>
            <button onclick={|| id.value += 1}>next</button></>
        }"#,
    );
    p.wait(0.5);
    p.click("next");
    p.wait(0.7);
    assert_eq!(p.text("log"), "");
    p.wait(0.5);
    assert_eq!(p.text("log"), "2");
}

#[test]
fn several_things_are_waited_for_at_once() {
    let mut p = play(
        r#"async fn late(s, v) { sleep(s).await; v }
        pub fn App() {
            let said = use_state("");
            <><p id="said">{said.value}</p>
            <button onclick={async || {
                let (a, b) = std::future::join((late(1, "a"), late(2, "b"))).await;
                let first = select { x = late(1, "slow") => x, y = late(0.5, "fast") => y };
                said.value = `${a}${b}${first}`;
            }}>go</button></>
        }"#,
    );
    p.click("go");
    p.wait(2.2);
    assert_eq!(p.text("said"), "");
    p.wait(0.5);
    assert_eq!(p.text("said"), "abfast");
}

/// An app whose `load(id)` waits for what the test gives it.
struct Sea(Arc<Mutex<Vec<Load>>>);

#[derive(Default)]
struct Load {
    id: i64,
    answer: Arc<Mutex<Option<Result<String, String>>>>,
    waker: Arc<Mutex<Option<Waker>>>,
}

impl Sea {
    fn app(text: &str) -> (App, Sea) {
        let loads = Arc::new(Mutex::new(vec![]));
        let to = loads.clone();
        let module = move || -> Result<Module, ContextError> {
            let mut m = Module::with_crate("sea")?;
            let to = to.clone();
            m.function("load", move |id: i64| {
                let load = Load { id, ..Load::default() };
                let (answer, waker) = (load.answer.clone(), load.waker.clone());
                to.lock().unwrap().push(load);
                std::future::poll_fn(move |context| {
                    *waker.lock().unwrap() = Some(context.waker().clone());
                    answer.lock().unwrap().take().map_or(Poll::Pending, Poll::Ready)
                })
            })
            .build()?;
            Ok(m)
        };
        (app(text).module(module), Sea(loads))
    }

    fn answer(&self, id: i64, with: Result<&str, &str>) {
        let mut loads = self.0.lock().unwrap();
        let i = loads.iter().position(|load| load.id == id).expect("it's asked for");
        let load = loads.remove(i);
        *load.answer.lock().unwrap() = Some(with.map(Into::into).map_err(Into::into));
        if let Some(waker) = load.waker.lock().unwrap().take() {
            waker.wake();
        }
    }

    fn asked(&self) -> Vec<i64> {
        self.0.lock().unwrap().iter().map(|load| load.id).collect()
    }
}

const BOAT: &str = r#"fn Boat({ id }) {
    let boat = use_resource(|| sea::load(id), [id]);
    <><p id="boat">
        {if boat.loading { "loading " }}
        {if let Some(name) = boat.value { name }}
        {if let Some(why) = boat.error { <b>{why}</b> }}
    </p>
    <button onclick={|| boat.reload()}>again</button>
    <button onclick={|| boat.set("mine")}>mine</button></>
}
pub fn App() {
    let id = use_state(1);
    <>{if id.value != 0 { <Boat id={id.value}/> }}
    <button onclick={|| id.value += 1}>next</button>
    <button onclick={|| id.value = 0}>leave</button></>
}"#;

#[test]
fn a_resource_is_loaded_and_says_so() {
    let (app, sea) = Sea::app(BOAT);
    let mut p = Player::new(app);
    assert_eq!(p.ui.problems(), "");
    assert_eq!(p.text("boat").trim(), "loading");
    sea.answer(1, Ok("Gull"));
    p.follow();
    assert_eq!(p.text("boat").trim(), "Gull");
    p.click("again");
    assert_eq!(p.text("boat").trim(), "loading Gull");
    sea.answer(1, Err("no sea"));
    p.follow();
    assert_eq!(p.text("boat").trim(), "Gullno sea");
    p.click("mine");
    assert_eq!(p.text("boat").trim(), "mine");
}

#[test]
fn a_resource_that_is_late_is_left() {
    let (app, sea) = Sea::app(BOAT);
    let mut p = Player::new(app);
    p.click("next");
    assert_eq!(sea.asked(), [1, 2]);
    sea.answer(2, Ok("Two"));
    p.follow();
    sea.answer(1, Ok("One"));
    p.wait(0.5);
    assert_eq!(p.text("boat").trim(), "Two");
    p.click("next");
    p.click("leave");
    sea.answer(3, Ok("Three"));
    p.wait(0.5);
    assert_eq!(p.ui.problems(), "");
    assert_eq!(p.page.document().next_frame_at(), None);
}

#[test]
fn a_resource_may_be_there_at_once() {
    let p = play(
        "pub fn App() { let it = use_resource(|| 3 + 4, []); <p id=\"n\">{it.value}{if it.loading { \"…\" }}</p> }",
    );
    assert_eq!(p.text("n"), "7");
}

#[test]
fn what_a_thread_has_wakes_the_app() {
    struct Count(AtomicUsize);
    impl Wake for Count {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    let count = Arc::new(Count(AtomicUsize::new(0)));
    let (send, get) = channel();
    let get = Arc::new(Mutex::new(get));
    let module = move || -> Result<Module, ContextError> {
        let mut m = Module::with_crate("sea")?;
        let get = get.clone();
        m.function("load", move |_: i64| {
            let get = get.clone();
            background(move || get.lock().unwrap().recv().unwrap())
        })
        .build()?;
        Ok(m)
    };
    let mut p = Player::new(app(BOAT).module(module));
    // Without anything to wake it with, the page asks.
    let now = p.page.document().time();
    let asks = p.page.document().next_frame_at().unwrap();
    assert!(asks > now && asks < now + 0.1, "{asks}");
    p.ui.wake_with(Waker::from(count.clone()));
    p.wait(0.2);
    assert_eq!(p.page.document().next_frame_at(), None);
    assert_eq!(count.0.load(Ordering::SeqCst), 0);
    send.send(Ok::<_, String>("Gull".to_owned())).unwrap();
    while count.0.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    p.follow();
    assert_eq!(p.text("boat").trim(), "Gull");
}

#[test]
fn mistakes_after_a_wait_have_their_place() {
    let mut p = play(
        "pub fn App() {\n    <button onclick={async || {\n        sleep(1).await;\n        let x = 1 + \"a\";\n    }}>go</button>\n}",
    );
    p.click("go");
    p.page.advance(1.1);
    p.step();
    assert_said(p.ui.problems(), "ui/main.rnx:4:17", "`ADD`");
    let mut p =
        play("pub fn App() {\n    <button onclick={async || { sleep(1).await; Err(\"sunk\")? }}>go</button>\n}");
    p.click("go");
    p.page.advance(1.1);
    p.step();
    assert_said(p.ui.problems(), "ui/main.rnx:2:5", "sunk");
    let mut p = play("pub fn App() {\n    <button onclick={async || { sleep(1).await; loop {} }}>go</button>\n}");
    p.click("go");
    p.page.advance(1.1);
    p.step();
    assert_said(p.ui.problems(), "ui/main.rnx:2:5", "too long");
}

#[test]
fn what_is_written_wrong_is_told() {
    let said = problems_of("pub fn App() {\n    <button onclick={async || { sleep(1); close(); }}>go</button>\n}");
    assert_said(&said, "ui/main.rnx:2:33", "`sleep(1).await`");
    let said = problems_of("pub fn App() {\n    after(1, || 2);\n    <p/>\n}");
    assert_said(&said, "ui/main.rnx:2:5", "use_timeout");
    let said = problems_of("pub async fn App() {\n    <p/>\n}");
    assert_said(&said, "ui/main.rnx:1", "use_resource");
    let said = problems_of("pub fn App() {\n    use_interval(|| 1);\n    <p/>\n}");
    assert_said(&said, "ui/main.rnx:2:5", "a number of seconds");
    for (js, rune) in [
        ("setTimeout(|| 1, 2)", "after(1.5"),
        ("setInterval(|| 1, 2)", "every(1.5"),
        ("requestAnimationFrame(|| 1)", "use_frame"),
        ("console.log(1)", "println!"),
        ("async () => 1", "async || b"),
        ("useState(1)", "`use_state(…)`"),
        ("useReducer(f, 1)", "`use_reducer(…)`"),
        ("useLayoutEffect(f, [])", "`use_effect(…)`"),
        ("useCallback(f, [])", "as it is"),
        ("createPortal(f, 1)", "<Portal to="),
    ] {
        let said = problems_of(&format!("pub fn App() {{\n    let a = {js};\n    <p/>\n}}"));
        assert_said(&said, "ui/main.rnx:2:13", rune);
    }
}

#[test]
fn names_of_the_apps_own_come_first() {
    let mut p = play(
        r#"fn after(n) { n + 1 }
        pub fn App() {
            let sleep = |n| n * 2;
            let said = use_state(0);
            <><p id="n">{after(1)}{sleep(4)}{said.value}</p>
            <button onclick={|| said.value = sleep(5)}>go</button></>
        }"#,
    );
    p.click("go");
    assert_eq!(p.text("n"), "2810");
}

#[test]
fn timers_go_on_after_a_save() {
    let text = "pub fn App() { let n = use_state(0); use_interval(|| n.value += 1, 1); <p id=\"n\">A{n.value}</p> }";
    let mut disk = Disk::new("timers", text);
    let mut p = disk.open();
    p.wait(2.1);
    assert_eq!(p.text("n"), "A2");
    disk.save("main.rnx", &text.replace("A{", "B{"));
    p.reload();
    assert_eq!(p.text("n"), "B2");
    p.wait(1.0);
    assert_eq!(p.text("n"), "B3");
}

#[test]
fn what_a_handler_began_goes_on_without_its_component() {
    let mut p = play(
        r#"fn Row({ n, gone }) {
            <button onclick={async || { gone(); sleep(1).await; n.value += 1; }}>go</button>
        }
        pub fn App() {
            let n = use_state(0);
            let on = use_state(true);
            <><p id="n">{n.value}</p>
            {if on.value { <Row n={n} gone={|| on.value = false}/> }}</>
        }"#,
    );
    p.click("go");
    assert!(!p.page.snapshot().contains("button"), "{}", p.page.snapshot());
    p.wait(1.1);
    assert_eq!(p.text("n"), "1");
}

#[test]
fn a_style_is_set_on_an_element_and_taken_back() {
    let mut p = play(
        r#"pub fn App() {
            let bar = use_ref();
            let timer = use_ref();
            <><div ref={bar} id="bar" style="color: red">x</div>
            <button onclick={|| { bar.current.set_style("width", "4px"); timer.current = after(1, || bar.current.set_style("width", ())); }}>go</button>
            <button onclick={|| println!("{}", timer.current.is_running)}>ask</button></>
        }"#,
    );
    p.click("go");
    let bar = p.by_id("bar");
    let style = |p: &Player| p.page.document().attr(bar, "style").unwrap_or_default().to_owned();
    assert!(style(&p).contains("width: 4px"), "{}", style(&p));
    p.click("ask");
    p.wait(1.1);
    assert!(
        !style(&p).contains("width") && style(&p).contains("color: red"),
        "{}",
        style(&p)
    );
}
