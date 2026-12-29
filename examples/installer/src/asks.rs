//! The page's line to the worker: root's, over its socket, when there's one, or else one in this program, so the
//! page can be worked on in a window on any system.

use std::sync::mpsc::{self, Receiver, Sender};

use ruin::window::RepaintHandle;

use crate::work::{self, News, Plan};

/// Where root's worker listens, unless `INSTALLER_SOCKET` says elsewhere.
pub const SOCKET: &str = "/run/installer/socket";

pub enum Heard {
    /// Root's worker is there.
    Root,
    News(News),
}

/// Starts talking to a worker on threads of its own. Each thing heard draws the page again, which otherwise sleeps.
pub fn connect(repaint: RepaintHandle) -> (Sender<Plan>, Receiver<Heard>) {
    let (ask, plans) = mpsc::channel::<Plan>();
    let (tell, news) = mpsc::channel();
    let tell = move |heard: Heard| {
        _ = tell.send(heard);
        repaint.request();
    };
    #[cfg(unix)]
    let plans = match unix::connect(plans, tell.clone()) {
        Ok(()) => return (ask, news),
        Err(plans) => plans,
    };
    std::thread::spawn(move || {
        for disk in work::disks() {
            tell(Heard::News(News::Disk(disk)));
        }
        for plan in plans {
            let done = work::install(&plan, &std::env::temp_dir(), &mut |n| tell(Heard::News(n)));
            if let Err(why) = done {
                tell(Heard::News(News::Failed(why)));
            }
        }
    });
    (ask, news)
}

#[cfg(unix)]
mod unix {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;

    use super::*;

    /// Gives `plans` back when there's no worker to send them to.
    pub(super) fn connect(plans: Receiver<Plan>, tell: impl Fn(Heard) + Send + 'static) -> Result<(), Receiver<Plan>> {
        let path = std::env::var("INSTALLER_SOCKET").unwrap_or_else(|_| SOCKET.into());
        let ends = UnixStream::connect(&path).and_then(|s| Ok((s.try_clone()?, s)));
        let (from, mut to) = match ends {
            Ok(ends) => ends,
            Err(e) => {
                eprintln!("no worker on {path} ({e}): the page does the work itself");
                return Err(plans);
            }
        };
        std::thread::spawn(move || {
            for plan in plans {
                if writeln!(to, "{}", plan.line()).is_err() {
                    return;
                }
            }
        });
        std::thread::spawn(move || {
            tell(Heard::Root);
            for line in BufReader::new(from).lines().map_while(Result::ok) {
                if let Some(news) = News::read(&line) {
                    tell(Heard::News(news));
                }
            }
            let gone = "The part that installs stopped. Restart to try again.".to_owned();
            tell(Heard::News(News::Failed(gone)));
        });
        Ok(())
    }
}
