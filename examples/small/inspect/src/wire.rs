//! What a device says, put together from its lines: the other end of `ruin_small::inspect`.
use ruin_small_bake::Format;

/// What a device said of its page.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    /// The compiled page's `SUM`.
    pub sum: u32,
    pub frame: u32,
    /// Since it was last asked: how many frames there were, how many laid something out, what they drew, and the longest
    /// that input with the layout, drawing, and all of a frame took, in microseconds.
    pub frames: u16,
    pub layouts: u16,
    pub drawn: [i16; 4],
    pub took: [u32; 3],
    /// The focused element, by its number.
    pub focus: Option<usize>,
    pub scroll: i16,
    /// Which elements have their second classes, and the picture each shows, by their numbers.
    pub alt: Vec<bool>,
    pub pictures: Vec<u8>,
    /// The texts that changed, by their numbers among the texts.
    pub texts: Vec<(usize, String)>,
    /// Where each is on the screen: left, top, right and bottom.
    pub areas: Vec<[i16; 4]>,
    pub screen: Option<Screen>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub bytes: Vec<u8>,
    pub inverted: bool,
}

/// Puts a device's lines together.
#[derive(Default)]
pub struct Lines {
    number: u8,
    pieces: Vec<Option<Vec<u8>>>,
}

/// What a line was.
#[derive(Debug, PartialEq)]
pub enum Heard {
    /// The end of an answer.
    Told(Box<Told>),
    /// Part of one, or a damaged part, which has the device asked again.
    Piece,
    /// The program's own.
    Log,
    /// An answer this doesn't know how to read, and why.
    Unknown(String),
}

impl Lines {
    pub fn hear(&mut self, line: &str) -> Heard {
        // After whatever a console puts before what's printed, such as the time.
        let Some(at) = line.find('~') else { return Heard::Log };
        let Some(piece) = decode(line[at + 1..].trim_end()) else {
            return if at == 0 { Heard::Piece } else { Heard::Log };
        };
        let Some((piece, sum)) = piece.split_last_chunk::<2>() else {
            return Heard::Piece;
        };
        if crc(piece) != u16::from_le_bytes(*sum) {
            return Heard::Piece;
        }
        let Some((&[number, i, i2, n, n2], data)) = piece.split_first_chunk::<5>() else {
            return Heard::Piece;
        };
        let (i, n) = (
            u16::from_le_bytes([i, i2]) as usize,
            u16::from_le_bytes([n, n2]) as usize,
        );
        if number != self.number || n != self.pieces.len() {
            (self.number, self.pieces) = (number, vec![None; n]);
        }
        let Some(place) = self.pieces.get_mut(i) else {
            return Heard::Piece;
        };
        *place = Some(data.to_vec());
        if self.pieces.iter().any(Option::is_none) {
            return Heard::Piece;
        }
        let whole: Vec<u8> = self.pieces.drain(..).flatten().flatten().collect();
        match read(&whole) {
            Ok(told) => Heard::Told(Box::new(told)),
            Err(why) => Heard::Unknown(why),
        }
    }
}

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let (now, rest) = self.0.split_first_chunk().ok_or("it ends too soon")?;
        self.0 = rest;
        Ok(*now)
    }

    fn some(&mut self, n: usize) -> Result<Vec<u8>, String> {
        let (now, rest) = self.0.split_at_checked(n).ok_or("it ends too soon")?;
        self.0 = rest;
        Ok(now.to_vec())
    }

    fn short(&mut self) -> Result<i16, String> {
        self.take().map(i16::from_le_bytes)
    }

    fn area(&mut self) -> Result<[i16; 4], String> {
        Ok([self.short()?, self.short()?, self.short()?, self.short()?])
    }

    fn long(&mut self) -> Result<u32, String> {
        self.take().map(u32::from_le_bytes)
    }
}

