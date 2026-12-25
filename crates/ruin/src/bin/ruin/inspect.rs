//! `ruin inspect`: the inspector on a page an app on another device shows; and `ruin capture --from`, one frame of it.

#[cfg(not(feature = "remote"))]
pub(crate) use off::{capture, listen, run};
#[cfg(feature = "remote")]
pub(crate) use on::{capture, listen, run};

/// Who may look into what `ruin view` shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Who {
    /// This computer (`--remote`).
    Here,
    /// Others too (`--remote-network`).
    Network,
}

/// A build without the feature says how to get one that has it.
#[cfg(not(feature = "remote"))]
mod off {
    use crate::Args;

    const WHY: &str = "this `ruin` was built without remote inspection: \
                       `cargo install ruin --features cli,inspector,remote` has it";

    pub(crate) fn run(_: &Args) -> Result<(), String> {
        Err(WHY.into())
    }

    pub(crate) fn capture(_: &str, _: &Args) -> Result<ruin::render::capture::FrameCapture, String> {
        Err(WHY.into())
    }

    pub(crate) fn listen(_: &mut ruin::window::Options, _: super::Who, _: Option<u16>) -> Result<(), String> {
        Err(WHY.into())
    }
}

#[cfg(feature = "remote")]
mod on {
    use std::time::{Duration, Instant};

    use ruin::remote::{Listen, PORT, TcpLink, Viewer, ViewerEvent};
    use ruin::render::capture::FrameCapture;

    use crate::{Args, help};

    /// How long a device has to answer, and how long a page has to draw its next frame.
    const ANSWER: Duration = Duration::from_secs(10);

    pub(crate) fn listen(
        options: &mut ruin::window::Options,
        who: super::Who,
        port: Option<u16>,
    ) -> Result<(), String> {
        let port = port.unwrap_or(PORT);
        options.remote = Some(match who {
            super::Who::Here => Listen::Here(port),
            super::Who::Network => Listen::Network(port),
        });
        Ok(())
    }

    fn connect(address: &str, code: Option<&str>) -> Result<Viewer, String> {
        let link = TcpLink::connect(address).map_err(|e| format!("can't connect to {address}: {e}"))?;
        Ok(Viewer::new(link, code))
    }

    /// The next frame of the page `--page` names, or the first, of the device at `address`.
    pub(crate) fn capture(address: &str, args: &Args) -> Result<FrameCapture, String> {
        let mut viewer = connect(address, args.code.as_deref())?;
        let mut here = 0;
        let mut until = Instant::now() + ANSWER;
        loop {
            for event in viewer.poll() {
                match event {
                    ViewerEvent::Connected => {
                        let device = viewer.device().expect("a connected device");
                        eprintln!("{} on {}, Ruin {}", device.app, device.system, device.ruin);
                        let page = match &args.page_name {
                            Some(name) => viewer.pages().iter().find(|p| p.name == *name),
                            None => viewer.pages().first(),
                        };
                        let Some(page) = page.map(|p| p.id) else {
                            let names: Vec<&str> = viewer.pages().iter().map(|p| p.name.as_str()).collect();
                            return Err(match &args.page_name {
                                Some(name) => format!("it shows no page `{name}`; it shows {}", names.join(", ")),
                                None => "it shows no pages".into(),
                            });
                        };
                        viewer.capture(page);
                    }
                    ViewerEvent::Captured { capture, .. } => return Ok(*capture),
                    ViewerEvent::Failed { why, .. } => return Err(format!("the device can't: {why}")),
                    ViewerEvent::Refused(why) => return Err(refused(&why)),
                    ViewerEvent::Closed(why) => return Err(why),
                    _ => {}
                }
            }
            // A long answer may take its time, as long as more of it comes.
            let now = viewer.progress().map_or(0, |(now, _)| now);
            if now != here {
                (here, until) = (now, Instant::now() + ANSWER);
            }
            if Instant::now() > until {
                return Err("the device didn't answer in time; a page whose app draws nothing sends no frame".into());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn refused(why: &ruin::remote::Refusal) -> String {
        match why {
            ruin::remote::Refusal::NeedsCode => format!("{why}: give it with --code"),
            why => why.to_string(),
        }
    }

    #[cfg(not(feature = "inspector"))]
    pub(crate) fn run(args: &Args) -> Result<(), String> {
        _ = help::mistake;
        _ = args;
        Err(
            "this `ruin` was built without the inspector: `cargo install ruin --features cli,inspector,remote` has it. \
             `ruin capture --from` prints a frame without it"
                .into(),
        )
    }

    /// Opens the inspector's window on the device, and connects again when the app is started again.
    #[cfg(feature = "inspector")]
    pub(crate) fn run(args: &Args) -> Result<(), String> {
        use ruin::Document;
        use ruin::reflector::{RemoteEnd, RemoteInspector, full_site, open_in_editor};
        use ruin::window::{AppFrame, AppInput, FrameFn, Options, run_app};

        let address = args
            .page
            .as_ref()
            .ok_or_else(|| help::mistake("inspect", "inspect needs a device's address, such as 127.0.0.1:7878"))?
            .to_string_lossy()
            .into_owned();
        let link = TcpLink::connect(&address).map_err(|e| {
            format!("can't connect to {address}: {e}. The app has to listen: `ruin view page.html --remote` does")
        })?;
        let code = args.code.clone();
        let wanted = args.page_name.clone();
        let options = Options {
            size: if args.size_given {
                (args.viewport.width, args.viewport.height)
            } else {
                (1500.0, 900.0)
            },
            renderer: args.renderer,
            title: Some(format!("Ruin inspector: {address}")),
            ..Options::default()
        };
        let make = move |doc: &mut Document, _: &mut AppFrame<'_>| -> FrameFn {
            let mut inspector = RemoteInspector::mount(doc, Viewer::new(link, code.as_deref()));
            if let Some(name) = wanted {
                inspector.prefer_page(&name);
            }
            let mut again: Option<std::sync::mpsc::Receiver<TcpLink>> = None;
            Box::new(move |doc, frame| {
                let escape = |i: &AppInput| matches!(i, AppInput::Key { key, down: true, .. } if key == "Escape");
                if frame.input().iter().any(escape) {
                    inspector.reflector().stop_picking();
                }
                inspector.update(doc);
                match inspector.take_open_request() {
                    Some(Ok(site)) => {
                        if let Err(e) = open_in_editor(&site) {
                            eprintln!("can't open {} in an editor (set RUIN_EDITOR): {e}", full_site(&site));
                        }
                    }
                    Some(Err(why)) => eprintln!("not opened: {why}"),
                    None => {}
                }
                if let Some(RemoteEnd::Closed(_)) = inspector.ended() {
                    let links = again.get_or_insert_with(|| links_to(&address));
                    if let Ok(link) = links.try_recv() {
                        inspector.reconnect(Viewer::new(link, code.as_deref()));
                        again = None;
                    }
                }
            })
        };
        run_app("ruin inspect", RemoteInspector::document(), options, Box::new(make))
    }

    /// Tries to connect once a second, away from the window's threads, until it does.
    #[cfg(feature = "inspector")]
    fn links_to(address: &str) -> std::sync::mpsc::Receiver<TcpLink> {
        let (to, from) = std::sync::mpsc::channel();
        let address = address.to_owned();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(1));
                if let Ok(link) = TcpLink::connect(&address) {
                    // The window may be gone.
                    _ = to.send(link);
                    return;
                }
            }
        });
        from
    }
}
