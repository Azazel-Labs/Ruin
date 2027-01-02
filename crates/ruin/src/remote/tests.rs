use super::*;
use crate::document::{Document, Viewport};
use crate::render::CostSource;
use crate::render::capture::FrameCapture;

use std::io;

const VIEW: Viewport = Viewport {
    width: 320.0,
    height: 200.0,
    auto_height: false,
};

fn page() -> Document {
    Document::from_html(
        "hud.html",
        r#"<style>
            body { background: linear-gradient(teal, navy); color: white; margin: 0 }
            #bar { width: 120px; height: 12px; background: red; box-shadow: 0 0 20px red }
        </style><body><h1>Health</h1><div id="bar"></div><p>Ammunition <b>12</b> of 48</p></body>"#,
    )
}

/// An app that shows pages, and a viewer of it.
struct Both {
    device: Device,
    viewer: Viewer,
    pages: Vec<(&'static str, Document)>,
}

impl Both {
    fn new(device: impl Link + 'static, viewer: impl Link + 'static) -> Both {
        Both {
            device: Device::new("Test", device),
            viewer: Viewer::new(viewer, None),
            pages: vec![("hud", page())],
        }
    }

    fn frame(&mut self) -> Vec<ViewerEvent> {
        for (name, page) in &mut self.pages {
            page.update(VIEW);
            self.device.follow(name, page, PageFrame::new(1.0));
        }
        self.device.poll();
        self.viewer.poll()
    }

    /// Frames until something comes of them that `wanted` picks.
    fn until<T>(&mut self, wanted: impl Fn(ViewerEvent) -> Option<T>) -> T {
        for _ in 0..5000 {
            if let Some(found) = self.frame().into_iter().find_map(&wanted) {
                return found;
            }
            std::thread::yield_now();
        }
        panic!("it never came");
    }

    fn connect(&mut self) {
        self.until(|e| matches!(e, ViewerEvent::Connected).then_some(()));
    }

    fn capture(&mut self) -> FrameCapture {
        let page = self.viewer.pages()[0].id;
        let asked = self.viewer.capture(page);
        self.until(|e| match e {
            ViewerEvent::Captured { ask, capture, .. } => {
                assert_eq!(ask, asked);
                Some(*capture)
            }
            _ => None,
        })
    }
}

#[test]
fn a_device_says_what_it_is_and_shows() {
    let (a, b) = pipe();
    let mut both = Both::new(a, b);
    both.pages.push(("menu", page()));
    assert_eq!(both.viewer.device(), None);
    both.connect();
    let info = both.viewer.device().unwrap().clone();
    assert_eq!((info.app.as_str(), info.protocol), ("Test", PROTOCOL));
    assert_eq!(info.ruin, env!("CARGO_PKG_VERSION"));
    assert!(info.can.has(Abilities::CAPTURE));
    let names: Vec<_> = info.pages.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["hud", "menu"]);
    assert_eq!((info.pages[0].size, info.pages[0].scale), ((320.0, 200.0), 1.0));
    // A page that goes is taken off the viewer's list, and what's asked of it fails.
    both.pages.pop();
    both.device.forget("menu");
    both.until(|e| matches!(e, ViewerEvent::Pages).then_some(()));
    assert_eq!(both.viewer.pages().len(), 1);
    let asked = both.viewer.capture(info.pages[1].id);
    let why = both.until(|e| match e {
        ViewerEvent::Failed { ask, why } if ask == asked => Some(why),
        _ => None,
    });
    assert_eq!(why, "there's no such page");
}

/// The frame that arrives is the one captured there: the same bytes saved, so the same picture, findings and draws.
#[test]
fn a_captured_frame_arrives_whole() {
    let (a, b) = pipe();
    let mut both = Both::new(a, b);
    both.connect();
    let bar = both.pages[0].1.element_by_id("bar").unwrap();
    both.pages[0].1.set_attr(bar, "style", Some("width: 60px"));
    let got = both.capture();
    let here = FrameCapture::current(&mut both.pages[0].1, 1.0).unwrap();
    assert_eq!(got.render().pixels, here.render().pixels);
    assert_eq!(got.table, here.table);
    assert!(got.page.detail.is_some(), "it says what the update touched");
    let e = got.page.elements.iter().find(|e| e.label == "div#bar").unwrap();
    let written: Vec<_> = e.declarations.iter().map(|d| d.property.as_str()).collect();
    assert!(written.contains(&"box-shadow"), "{written:?}");
    assert_eq!(FrameCapture::load(&got.save()).unwrap().save(), got.save());
}

