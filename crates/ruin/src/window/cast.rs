//! The window's page shown in browsers as well: see [`crate::cast`].

use super::*;

impl Page {
    /// Starts listening where [`Options::cast`] says, once, and says where.
    fn cast(&mut self) {
        let Some(at) = self.options.cast.take() else { return };
        match at.host() {
            Ok(mut host) => {
                eprintln!(
                    "this page is at {} for a browser source in OBS, or a browser",
                    host.url()
                );
                // Its own pictures and fonts are beside it. A page built from code has none.
                if self.path.is_file() {
                    let folder = self.path.parent().filter(|p| !p.as_os_str().is_empty());
                    _ = host.add_folder(folder.unwrap_or(Path::new(".")));
                }
                self.app.cast = Some(host);
            }
            Err(e) => eprintln!("can't show this page to browsers: {e}"),
        }
    }

    /// Tells the viewers what changed, after the page's update.
    pub(super) fn record_cast(&mut self) {
        self.cast();
        if let Some(host) = &mut self.app.cast {
            host.frame(&mut self.doc);
        }
    }

    /// Hears the viewers while the page has no frame to make.
    pub(super) fn poll_cast(&mut self) {
        if self.app.cast.as_ref().is_some_and(|_| self.doc.current().is_some()) {
            self.record_cast();
        }
    }
}
