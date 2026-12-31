//! The window's page answering a viewer on another computer, or in another program: see [`crate::remote`].

use super::*;
use crate::document::RenderNote;
use crate::remote::{Device, PageFrame};

impl Page {
    /// Starts listening where [`Options::remote`] says, once, and says where.
    pub(super) fn listen(&mut self) {
        let Some(at) = self.options.remote.take() else { return };
        let app = self.options.title.clone().unwrap_or_else(|| self.name());
        match at.host() {
            Ok(host) => {
                let port = host.address().map_or(0, |a| a.port());
                let device = Device::new(&app, host);
                match device.code() {
                    Some(code) => eprintln!(
                        "this page can be inspected from other computers: `ruin inspect <this one's address>:{port} \
                         --code {code}`"
                    ),
                    None => eprintln!("this page can be inspected from this device: `ruin inspect 127.0.0.1:{port}`"),
                }
                self.app.remote = Some(device);
            }
            Err(e) => eprintln!("can't listen for `ruin inspect`: {e}"),
        }
    }

    /// Answers the viewer after the page's update, which `changed` it or not.
    pub(super) fn record_remote(&mut self, changed: bool) {
        self.listen();
        let name = self.name();
        let Some(device) = &mut self.app.remote else { return };
        device.follow(&name, &mut self.doc, PageFrame::new(self.scale).with_changed(changed));
        device.poll();
    }

    /// Hears the viewer while the page has no frame to make: what it asks for may need one.
    pub(super) fn poll_remote(&mut self) {
        if let Some(device) = &mut self.app.remote {
            device.poll();
        }
    }

    /// Tells the viewer what the renderer did with the page's update `frame`.
    pub(super) fn note_remote(&mut self, frame: u64, note: RenderNote) {
        let name = self.name();
        if let Some(device) = &mut self.app.remote {
            device.note_render(&name, &self.doc, frame, note);
        }
    }

    /// Whether the viewer waits for a frame.
    pub(super) fn remote_waits(&self) -> bool {
        self.app.remote.as_ref().is_some_and(Device::wants_frame)
    }

    /// Whether a viewer's here, to be told what the renderer did with the page's frames.
    pub(super) fn remote_watches(&self) -> bool {
        self.app.remote.as_ref().is_some_and(Device::is_connected)
    }

    fn name(&self) -> String {
        self.path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
    }
}

#[cfg(test)]
mod tests {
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
}