/// A big frame goes out a little each frame, and what's short isn't held up by it.
#[test]
fn a_big_frame_takes_many_small_sends() {
    let (a, b) = pipe();
    let mut both = Both::new(a, b);
    both.device.set_budget(400);
    both.connect();
    let page = both.viewer.pages()[0].id;
    let captured = both.viewer.capture(page);
    let (mut frames, mut nothing) = (0, None);
    loop {
        frames += 1;
        if frames == 6 {
            nothing = Some((both.viewer.capture(99), frames));
        }
        let mut done = false;
        for e in both.frame() {
            match e {
                ViewerEvent::Captured { ask, .. } => done = ask == captured,
                ViewerEvent::Failed { ask, .. } => {
                    let (asked, at) = nothing.unwrap();
                    assert_eq!(ask, asked);
                    assert!(frames - at < 5 && both.viewer.progress().is_some());
                }
                other => panic!("{other:?}"),
            }
        }
        if done {
            break;
        }
        assert!(frames < 5000);
    }
    assert!(frames > 20, "it came in {frames} frames");
}

/// A link that loses or damages bytes now and then.
struct Bad<L> {
    link: L,
    seed: u32,
    /// Bytes there are for each lost or damaged one.
    each: u32,
}

impl<L: Link> Link for Bad<L> {
    fn send(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for (i, &b) in bytes.iter().enumerate() {
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let sent = match (self.seed >> 8) % (2 * self.each) {
                0 => 1,
                1 => self.link.send(&[b ^ 4])?,
                _ => self.link.send(&[b])?,
            };
            if sent == 0 {
                return Ok(i);
            }
        }
        Ok(bytes.len())
    }

    fn receive(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.link.receive(into)
    }
}

