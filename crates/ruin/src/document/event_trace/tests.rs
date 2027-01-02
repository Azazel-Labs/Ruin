use super::*;
use crate::document::{EventCursor, FocusFrom, Input, Key, User, Viewport};

fn viewport() -> Viewport {
    Viewport {
        width: 500.0,
        height: 300.0,
        auto_height: false,
    }
}
fn page() -> Document {
    let mut page = Document::from_html(
        "trace.html",
        "<body><div navkeys=app><button id=b>B</button></div></body>",
    );
    page.update(viewport());
    let node = page.element_by_id("b").unwrap();
    page.focus(User::FIRST, Some(node), FocusFrom::Script);
    page
}
fn key(page: &mut Document, user: User) {
    page.input(
        user,
        Input::Nav {
            key: Key::Down,
            down: true,
            shift: false,
        },
    );
}
fn snapshot(trace: &EventTrace) -> TraceSnapshot {
    trace.snapshot_since(None).unwrap()
}

#[test]
fn tracing_survives_updates_without_changing_application_logging() {
    let mut page = page();
    page.set_event_log(false);
    key(&mut page, User::FIRST);
    let trace = page.trace_events();
    assert!(snapshot(&trace).records.is_empty());
    page.set_time(0.25);
    key(&mut page, User::FIRST);
    assert!(page.events().is_empty());
    page.update(viewport());
    assert!(page.events().is_empty());
    let records = snapshot(&trace).records;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].time, 0.25);
    assert_eq!(&*records[0].selector, "button#b");
    assert!(matches!(&records[0].event, TraceEvent::Input(e) if e.user == User::FIRST));
    page.set_event_log(true);
    let mut cursor = EventCursor::default();
    key(&mut page, User::FIRST);
    assert_eq!(cursor.read(&page).len(), 1);
    assert!(cursor.read(&page).is_empty());
    assert_eq!(snapshot(&trace).records.len(), 2);
    page.set_event_log(false);
    key(&mut page, User::FIRST);
    assert_eq!(snapshot(&trace).records.len(), 3);
    assert!(page.events().is_empty());
    drop(trace);
    assert!(!page.events.enabled());
    page.set_event_log(true);
    let trace = page.trace_events();
    drop(trace);
    key(&mut page, User::FIRST);
    assert_eq!(
        page.events().len(),
        1,
        "closing an inspector must not turn off the app log"
    );
}

#[test]
fn histories_are_bounded_independent_pausable_and_clearable() {
    let mut page = page();
    let a = page.trace_events();
    let b = page.trace_events();
    a.set_paused(true);
    for _ in 0..TRACE_CAPACITY + 7 {
        key(&mut page, User::FIRST);
    }
    assert!(snapshot(&a).records.is_empty());
    let full = snapshot(&b);
    assert_eq!(full.records.len(), TRACE_CAPACITY);
    assert_eq!(full.discarded, 7);
    assert_eq!(full.records[0].sequence, 7);
    assert!(b.snapshot_since(Some(full.revision)).is_none());
    b.clear();
    assert_eq!(snapshot(&b).discarded, 0);
    assert!(snapshot(&b).records.is_empty());
    a.set_paused(false);
    key(&mut page, User::FIRST);
    assert_eq!(snapshot(&a).records.len(), 1, "resuming does not replay");
    assert_eq!(snapshot(&b).records[0].sequence, (TRACE_CAPACITY + 7) as u64);
    drop(a);
    drop(b);
    page.update(viewport());
    assert!(page.events.traces.is_empty());
}

#[test]
fn users_removed_targets_and_large_payloads_keep_safe_snapshots() {
    let mut page = page();
    let node = page.element_by_id("b").unwrap();
    let user = User::new(2).unwrap();
    page.focus(user, Some(node), FocusFrom::Script);
    page.set_event_log(true);
    let trace = page.trace_events();
    let text = "é".repeat(1000);
    page.input(user, Input::Text(&text));
    assert!(matches!(&page.events()[0].kind, EventKind::Text { text, .. } if text.chars().count() == 1000));
    page.remove(node).unwrap();
    let new = page
        .create_element(page.body().unwrap(), None, "button", &[("id", "new")])
        .unwrap();
    assert_ne!(node, new);
    let snap = snapshot(&trace);
    assert_eq!(snap.records[0].element, Some(node));
    assert_eq!(&*snap.records[0].selector, "button#b");
    assert!(snap.records[0].truncated);
    assert!(matches!(&snap.records[0].event, TraceEvent::Input(e)
        if e.user == user && matches!(&e.kind, EventKind::Text { text, .. } if text.chars().count() == 256)));
    let other = Document::from_html("new.html", "<button id=b>B</button>");
    assert!(!trace.is_for(&other));
    std::thread::scope(|scope| {
        scope
            .spawn(|| assert_eq!(snapshot(&trace).records.len(), 1))
            .join()
            .unwrap();
    });
    fn send<T: Send>() {}
    send::<Document>();
    send::<EventTrace>();
}

