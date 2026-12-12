//! Exercises the real window-event-loop timer and the production page-thread bridge without a GPU/window.

use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

use sprig_document::{Document, ScreenDensity};
use winit::event_loop::{EventLoop, EventLoopProxy};

use crate::input::Input;
use crate::pipeline::{Frame, HostEvent, Piped, ToPage, page_thread};
use crate::{Options, Page, RepaintHandle};

struct ExitOnDrop(EventLoopProxy<HostEvent>);
impl Drop for ExitOnDrop {
    fn drop(&mut self) {
        _ = self.0.send_event(HostEvent::Closed);
    }
}

#[test]
#[ignore = "requires a native window system (Xvfb is sufficient on Linux)"]
fn repaint_deadlines_wake_the_real_event_loop_and_update_an_idle_page() {
    let mut builder = EventLoop::<HostEvent>::with_user_event();
    #[cfg(windows)]
    winit::platform::windows::EventLoopBuilderExtWindows::with_any_thread(&mut builder, true);
    #[cfg(target_os = "linux")]
    {
        winit::platform::x11::EventLoopBuilderExtX11::with_x11(&mut builder);
        winit::platform::x11::EventLoopBuilderExtX11::with_any_thread(&mut builder, true);
    }
    let event_loop = builder.build().expect("native event loop");
    let repaint = RepaintHandle::new();
    let proxy = event_loop.create_proxy();
    let binding = repaint
        .bind(move || {
            _ = proxy.send_event(HostEvent::Repaint);
        })
        .unwrap();
    let (inbox, receive) = mpsc::channel();
    let (frames, receive_frames) = mpsc::channel::<Box<Frame>>();
    let (updated, receive_updates) = mpsc::channel();
    let value = Arc::new(AtomicUsize::new(0));
    let app_value = value.clone();
    let page = std::thread::spawn(move || {
        let mut page = Page::new(
            PathBuf::from("repaint-test"),
            Options {
                event_driven: true,
                ..Options::default()
            },
            Document::from_html("repaint-test", "<div id='value'>0</div>"),
        );
        page.watched.clear();
        page.make = Some(Box::new(move |doc| {
            let node = doc.element_by_id("value").unwrap();
            Box::new(move |doc, _| {
                let value = app_value.load(Ordering::Acquire);
                doc.set_text(node, &value.to_string());
                updated.send(value).unwrap();
            })
        }));
        page.input(Input::Resized {
            size: (320, 100),
            scale: 1.0,
            density: ScreenDensity::UNKNOWN,
        });
        page_thread(page, &receive, &frames);
    });
    let requests = repaint.clone();
    let back = inbox.clone();
    let closed = ExitOnDrop(event_loop.create_proxy());
    let worker = std::thread::spawn(move || {
        let _closed = closed;
        let frame = receive_frames
            .recv_timeout(Duration::from_secs(10))
            .expect("initial frame");
        assert_eq!(receive_updates.recv().unwrap(), 0);
        back.send(ToPage::Spare(frame)).unwrap();
        value.store(1, Ordering::Release);
        let deadline = Instant::now() + Duration::from_millis(100);
        assert!(requests.request_at(deadline));
        assert!(
            matches!(
                receive_frames.recv_timeout(Duration::from_millis(20)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "a future deadline must not render immediately"
        );
        let frame = receive_frames
            .recv_timeout(Duration::from_secs(10))
            .expect("deadline frame");
        assert!(Instant::now() >= deadline, "the OS timer must honor the deadline");
        assert_eq!(receive_updates.recv().unwrap(), 1);
        assert!(frame.delta.is_full() || frame.delta.splice().is_some() || !frame.delta.ranges().is_empty());
        back.send(ToPage::Spare(frame)).unwrap();
        value.store(2, Ordering::Release);
        assert!(requests.request());
        let frame = receive_frames
            .recv_timeout(Duration::from_secs(10))
            .expect("background wake frame");
        assert_eq!(receive_updates.recv().unwrap(), 2);
        back.send(ToPage::Spare(frame)).unwrap();
        assert!(
            matches!(
                receive_frames.recv_timeout(Duration::from_millis(20)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "the page must settle back to sleep"
        );
    });
    let mut driver = Piped {
        proxy: event_loop.create_proxy(),
        repaint: Some(repaint.clone()),
        page: None,
        window: None,
        inbox: Some(inbox),
        threads: vec![page],
        error: None,
    };
    let result = event_loop.run_app(&mut driver);
    driver.stop();
    worker.join().unwrap();
    result.unwrap();
    assert!(driver.error.is_none(), "{:?}", driver.error);
    drop(binding);
    assert!(!repaint.request(), "a closed host rejects further work");
}