#[test]
fn a_link_that_loses_bytes_still_shows_the_frame() {
    let (a, b) = pipe();
    let bad = |link, seed| Bad { link, seed, each: 4000 };
    let mut both = Both::new(bad(a, 7), bad(b, 11));
    both.device.set_budget(8192);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let mut asked = None;
    loop {
        assert!(std::time::Instant::now() < end, "it never came");
        for e in both.frame() {
            match e {
                ViewerEvent::Connected => asked = Some(both.viewer.capture(both.viewer.pages()[0].id)),
                ViewerEvent::Captured { ask, capture, .. } => {
                    assert_eq!((Some(ask), capture.size), (asked, (320, 200)));
                    assert!(both.viewer.lost() > 0, "nothing was lost on the way");
                    return;
                }
                other => panic!("{other:?}"),
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn tcp(host: TcpHost, code: Option<&str>) -> (Device, Viewer) {
    let port = host.address().unwrap().port();
    let device = Device::new("Test", host);
    let link = TcpLink::connect(&format!("127.0.0.1:{port}")).unwrap();
    (device, Viewer::new(link, code))
}

#[test]
fn a_frame_goes_over_tcp() {
    let (device, viewer) = tcp(TcpHost::here(0).unwrap(), None);
    assert_eq!(device.code(), None);
    let mut both = Both {
        device,
        viewer,
        pages: vec![("hud", page())],
    };
    both.connect();
    let got = both.capture();
    let here = FrameCapture::current(&mut both.pages[0].1, 1.0).unwrap();
    assert_eq!(got.render().pixels, here.render().pixels);
}

fn refused(both: &mut Both) -> Refusal {
    both.until(|e| match e {
        ViewerEvent::Refused(why) => Some(why),
        ViewerEvent::Connected => panic!("it was let in"),
        _ => None,
    })
}

/// The guide has a viewer connect to `192.168.1.20:7878`: IPv6 alone, which is all one socket hears on Windows, refuses it.
#[test]
fn a_network_link_is_heard_at_both_kinds_of_address() {
    if cfg!(windows) && std::env::var_os("CI").is_none() {
        // Listening to a network has Windows ask about its firewall, on the screen of whoever runs this.
        return;
    }
    let mut host = TcpHost::network(0).unwrap();
    assert!(host.is_open_to_others());
    let port = host.address().unwrap().port();
    let mut hears = |address: &str| {
        let mut link = TcpLink::connect(&format!("{address}:{port}")).unwrap();
        link.send(b"hello").unwrap();
        let mut got = [0; 8];
        let heard = (0..500).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(1));
            host.receive(&mut got).unwrap() > 0
        });
        assert!(heard && got.starts_with(b"hello"), "{address}");
        host.hang_up();
    };
    hears("127.0.0.1");
    // Not every machine has IPv6.
    if std::net::TcpListener::bind("[::1]:0").is_ok() {
        hears("[::1]");
    }
}

/// What decides whether a device asks for a code, without listening to a network.
#[test]
fn only_this_devices_own_addresses_need_no_code() {
    let here = |ip: &str| tcp::is_here(ip.parse().unwrap());
    for ip in ["127.0.0.1", "127.8.0.1", "::1", "::ffff:127.0.0.1"] {
        assert!(here(ip), "{ip}");
    }
    for ip in ["0.0.0.0", "::", "192.168.1.20", "::ffff:192.168.1.20"] {
        assert!(!here(ip), "{ip}");
    }
}

/// On a network the device shows a code, says nothing of its pages without it, and stops listening to guesses.
#[test]
fn a_network_link_takes_the_code_the_device_shows() {
    let host = TcpHost::here(0).unwrap().pretend_open();
    let port = host.address().unwrap().port();
    let (device, viewer) = tcp(host, None);
    let code = device.code().unwrap().to_owned();
    let mut both = Both {
        device,
        viewer,
        pages: vec![("hud", page())],
    };
    let again = |both: &mut Both, code: &str| {
        let link = TcpLink::connect(&format!("127.0.0.1:{port}")).unwrap();
        both.viewer = Viewer::new(link, Some(code));
    };
    assert_eq!(refused(&mut both), Refusal::NeedsCode);
    assert!(both.viewer.is_closed() && both.viewer.pages().is_empty());
    for _ in 0..GUESSES {
        assert!(!both.device.is_locked());
        again(&mut both, "222-222");
        assert_eq!(refused(&mut both), Refusal::WrongCode);
    }
    assert!(both.device.is_locked());
    again(&mut both, &code);
    assert_eq!(refused(&mut both), Refusal::Locked);
    both.device.renew_code();
    let code = both.device.code().unwrap().to_lowercase().replace('-', "");
    again(&mut both, &code);
    both.connect();
    both.capture();
}

/// What isn't a viewer (a browser made to post to the port, say) is let go at its first byte, and one viewer at a time
/// is answered.
#[test]
fn others_are_turned_away() {
    use std::io::{Read as _, Write as _};
    let host = TcpHost::here(0).unwrap();
    let port = host.address().unwrap().port();
    let mut device = Device::new("Test", host);
    let mut web = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    web.write_all(b"POST / HTTP/1.1\r\n\r\n").unwrap();
    // A real hello after it changes nothing.
    let hello = message::Ask::Hello {
        protocol: PROTOCOL,
        code: None,
    };
    let mut out = packet::Channel::new(1000);
    out.push(hello.write(1));
    let mut link = Kept(Vec::new());
    out.flush(&mut link, 1000, 1000).unwrap();
    web.write_all(&link.0).unwrap();
    web.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
    for _ in 0..50 {
        device.poll();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(!device.is_connected());
    let mut answer = Vec::new();
    // Closed or reset, with nothing said.
    _ = web.read_to_end(&mut answer);
    assert_eq!(answer, b"");

    let connect = || Viewer::new(TcpLink::connect(&format!("127.0.0.1:{port}")).unwrap(), None);
    let mut both = Both {
        device,
        viewer: connect(),
        pages: vec![("hud", page())],
    };
    both.connect();
    let first = std::mem::replace(&mut both.viewer, connect());
    let why = both.until(|e| match e {
        ViewerEvent::Closed(why) => Some(why),
        _ => None,
    });
    assert!(why.contains("another viewer"), "{why}");
    // The first is still there, and when it goes the next is heard.
    assert!(both.device.is_connected());
    drop(first);
    for _ in 0..50 {
        both.device.poll();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(!both.device.is_connected());
    both.viewer = connect();
    both.connect();
}

struct Kept(Vec<u8>);

impl Link for Kept {
    fn send(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn receive(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }

    fn is_reliable(&self) -> bool {
        true
    }
}

#[test]
fn another_version_is_told_so() {
    let (a, mut b) = pipe();
    let mut device = Device::new("Test", a);
    let mut out = packet::Channel::new(1000);
    let ask = message::Ask::Hello {
        protocol: PROTOCOL + 1,
        code: Some("whatever that version says".into()),
    };
    out.push(ask.write(1));
    out.flush(&mut b, 1000, 1000).unwrap();
    device.poll();
    assert!(!device.is_connected());
    out.fill(&mut b, 1000).unwrap();
    let bytes = out.next(true).unwrap().unwrap();
    let Ok((1, Some(message::Tell::Refused(why)))) = message::Tell::read(&bytes) else {
        panic!("{bytes:?}");
    };
    let ruin = env!("CARGO_PKG_VERSION").to_owned();
    assert_eq!(why, Refusal::Protocol { device: PROTOCOL, ruin });
}

/// Idle, it asks nothing of the app; asked, it wants a frame until it answered.
#[test]
fn it_wants_a_frame_only_while_asked() {
    let (a, b) = pipe();
    let mut both = Both::new(a, b);
    assert!(!both.device.wants_frame());
    both.connect();
    assert!(!both.device.wants_frame());
    let page = both.viewer.pages()[0].id;
    both.viewer.capture(page);
    both.viewer.poll();
    both.device.poll();
    assert!(both.device.wants_frame());
    both.until(|e| matches!(e, ViewerEvent::Captured { .. }).then_some(()));
    assert!(!both.device.wants_frame());
}

/// Bytes changed at random places, as many ways as there are `seeds`.
fn spoiled(bytes: &[u8], seeds: u64) -> impl Iterator<Item = Vec<u8>> {
    (1..=seeds).map(move |seed| {
        let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as usize
        };
        let mut b = bytes.to_vec();
        for _ in 0..1 + next() % 3 {
            let i = next() % b.len();
            b[i] = next() as u8;
        }
        if next().is_multiple_of(4) {
            b.truncate(next() % (b.len() + 1));
        }
        b
    })
}

#[test]
fn messages_that_make_no_sense_are_refused_not_choked_on() {
    use super::message::{self, Ask, Tell};
    let mut page = page();
    page.update(VIEW);
    let bar = page.element_by_id("bar").unwrap();
    let list = page.current().unwrap().display_list.clone();
    let costs = crate::render::FrameCosts::of_list(&list, page.engine_mut());
    let report = crate::render::FrameReport::of(&page, &costs, CostSource::List, 10);
    let (lines, problems) = (crate::outline::outline(&page), vec!["error a: b".to_owned()]);
    let details = crate::outline::details(&page, bar);
    let told = [
        message::frames(1, 1, 0, &[report]),
        message::elements(2, 1, &lines, &problems, Some(bar)),
        message::element(3, 1, Some(bar), &details),
    ];
    let mut wrong = 0;
    for bytes in &told {
        assert!(matches!(Tell::read(bytes), Ok((_, Some(_)))));
        for b in spoiled(bytes, 3000) {
            wrong += usize::from(Tell::read(&b).is_err());
        }
    }
    assert!(wrong > 1000, "{wrong}");
    let ask = Ask::Watch(Watch {
        page: 1,
        frames: true,
        costs: 20,
        elements: true,
        element: Some(bar),
        mark: true,
        cascade: Some(CascadeAsk {
            property: "color".to_owned(),
            ..CascadeAsk::default()
        }),
        motion: true,
        events: true,
    });
    assert_eq!(Ask::read(&ask.write(7)).unwrap(), (7, Some(ask.clone())));
    for b in spoiled(&ask.write(7), 3000) {
        _ = Ask::read(&b);
    }
}

/// A shape that isn't at any place, or is endless, can take forever to draw: the frame isn't taken.
#[test]
fn a_frame_with_shapes_of_no_size_is_refused() {
    for (wrong, taken) in [
        (200.0f32, true),
        (f32::NAN, false),
        (f32::INFINITY, false),
        (-1e30, false),
    ] {
        let (a, b) = pipe();
        let mut both = Both::new(a, b);
        both.connect();
        let mut capture = both.pages[0].1.capture_page(1.0).unwrap();
        let fill = capture.list.list.cmds.iter_mut().find_map(|c| match c {
            crate::paint::Cmd::Fill { shape, .. } => Some(shape),
            _ => None,
        });
        fill.unwrap().rect.w = wrong;
        let mut w = crate::paint::capture::Writer::new();
        capture.write(&mut w);
        let read = viewer::read_capture(crate::render::capture::CAPTURE_VERSION, &w.bytes);
        assert_eq!(read.is_ok(), taken, "{wrong}: {:?}", read.err());
    }
}
