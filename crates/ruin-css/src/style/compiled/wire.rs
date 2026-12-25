//! How a parsed value is written as bytes and read back: numbers as varints, floats as their bits, an enum as its
//! variant's place and then its fields, a struct as its fields in order. [`wire!`] gives a type both ways from one
//! list of its variants or fields, and doesn't compile when the list leaves one out.
//!
//! Only the crate that wrote the bytes reads them: there's no header, no name of a field and no check of a length.

use std::sync::Arc;

use crate::dom::{Atom, Atoms, SourceId, Span};
use crate::hash::FastMap;

/// A type that a compiled sheet holds.
pub(crate) trait Wire: Sized {
    fn write(&self, w: &mut Writer<'_>);
    fn read(r: &mut Reader<'_>) -> Self;
}

/// Writes values, and the strings they have: each a place in the sheet's text where it's written there, as nearly
/// every one is, or in `extra`.
pub(crate) struct Writer<'a> {
    pub(super) out: Vec<u8>,
    text: &'a str,
    pub(super) extra: String,
    /// Where each string is, in `text` and then `extra`, in the order they were first written.
    pub(super) places: Vec<(usize, usize)>,
    ids: FastMap<Box<str>, usize>,
    /// Where the last span started: the next is written from there.
    span: u32,
    /// What it was given that a parsed sheet never has.
    pub(super) refused: Option<&'static str>,
    /// Whether a length it was given is in a container unit.
    pub(crate) container_units: bool,
}

impl<'a> Writer<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Writer {
            out: Vec::new(),
            text,
            extra: String::new(),
            places: Vec::new(),
            ids: FastMap::default(),
            span: 0,
            refused: None,
            container_units: false,
        }
    }

    /// Seven bits to a byte, the low ones first.
    pub(crate) fn count(&mut self, mut v: u32) {
        while v >= 0x80 {
            self.out.push(v as u8 | 0x80);
            v >>= 7;
        }
        self.out.push(v as u8);
    }

    pub(super) fn str(&mut self, s: &str) {
        let id = match self.ids.get(s) {
            Some(&id) => id,
            None => {
                let start = self.text.find(s).unwrap_or_else(|| {
                    let at = self.extra.find(s).unwrap_or_else(|| {
                        self.extra.push_str(s);
                        self.extra.len() - s.len()
                    });
                    self.text.len() + at
                });
                let id = self.places.len();
                self.places.push((start, s.len()));
                self.ids.insert(s.into(), id);
                id
            }
        };
        self.count(id as u32);
    }

    /// Marks the sheet as one that can't be compiled: it has `what`, which only the cascade makes.
    pub(crate) fn refuse(&mut self, what: &'static str) {
        self.refused = Some(what);
    }
}

/// Reads what a [`Writer`] wrote, for the document whose names are `atoms`.
pub(crate) struct Reader<'a> {
    data: &'static [u8],
    at: usize,
    /// Each string, and its shared copy once one was asked for: a name written ten times is allocated once.
    strings: Vec<(&'static str, Option<Arc<str>>)>,
    /// The sheet's names, in the order parsing it interns them.
    names: Vec<Atom>,
    atoms: &'a mut Atoms,
    pub(super) source: SourceId,
    span: u32,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(data: &'static [u8], source: SourceId, atoms: &'a mut Atoms) -> Self {
        Reader {
            data,
            at: 0,
            strings: Vec::new(),
            names: Vec::new(),
            atoms,
            source,
            span: 0,
        }
    }

    /// Reads where the strings are, in `text` and then `extra`, and the names among them.
    pub(super) fn strings(&mut self, text: &'static str, extra: &'static str) {
        let strings = self.count() as usize;
        self.strings = (0..strings)
            .map(|_| {
                let (start, len) = (self.count() as usize, self.count() as usize);
                let s = match start.checked_sub(text.len()) {
                    Some(at) => &extra[at..at + len],
                    None => &text[start..start + len],
                };
                (s, None)
            })
            .collect();
        let names = self.count() as usize;
        self.names = Vec::with_capacity(names);
        for _ in 0..names {
            let name = self.str();
            let atom = self.atoms.intern(name);
            self.names.push(atom);
        }
    }

    #[inline]
    fn byte(&mut self) -> u8 {
        let b = self.data[self.at];
        self.at += 1;
        b
    }

    #[inline(never)]
    pub(crate) fn count(&mut self) -> u32 {
        let mut b = self.byte();
        let mut v = u32::from(b & 0x7f);
        let mut shift = 7;
        while b >= 0x80 {
            b = self.byte();
            v |= u32::from(b & 0x7f) << shift;
            shift += 7;
        }
        v
    }

    fn str(&mut self) -> &'static str {
        let id = self.count() as usize;
        self.strings[id].0
    }

    fn shared(&mut self) -> Arc<str> {
        let id = self.count() as usize;
        let (s, shared) = &mut self.strings[id];
        shared.get_or_insert_with(|| Arc::from(*s)).clone()
    }

    /// Whether everything written was read.
    pub(super) fn at_end(&self) -> bool {
        self.at == self.data.len()
    }
}

