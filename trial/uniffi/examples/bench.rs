//! The same measurements with no language in between.
use ruin_app::{Page, Value};
use std::time::Instant;

fn time(what: &str, n: u32, mut f: impl FnMut(u32)) {
    let mut best = f64::MAX;
    for _ in 0..7 {
        let t = Instant::now();
        (0..n).for_each(&mut f);
        best = best.min(t.elapsed().as_secs_f64() / f64::from(n));
    }
    println!("| Rust | {what} | {:.2} |", best * 1e6);
}

fn main() {
    let page = Page::new(include_str!("../../counter.html"));
    let set = |n: u32| page.set("count", Value::Number { value: n.into() }).unwrap();
    struct Nothing;
    impl ruin_app::Handler for Nothing {
        fn call(&self, _: Vec<Value>) {}
    }
    page.on("add", std::sync::Arc::new(Nothing)).unwrap();
    set(0);
    page.update(320.0, 200.0).unwrap();
    time("smallest call", 100_000, |_| {
        std::hint::black_box(page.event_count().unwrap());
    });
    time("set a value", 100_000, |n| set(n));
    time("frame, a number changed", 2000, |n| {
        set(n);
        page.update(320.0, 200.0).unwrap();
    });
    time("frame, drawn", 200, |n| {
        set(n);
        page.update(320.0, 200.0).unwrap();
        std::hint::black_box(page.draw().unwrap());
    });
}
