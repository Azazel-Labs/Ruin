
use super::*;
use crate::remote::{Listen, TcpLink, Viewer, ViewerEvent};

/// A page in a window that sleeps when idle is woken by what's asked of it.
/// Nobody can look into an app that didn't ask for it, and one that did is heard on this computer alone unless it asks
/// for more.
#[test]
fn an_app_isnt_heard_unless_it_says_so() {
    assert!(Options::default().remote.is_none());
    let host = Listen::Here(0).host().unwrap();
    assert!(host.address().unwrap().ip().is_loopback());
}

#[test]
fn a_viewer_captures_an_idle_page() {
    let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let options = Options {
        remote: Some(Listen::Here(port)),
        event_driven: true,
        ..Options::default()
    };
    let doc = Document::from_html("hud.html", "<body><button>Play</button></body>");
    let mut page = Page::new(PathBuf::from("pages/hud.html"), options, doc);
    page.watched.clear();
    page.input(Input::Resized {
        size: (600, 300),
        scale: 1.5,
        density: ScreenDensity::UNKNOWN,
    });
    let frame = |page: &mut Page| {
        page.redraw = false;
        let damage = page.update(&mut None);
        page.record_remote(damage != Damage::None);
        page.doc.give_back_damage(damage);
    };
    frame(&mut page);
    assert!(page.needs_poll() && !page.needs_frame());
    let mut viewer = Viewer::new(TcpLink::connect(&format!("127.0.0.1:{port}")).unwrap(), None);
    for _ in 0..2000 {
        for event in viewer.poll() {
            match event {
                ViewerEvent::Connected => {
                    let shown = &viewer.pages()[0];
                    assert_eq!((shown.name.as_str(), shown.scale), ("hud.html", 1.5));
                    assert_eq!(viewer.device().unwrap().app, "hud.html");
                    _ = viewer.capture(shown.id);
                }
                ViewerEvent::Captured { capture, .. } => {
                    assert_eq!(capture.size.0, 600);
                    return;
                }
                other => panic!("{other:?}"),
            }
        }
        // As the host's loops do.
        page.poll_files();
        if page.needs_frame() {
            frame(&mut page);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("the frame never came");
}
