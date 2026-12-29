//! The display. It's sent the page's pixels while the next ones are drawn.
use crate::{ROWS, wait};
use embedded_hal::spi::SpiBus;
use esp_hal::Blocking;
use esp_hal::dma::DmaTxBuf;
use esp_hal::gpio::Output;
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config, SpiDma, SpiDmaTransfer};
use esp_hal::time::Rate;
use esp_println::println;
use ruin_small::Area;
use thermostat::paint::{H, W};

/// The most bytes sent at a time.
pub const BYTES: usize = W as usize * ROWS * 2;

/// How fast each display is sent to, in MHz: 80 divided by a whole number. Both are more than their makers promise. A real
/// board's ST7789 got every pixel right at 80, read back from it, but with specks in the picture, try 40.
const ILI9341: u32 = 40;
const ST7789: u32 = 80;

pub fn bus(mhz: u32) -> Config {
    Config::default()
        .with_frequency(Rate::from_mhz(mhz))
        .with_mode(Mode::_0)
}

/// The port that the display is on, and what it sends from.
enum Port {
    Idle(SpiDma<'static, Blocking>, DmaTxBuf),
    Busy(SpiDmaTransfer<'static, Blocking, DmaTxBuf>),
}

pub struct Display {
    /// Always there, but while it goes from one to the other.
    port: Option<Port>,
    select: Output<'static>,
    data: Output<'static>,
    /// Where the pixels sent next would go: the left and right of the rows, and the top one.
    next: Option<[i32; 3]>,
}

impl Display {
    pub fn new(
        spi: SpiDma<'static, Blocking>,
        memory: DmaTxBuf,
        select: Output<'static>,
        data: Output<'static>,
    ) -> Display {
        Display {
            port: Some(Port::Idle(spi, memory)),
            select,
            data,
            next: None,
        }
    }

    /// The port, once all that was given to it is sent.
    fn idle(&mut self) -> (SpiDma<'static, Blocking>, DmaTxBuf) {
        match self.port.take().expect("the display's port") {
            Port::Idle(spi, memory) => (spi, memory),
            Port::Busy(sending) => sending.wait(),
        }
    }

    /// Waits until the display has all of its pixels.
    pub fn finish(&mut self) {
        let (spi, memory) = self.idle();
        self.port = Some(Port::Idle(spi, memory));
    }

    /// A command and its data, then what's done with the port while the display still listens.
    fn send(&mut self, command: u8, data: &[u8], then: impl FnOnce(&mut SpiDma<'static, Blocking>)) {
        let (mut spi, memory) = self.idle();
        self.next = None;
        self.select.set_low();
        self.data.set_low();
        SpiBus::write(&mut spi, &[command]).expect("the display's bus");
        self.data.set_high();
        if !data.is_empty() {
            SpiBus::write(&mut spi, data).expect("the display's bus");
        }
        then(&mut spi);
        self.select.set_high();
        self.port = Some(Port::Idle(spi, memory));
    }

    fn command(&mut self, command: u8, data: &[u8]) {
        self.send(command, data, |_| {});
    }

    pub fn start(&mut self) {
        // Reset, then wake.
        self.command(0x01, &[]);
        wait(120_000);
        self.command(0x11, &[]);
        wait(120_000);
        // Two bytes a pixel; then on.
        self.command(0x3a, &[0x55]);
        self.look(0);
        self.command(0x29, &[]);
    }

    /// One of four ways to show the page, as these boards don't all have the same display: turned halfway round, and with
    /// each color as its opposite. The ILI9341 and the ST7789 count their rows from different ends.
    pub fn look(&mut self, way: u8) {
        let ili = self.is_ili9341();
        let turned = way & 2 != 0;
        // On its side, blue first in the panel.
        let rows = match (ili, turned) {
            (true, false) => 0x28,
            (true, true) => 0xe8,
            (false, false) => 0x68,
            (false, true) => 0xa8,
        };
        self.command(0x36, &[rows]);
        let opposite = ili == (way & 1 != 0);
        self.command(if opposite { 0x21 } else { 0x20 }, &[]);
        println!("way {way}: ILI9341 {ili}, turned {turned}, opposite colors {opposite}");
    }

    /// Asks the display which it is, slowly, as it answers slower than it listens.
    fn is_ili9341(&mut self) -> bool {
        // Where the chip's DMA can write.
        #[repr(align(4))]
        struct Answer([u8; 4]);
        let mut id = Answer([0; 4]);
        self.send(0xd3, &[], |spi| {
            spi.apply_config(&bus(4)).expect("SPI");
            SpiBus::read(spi, &mut id.0).expect("the display's bus");
        });
        let ili = id.0[2..] == [0x93, 0x41];
        let mhz = if ili { ILI9341 } else { ST7789 };
        self.send(0x00, &[], |spi| spi.apply_config(&bus(mhz)).expect("SPI"));
        ili
    }

    /// Starts to send some pixels, once the ones before are sent. The caller can draw the next ones meanwhile.
    pub fn show(&mut self, Area([l, t, r, b]): Area, pixels: &[u16]) {
        if self.next != Some([l, r, t]) {
            let range = |a: i32, b: i32| {
                let ([a, b], [c, d]) = ((a as u16).to_be_bytes(), (b as u16 - 1).to_be_bytes());
                [a, b, c, d]
            };
            self.command(0x2a, &range(l, r));
            // Down to the last row, so that the pixels below these can follow them without being announced.
            self.command(0x2b, &range(t, H));
            self.command(0x2c, &[]);
        }
        let (spi, mut memory) = self.idle();
        // High byte first.
        let bytes = memory.as_mut_slice().as_chunks_mut::<2>().0;
        for (to, pixel) in bytes.iter_mut().zip(pixels) {
            *to = pixel.to_be_bytes();
        }
        self.select.set_low();
        match spi.write_buffer(pixels.len() * 2, memory) {
            Ok(sending) => self.port = Some(Port::Busy(sending)),
            Err((e, ..)) => panic!("the display's bus: {e:?}"),
        }
        self.next = Some([l, r, b]);
    }
}