/// [`Wire`] for enums and structs, from lists of their variants and fields. A field is only a name here (`a` for a
/// tuple's first); its type says how it's written.
macro_rules! wire {
    ($($kind:ident $name:ident $(($($t:ident),*))? $({$($body:tt)*})?)*) => {
        $($crate::style::compiled::wire::wire! { @$kind $name $(($($t),*))? $({$($body)*})? })*
    };
    (@enum $name:ident { $($v:ident $(($($t:ident),*))? $({$($f:ident),*})?),* $(,)? }) => {
        impl $crate::style::compiled::wire::Wire for $name {
            fn write(&self, w: &mut $crate::style::compiled::wire::Writer<'_>) {
                #[allow(clippy::enum_variant_names)]
                enum Place { $($v),* }
                match self {
                    $(Self::$v $(($($t),*))? $({$($f),*})? => {
                        w.count(Place::$v as u32);
                        $($($crate::style::compiled::wire::Wire::write($t, w);)*)?
                        $($($crate::style::compiled::wire::Wire::write($f, w);)*)?
                    })*
                }
            }

            #[inline(never)]
            fn read(r: &mut $crate::style::compiled::wire::Reader<'_>) -> Self {
                #[allow(clippy::enum_variant_names)]
                enum Place { $($v),* }
                let place = r.count();
                $(if place == Place::$v as u32 {
                    $($(let $t = $crate::style::compiled::wire::Wire::read(r);)*)?
                    $($(let $f = $crate::style::compiled::wire::Wire::read(r);)*)?
                    return Self::$v $(($($t),*))? $({$($f),*})?;
                })*
                $crate::style::compiled::wire::none_of(stringify!($name))
            }
        }
    };
    (@struct $name:ident ($($t:ident),*)) => {
        impl $crate::style::compiled::wire::Wire for $name {
            fn write(&self, w: &mut $crate::style::compiled::wire::Writer<'_>) {
                let Self($($t),*) = self;
                $($crate::style::compiled::wire::Wire::write($t, w);)*
            }

            fn read(r: &mut $crate::style::compiled::wire::Reader<'_>) -> Self {
                $(let $t = $crate::style::compiled::wire::Wire::read(r);)*
                Self($($t),*)
            }
        }
    };
    (@struct $name:ident { $($f:ident),* $(,)? }) => {
        impl $crate::style::compiled::wire::Wire for $name {
            fn write(&self, w: &mut $crate::style::compiled::wire::Writer<'_>) {
                let Self { $($f),* } = self;
                $($crate::style::compiled::wire::Wire::write($f, w);)*
            }

            fn read(r: &mut $crate::style::compiled::wire::Reader<'_>) -> Self {
                $(let $f = $crate::style::compiled::wire::Wire::read(r);)*
                Self { $($f),* }
            }
        }
    };
}
pub(crate) use wire;

/// Out of the way, so that the many types that can say it stay small.
#[cold]
#[inline(never)]
pub(crate) fn none_of(name: &str) -> ! {
    panic!("a compiled sheet's {name} is none Ruin has")
}

impl Wire for bool {
    fn write(&self, w: &mut Writer<'_>) {
        w.out.push(u8::from(*self));
    }
    fn read(r: &mut Reader<'_>) -> Self {
        r.byte() != 0
    }
}

macro_rules! unsigned {
    ($($t:ty)*) => {$(
        impl Wire for $t {
            fn write(&self, w: &mut Writer<'_>) {
                w.count(u32::try_from(*self).expect("a sheet's numbers fit in 32 bits"));
            }
            fn read(r: &mut Reader<'_>) -> Self {
                r.count() as $t
            }
        }
    )*};
}
unsigned! { u8 u16 u32 usize }

macro_rules! signed {
    ($($t:ty)*) => {$(
        /// Zigzag: 0, -1, 1, -2 as 0, 1, 2, 3.
        impl Wire for $t {
            fn write(&self, w: &mut Writer<'_>) {
                let v = i32::from(*self);
                w.count(((v << 1) ^ (v >> 31)) as u32);
            }
            fn read(r: &mut Reader<'_>) -> Self {
                let v = r.count();
                ((v >> 1) as i32 ^ -((v & 1) as i32)) as $t
            }
        }
    )*};
}
signed! { i8 i16 i32 }

/// The fractions sheets have most, each with the byte that says a numerator follows: a color's channel, from its
/// two digits, and two decimals.
const FRACTIONS: [(u8, f32); 2] = [(253, 255.0), (254, 100.0)];

