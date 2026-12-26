//! The bytes a frame capture is saved as: little-endian numbers, lengths before what they count, strings as
//! UTF-8. Every read checks it stays inside the bytes, so a damaged file is an error, never a panic.

use std::fmt;

/// Why a capture couldn't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureError {
    /// Where in the bytes, from the start.
    pub at: usize,
    pub message: String,
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at byte {}: {}", self.at, self.message)
    }
}

impl std::error::Error for CaptureError {}

/// Writes a capture's bytes.
#[derive(Default)]
pub struct Writer {
    pub bytes: Vec<u8>,
}

impl Writer {
    pub fn new() -> Writer {
        Writer::default()
    }

    pub fn u8(&mut self, v: u8) {
        self.bytes.push(v);
    }

    pub fn bool(&mut self, v: bool) {
        self.u8(u8::from(v));
    }

    pub fn u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn u64(&mut self, v: u64) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }

    pub fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }

    pub fn f32s(&mut self, v: &[f32]) {
        for &x in v {
            self.f32(x);
        }
    }

    /// A count, as a `u32`.
    pub fn len(&mut self, n: usize) {
        self.u32(u32::try_from(n).expect("a capture holds fewer than 2^32 of anything"));
    }

    pub fn str(&mut self, s: &str) {
        self.len(s.len());
        self.bytes.extend_from_slice(s.as_bytes());
    }

    /// Bytes, their count first.
    pub fn blob(&mut self, b: &[u8]) {
        self.len(b.len());
        self.bytes.extend_from_slice(b);
    }

    pub fn opt_str(&mut self, s: Option<&str>) {
        self.bool(s.is_some());
        if let Some(s) = s {
            self.str(s);
        }
    }
}

/// Reads a capture's bytes.
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    most: f32,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader {
            bytes,
            at: 0,
            most: f32::INFINITY,
        }
    }

    /// Reads bytes from who isn't to be trusted: a number (of 32 bits) that isn't one, or is further from 0 than `most`,
    /// is an error, as a shape of that size can take forever to draw.
    pub fn within(bytes: &'a [u8], most: f32) -> Reader<'a> {
        Reader { bytes, at: 0, most }
    }

    /// Where it's got to.
    pub fn at(&self) -> usize {
        self.at
    }

    /// Whether every byte was read.
    pub fn done(&self) -> bool {
        self.at == self.bytes.len()
    }

    /// An error at where it's got to.
    pub fn error(&self, message: impl Into<String>) -> CaptureError {
        CaptureError {
            at: self.at,
            message: message.into(),
        }
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], CaptureError> {
        let end = self
            .at
            .checked_add(n)
            .filter(|&e| e <= self.bytes.len())
            .ok_or_else(|| self.error(format!("{n} bytes past the end")))?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }

    pub fn u8(&mut self) -> Result<u8, CaptureError> {
        Ok(self.take(1)?[0])
    }

    pub fn bool(&mut self) -> Result<bool, CaptureError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            v => Err(self.error(format!("{v} isn't a yes or no"))),
        }
    }

    pub fn u32(&mut self) -> Result<u32, CaptureError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().expect("4 bytes")))
    }

    pub fn u64(&mut self) -> Result<u64, CaptureError> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().expect("8 bytes")))
    }

    pub fn f32(&mut self) -> Result<f32, CaptureError> {
        let v = f32::from_bits(self.u32()?);
        if self.most.is_finite() && (v.is_nan() || v.abs() > self.most) {
            return Err(self.error(format!("{v} is no size or place to draw at")));
        }
        Ok(v)
    }

    pub fn f64(&mut self) -> Result<f64, CaptureError> {
        Ok(f64::from_bits(self.u64()?))
    }

    pub fn f32s<const N: usize>(&mut self) -> Result<[f32; N], CaptureError> {
        let mut out = [0.0; N];
        for v in &mut out {
            *v = self.f32()?;
        }
        Ok(out)
    }

    /// A count of things each at least `each` bytes long, checked against the bytes left so a damaged count
    /// can't ask for more memory than the file could fill.
    pub fn len(&mut self, each: usize) -> Result<usize, CaptureError> {
        let n = self.u32()? as usize;
        let left = self.bytes.len() - self.at;
        if n.saturating_mul(each.max(1)) > left {
            return Err(self.error(format!("a count of {n} is more than the bytes left hold")));
        }
        Ok(n)
    }

    pub fn str(&mut self) -> Result<String, CaptureError> {
        let n = self.len(1)?;
        let b = self.take(n)?;
        String::from_utf8(b.to_vec()).map_err(|_| self.error("a string isn't UTF-8"))
    }

    pub fn blob(&mut self) -> Result<&'a [u8], CaptureError> {
        let n = self.len(1)?;
        self.take(n)
    }

    pub fn opt_str(&mut self) -> Result<Option<String>, CaptureError> {
        Ok(if self.bool()? { Some(self.str()?) } else { None })
    }
}