fn read(whole: &[u8]) -> Result<Told, String> {
    let mut b = Bytes(whole);
    let [version, flags] = b.take()?;
    if version != 1 {
        return Err(format!(
            "it speaks version {version}, and this knows 1: build both from the same Ruin"
        ));
    }
    let (sum, frame) = (b.long()?, b.long()?);
    let (frames, layouts) = (u16::from_le_bytes(b.take()?), u16::from_le_bytes(b.take()?));
    let drawn = b.area()?;
    let took = [b.long()?, b.long()?, b.long()?];
    let [focus] = b.take()?;
    let scroll = b.short()?;
    let [n] = b.take()?;
    let n = n as usize;
    let bits = b.some(n.div_ceil(8))?;
    let alt = (0..n).map(|i| bits[i / 8] >> (i % 8) & 1 != 0).collect();
    let pictures = b.some(n)?;
    let [count] = b.take()?;
    let texts = (0..count).map(|_| {
        let [i] = b.take()?;
        let long = u16::from_le_bytes(b.take()?);
        let text = b.some(long as usize)?;
        Ok((i as usize, String::from_utf8_lossy(&text).into_owned()))
    });
    let texts = texts.collect::<Result<_, String>>()?;
    let areas = (0..n).map(|_| b.area()).collect::<Result<_, String>>()?;
    Ok(Told {
        sum,
        frame,
        frames,
        layouts,
        drawn,
        took,
        focus: (focus != 255).then_some(focus as usize),
        scroll,
        alt,
        pictures,
        texts,
        areas,
        screen: (flags & 1 != 0).then(|| Screen {
            bytes: b.0.to_vec(),
            inverted: flags & 2 != 0,
        }),
    })
}

fn decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for four in text.as_bytes().chunks(4) {
        let mut bits = 0u32;
        for (i, c) in four.iter().enumerate() {
            let v = match c {
                b'A'..=b'Z' => c - b'A',
                b'a'..=b'z' => c - b'a' + 26,
                b'0'..=b'9' => c - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            bits |= (v as u32) << (18 - 6 * i);
        }
        out.extend(&bits.to_be_bytes()[1..four.len()]);
    }
    Some(out)
}

/// CRC-16/CCITT-FALSE.
fn crc(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xffff, |sum, b| {
        (0..8).fold(sum ^ (*b as u16) << 8, |sum, _| {
            sum << 1 ^ if sum & 0x8000 != 0 { 0x1021 } else { 0 }
        })
    })
}

/// A screen's pixels as RGBA, opaque; `None` when there aren't as many as the screen has.
pub fn pixels(screen: &Screen, width: u32, height: u32, format: Format) -> Option<Vec<u8>> {
    let (w, h) = (width as usize, height as usize);
    // Rows can be longer than what's seen of them.
    let stride = screen.bytes.len() / h.max(1);
    let bits = match format {
        Format::Dots | Format::Paper => 1,
        Format::Argb2222 => 8,
        Format::Bgr555 | Format::Rgb565 => 16,
    };
    if stride * 8 < w * bits || !screen.bytes.len().is_multiple_of(h.max(1)) {
        return None;
    }
    let part = |v: u16, from: u32, bits: u32| {
        let most = (1u32 << bits) - 1;
        ((v as u32 >> from & most) * 255 / most) as u8
    };
    let mut out = Vec::with_capacity(w * h * 4);
    for row in screen.bytes.chunks_exact(stride).take(h) {
        for x in 0..w {
            let wide = || u16::from_le_bytes([row[2 * x], row[2 * x + 1]]);
            let mut rgb = match format {
                Format::Dots | Format::Paper => [part(row[x / 8] as u16, 7 - x as u32 % 8, 1); 3],
                Format::Argb2222 => [4, 2, 0].map(|at| part(row[x] as u16, at, 2)),
                Format::Bgr555 => [0, 5, 10].map(|at| part(wide(), at, 5)),
                Format::Rgb565 => [part(wide(), 11, 5), part(wide(), 5, 6), part(wide(), 0, 5)],
            };
            if screen.inverted {
                rgb = rgb.map(|v| 255 - v);
            }
            out.extend(rgb);
            out.push(255);
        }
    }
    Some(out)
}
