
use super::*;
use std::sync::mpsc;

#[test]
fn deadlines_coalesce_and_input_frames_do_not_consume_future_timers() {
    let repaint = RepaintHandle::new();
    let now = Instant::now();
    let early = now + Duration::from_secs(1);
    let late = now + Duration::from_secs(3);
    assert!(repaint.request_at(late)); // Before the window opens.
    let (send, receive) = mpsc::channel();
    let _binding = repaint
        .bind(move || {
            send.send(()).unwrap();
        })
        .unwrap();
    receive.try_recv().unwrap();
    assert!(repaint.request_at(early));
    assert!(receive.try_recv().is_err(), "coalesce notifications already in flight");
    repaint.acknowledge();
    assert_eq!(repaint.deadline(), Some(early));
    assert!(!repaint.take_due(now), "input arriving early must preserve the timer");
    assert!(repaint.request_at(late));
    assert_eq!(repaint.deadline(), Some(early));
    assert!(repaint.take_due(early));
    assert_eq!(repaint.deadline(), None);
    assert!(!repaint.take_due(late), "consume each request once");
    assert!(repaint.request_at(late));
    receive.try_recv().unwrap();
}

#[test]
fn background_requests_wake_once_and_disconnect_on_close() {
    let repaint = RepaintHandle::new();
    let (send, receive) = mpsc::channel();
    let binding = repaint
        .bind(move || {
            send.send(()).unwrap();
        })
        .unwrap();
    assert!(repaint.bind(|| {}).is_err(), "a second host cannot steal the handle");
    let worker = repaint.clone();
    std::thread::spawn(move || {
        for _ in 0..100 {
            assert!(worker.request());
        }
    })
    .join()
    .unwrap();
    receive.try_recv().unwrap();
    assert!(receive.try_recv().is_err());
    repaint.acknowledge();
    assert!(repaint.take_due(Instant::now()));
    assert_eq!(repaint.deadline(), None);
    drop(binding);
    assert!(!repaint.request());
    assert!(!repaint.request_after(Duration::from_secs(1)));
    assert_eq!(repaint.deadline(), None);
}
