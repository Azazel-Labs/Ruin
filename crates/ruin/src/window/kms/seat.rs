//! The seat: the screen, keyboard and mouse of one user, which logind or seatd lends to whoever's console is shown.
//! It opens their devices for a program that may not itself, and takes them back when another console is shown.

use std::cell::{Cell, RefCell};
use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;
use std::rc::Rc;

use libseat::SeatEvent;

/// The seat, held by everything that opens its devices.
#[derive(Clone)]
pub(super) struct Seat {
    seat: Rc<RefCell<libseat::Seat>>,
    /// Whether our console is the one shown, as last heard.
    shown: Rc<Cell<bool>>,
}

impl Seat {
    /// Joins the seat, and waits until our console is shown.
    pub(super) fn open() -> Result<Seat, String> {
        let shown = Rc::new(Cell::new(false));
        let heard = shown.clone();
        let seat = libseat::Seat::open(move |_, event| heard.set(matches!(event, SeatEvent::Enable))).map_err(|e| {
            format!(
                "can't have the screen and keyboard of this machine: {e}. With no desktop running, a program takes them \
                 from the console it's started on, by a user signed in there or a service with a session there, or as \
                 root with seatd running"
            )
        })?;
        let seat = Seat {
            seat: Rc::new(RefCell::new(seat)),
            shown,
        };
        let mut told = false;
        while !seat.shown() {
            let heard = seat
                .seat
                .borrow_mut()
                .dispatch(1000)
                .map_err(|e| format!("the seat: {e}"))?;
            if heard == 0 && !told {
                told = true;
                eprintln!("waiting for this console to be shown");
            }
        }
        Ok(seat)
    }

    pub(super) fn name(&self) -> String {
        self.seat.borrow_mut().name().to_owned()
    }

    pub(super) fn shown(&self) -> bool {
        self.shown.get()
    }

    /// Hears what the seat has to say, without waiting.
    pub(super) fn hear(&self) -> Result<(), String> {
        let heard = self.seat.borrow_mut().dispatch(0);
        heard.map(drop).map_err(|e| format!("the seat: {e}"))
    }

    /// Lets another console have the devices: the seat waits for it once it said ours isn't shown.
    pub(super) fn give_way(&self) {
        _ = self.seat.borrow_mut().disable();
    }

    /// Asks for another console. The seat says when it's shown.
    pub(super) fn show_console(&self, number: i32) {
        if let Err(e) = self.seat.borrow_mut().switch_session(number) {
            eprintln!("can't show console {number}: {e}");
        }
    }

    /// Opens a device: a descriptor of our own for it, and the seat's, to give back with [`Seat::close`].
    pub(super) fn open_device(&self, path: &Path) -> Result<(OwnedFd, libseat::Device), std::io::Error> {
        let opened = self.seat.borrow_mut().open_device(&path);
        let device = opened.map_err(|e| std::io::Error::from_raw_os_error(e.0))?;
        match device.as_fd().try_clone_to_owned() {
            Ok(fd) => Ok((fd, device)),
            Err(e) => {
                self.close(device);
                Err(e)
            }
        }
    }

    pub(super) fn close(&self, device: libseat::Device) {
        _ = self.seat.borrow_mut().close_device(device);
    }

    /// The descriptor that's readable when the seat has something to say.
    pub(super) fn fd(&self) -> Result<OwnedFd, String> {
        let mut seat = self.seat.borrow_mut();
        let fd = seat.get_fd().map_err(|e| format!("the seat: {e}"))?;
        fd.try_clone_to_owned().map_err(|e| format!("the seat: {e}"))
    }
}