/// Small whole numbers, as most are, as one byte, the usual fractions as two, and the rest as their bits after 255.
impl Wire for f32 {
    fn write(&self, w: &mut Writer<'_>) {
        // `v` in a byte below `end`, when over `of` it's this number to the bit.
        let over = |of: f32, end: f32| {
            let v = (self * of).round();
            // Through the byte, which has no negative zero.
            ((0.0..end).contains(&v) && (f32::from(v as u8) / of).to_bits() == self.to_bits()).then_some(v as u8)
        };
        if let Some(whole) = over(1.0, 253.0) {
            w.out.push(whole);
        } else if let Some((tag, v)) = FRACTIONS.iter().find_map(|&(tag, of)| Some((tag, over(of, 256.0)?))) {
            w.out.extend([tag, v]);
        } else {
            w.out.push(255);
            w.out.extend(self.to_bits().to_le_bytes());
        }
    }
    #[inline(never)]
    fn read(r: &mut Reader<'_>) -> Self {
        match r.byte() {
            whole @ ..253 => f32::from(whole),
            255 => {
                let bits = r.data[r.at..r.at + 4].try_into().expect("four bytes");
                r.at += 4;
                f32::from_bits(u32::from_le_bytes(bits))
            }
            tag => f32::from(r.byte()) / FRACTIONS[usize::from(tag - 253)].1,
        }
    }
}

impl Wire for char {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(*self as u32);
    }
    fn read(r: &mut Reader<'_>) -> Self {
        char::from_u32(r.count()).expect("a character")
    }
}

impl Wire for &'static str {
    fn write(&self, w: &mut Writer<'_>) {
        w.str(self);
    }
    fn read(r: &mut Reader<'_>) -> Self {
        r.str()
    }
}

impl Wire for String {
    fn write(&self, w: &mut Writer<'_>) {
        w.str(self);
    }
    fn read(r: &mut Reader<'_>) -> Self {
        r.str().into()
    }
}

impl Wire for Arc<str> {
    fn write(&self, w: &mut Writer<'_>) {
        w.str(self);
    }
    fn read(r: &mut Reader<'_>) -> Self {
        r.shared()
    }
}

/// By its place among the sheet's names, which are written before anything that has one.
impl Wire for Atom {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.index() as u32);
    }
    fn read(r: &mut Reader<'_>) -> Self {
        let i = r.count() as usize;
        r.names[i]
    }
}

/// Which source it's from is the document's to say.
impl Wire for SourceId {
    fn write(&self, _: &mut Writer<'_>) {}
    fn read(r: &mut Reader<'_>) -> Self {
        r.source
    }
}

/// From where the last one started, and how long it is.
impl Wire for Span {
    fn write(&self, w: &mut Writer<'_>) {
        (self.start.wrapping_sub(w.span) as i32).write(w);
        w.count(self.end - self.start);
        w.span = self.start;
    }
    fn read(r: &mut Reader<'_>) -> Self {
        let start = r.span.wrapping_add(i32::read(r) as u32);
        let end = start + r.count();
        r.span = start;
        Span { start, end }
    }
}

impl<T: Wire> Wire for Option<T> {
    fn write(&self, w: &mut Writer<'_>) {
        self.is_some().write(w);
        if let Some(v) = self {
            v.write(w);
        }
    }
    fn read(r: &mut Reader<'_>) -> Self {
        bool::read(r).then(|| T::read(r))
    }
}

macro_rules! tuples {
    ($(($($t:ident)*))*) => {$(
        #[allow(non_snake_case)]
        impl<$($t: Wire),*> Wire for ($($t,)*) {
            fn write(&self, w: &mut Writer<'_>) {
                let ($($t,)*) = self;
                $($t.write(w);)*
            }
            fn read(r: &mut Reader<'_>) -> Self {
                $(let $t = $t::read(r);)*
                ($($t,)*)
            }
        }
    )*};
}
tuples! { (A B) (A B C) }

impl<T: Wire, const N: usize> Wire for [T; N] {
    fn write(&self, w: &mut Writer<'_>) {
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Self {
        std::array::from_fn(|_| T::read(r))
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.len() as u32);
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Self {
        let n = r.count();
        (0..n).map(|_| T::read(r)).collect()
    }
}

impl<T: Wire> Wire for Arc<[T]> {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.len() as u32);
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Self {
        // A range's length is known, so its items are read straight into the one allocation.
        let n = r.count() as usize;
        (0..n).map(|_| T::read(r)).collect()
    }
}

impl<T: Wire> Wire for Arc<T> {
    fn write(&self, w: &mut Writer<'_>) {
        (**self).write(w);
    }
    fn read(r: &mut Reader<'_>) -> Self {
        Arc::new(T::read(r))
    }
}

impl<T: Wire> Wire for Box<T> {
    fn write(&self, w: &mut Writer<'_>) {
        (**self).write(w);
    }
    fn read(r: &mut Reader<'_>) -> Self {
        Box::new(T::read(r))
    }
}