#[test]
fn animation_notifications_survive_updates_and_do_not_enable_app_events() {
    let mut page = Document::from_html("animations.html", "<body><div id=a></div></body>");
    page.set_event_log(false);
    let trace = page.trace_events();
    page.set_stylesheet(
        "anim.css",
        "@keyframes fade { from { opacity:0 } to { opacity:1 } } #a { animation: fade 1s linear 2; }",
    );
    for time in [0.0, 1.0, 2.0, 3.0] {
        page.set_time(time);
        page.update(viewport());
        assert!(page.animation_events().is_empty());
    }
    let kinds: Vec<_> = snapshot(&trace)
        .records
        .iter()
        .filter_map(|r| match &r.event {
            TraceEvent::Animation(e) => Some(e.kind),
            _ => None,
        })
        .collect();
    assert_eq!(
        kinds,
        [
            crate::document::AnimationEventKind::Start,
            crate::document::AnimationEventKind::Iteration,
            crate::document::AnimationEventKind::End
        ]
    );
    page.set_event_log(true);
    assert!(page.animation_events().is_empty());
    drop(trace);
    page.set_time(4.0);
    page.set_attr(page.element_by_id("a").unwrap(), "style", Some("animation:none"));
    page.update(viewport());
    page.set_attr(
        page.element_by_id("a").unwrap(),
        "style",
        Some("animation:fade 2s linear infinite"),
    );
    page.update(viewport());
    assert!(!page.animation_events().is_empty());
}

#[test]
fn attaching_during_an_animation_does_not_replay_its_start_and_captures_cancel() {
    let mut page = Document::from_html(
        "animation.html",
        "<style>@keyframes spin {from {opacity:0} to {opacity:1}} #a {animation:spin 10s linear}</style><div id=a></div>",
    );
    page.update(viewport());
    page.set_time(1.0);
    let trace = page.trace_events();
    page.update(viewport());
    assert!(snapshot(&trace).records.is_empty());
    page.set_attr(page.element_by_id("a").unwrap(), "style", Some("animation:none"));
    page.update(viewport());
    let snap = snapshot(&trace);
    assert_eq!(snap.records.len(), 1);
    assert!(
        matches!(&snap.records[0].event, TraceEvent::Animation(e) if e.kind == crate::document::AnimationEventKind::Cancel)
    );
}

#[test]
fn animation_observers_and_application_log_have_independent_join_times() {
    let mut page = Document::from_html(
        "joining.html",
        "<style>@keyframes fade {from {opacity:0} to {opacity:1}} #a {animation:fade 2s linear 2s infinite}</style><div id=a></div>",
    );
    page.set_event_log(false);
    page.update(viewport());
    let early = page.trace_events();
    page.set_time(3.0);
    page.set_event_log(true);
    let late = page.trace_events();
    page.update(viewport());
    assert!(
        page.animation_events().is_empty(),
        "enabling the app log joins at the current phase"
    );
    assert!(
        snapshot(&late).records.is_empty(),
        "a late observer does not replay the start"
    );
    assert!(
        matches!(&snapshot(&early).records[0].event, TraceEvent::Animation(e) if e.kind == crate::document::AnimationEventKind::Start)
    );
    page.set_event_log(false);
    page.set_time(5.0);
    page.set_event_log(true);
    page.update(viewport());
    assert!(
        page.animation_events().is_empty(),
        "toggling the app log does not reset either observer"
    );
    assert_eq!(snapshot(&early).records.len(), 2);
    assert_eq!(snapshot(&late).records.len(), 1);
    let revision = snapshot(&early).revision;
    page.frame(viewport());
    assert!(
        early.snapshot_since(Some(revision)).is_none(),
        "fresh comparison frames do not record events"
    );
    page.set_time(6.0);
    page.update(viewport());
    assert_eq!(page.animation_events().len(), 1);
    assert_eq!(snapshot(&early).records.len(), 3);
    assert_eq!(snapshot(&late).records.len(), 2);
}
