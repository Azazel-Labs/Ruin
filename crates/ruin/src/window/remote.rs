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
mod tests;
