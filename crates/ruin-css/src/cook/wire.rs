//! How a parsed value is written as bytes and read back: numbers as varints, floats as their bits, an enum as its
//! variant's place and then its fields, a struct as its fields in order. [`wire!`] gives a type both ways from one
//! list of its variants or fields, and doesn't compile when the list leaves one out.
//!
//! Only the build of Ruin that wrote the bytes reads them, and only when they add up to what they did then
//! ([`Cooked::read`](super::Cooked::read)): there's no header and no name of a field. Reading still stops with `None` at
//! what can't be, rather than panic.

use std::any::Any;
use std::sync::{Arc, Mutex, PoisonError};

use crate::dom::{Atom, Atoms, Diagnostic, Severity, SourceId, Span};
use crate::hash::{FastMap, FastSet, Few, Packed, Rare, SmallString};

/// A type that a parsed page or sheet holds.
pub(crate) trait Wire: Sized {
    fn write(&self, w: &mut Writer<'_>);
    fn read(r: &mut Reader<'_>) -> Option<Self>;
}

/// Writes values, and the strings they have: each a place in the text they were parsed from where it's written there,
/// as nearly every one is, or in `extra`.
pub(crate) struct Writer<'a> {
    pub(super) out: Vec<u8>,
    text: &'a str,
    pub(super) extra: String,
    /// Where each string is, in `text` and then `extra`, in the order they were first written.
    pub(super) places: Vec<(usize, usize)>,
    ids: FastMap<Box<str>, usize>,
    /// Where the last string was found: the next is most often right after it.
    near: usize,
    /// Where the last span started: the next is written from there.
    span: u32,
    /// What it was given that a parsed sheet never has.
    pub(super) refused: Option<&'static str>,
    /// The values that others share, by address, and the order they were written in ([`write_chain`]).
    kept: FastMap<usize, usize>,
}

impl<'a> Writer<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Writer {
            out: Vec::new(),
            text,
            extra: String::new(),
            places: Vec::new(),
            ids: FastMap::default(),
            near: 0,
            span: 0,
            refused: None,
            kept: FastMap::default(),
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

    pub(crate) fn str(&mut self, s: &str) {
        let id = match self.ids.get(s) {
            Some(&id) => id,
            None => {
                let after = self.text[self.near..].find(s).map(|at| at + self.near);
                let start = after.or_else(|| self.text.find(s)).unwrap_or_else(|| {
                    let at = self.extra.find(s).unwrap_or_else(|| {
                        self.extra.push_str(s);
                        self.extra.len() - s.len()
                    });
                    self.text.len() + at
                });
                if start < self.text.len() {
                    self.near = start;
                }
                let id = self.places.len();
                self.places.push((start, s.len()));
                self.ids.insert(s.into(), id);
                id
            }
        };
        self.count(id as u32);
    }

    /// Looks for the next string from the start of the text, before those after it.
    pub(super) fn back_to_start(&mut self) {
        self.near = 0;
    }

    /// Marks what's written as something that can't be: it has `what`, which only the cascade makes.
    pub(crate) fn refuse(&mut self, what: &'static str) {
        self.refused = Some(what);
    }
}

/// A string of what's read, and the copies of it that were asked for already: a name written ten times is allocated
/// once.
struct Text<'a> {
    text: &'a str,
    shared: Option<Arc<str>>,
    own: Option<&'static str>,
}

/// Reads what a [`Writer`] wrote, for the document whose names are `atoms`.
pub(crate) struct Reader<'a> {
    data: &'a [u8],
    at: usize,
    strings: Vec<Text<'a>>,
    /// The names among them, in the order parsing interns them.
    names: Vec<Atom>,
    atoms: &'a mut Atoms,
    pub(crate) source: SourceId,
    span: u32,
    /// The values that others share, in the order they were written ([`read_chain`]).
    kept: Vec<Arc<dyn Any + Send + Sync>>,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(data: &'a [u8], source: SourceId, atoms: &'a mut Atoms) -> Self {
        Reader {
            data,
            at: 0,
            strings: Vec::new(),
            names: Vec::new(),
            atoms,
            source,
            span: 0,
            kept: Vec::new(),
        }
    }

    /// Reads where the strings are, in `text` and then `extra`, and the names among them.
    pub(super) fn strings(&mut self, text: &'a str, extra: &'a str) -> Option<()> {
        let strings = self.count()?;
        self.strings.reserve_exact(self.room(strings));
        for _ in 0..strings {
            let (start, len) = (self.count()? as usize, self.count()? as usize);
            let (from, start) = match start.checked_sub(text.len()) {
                Some(at) => (extra, at),
                None => (text, start),
            };
            self.strings.push(Text {
                text: from.get(start..start.checked_add(len)?)?,
                shared: None,
                own: None,
            });
        }
        let names = self.count()?;
        self.names.reserve_exact(self.room(names));
        for _ in 0..names {
            let name = self.str()?;
            let atom = self.atoms.intern(name);
            self.names.push(atom);
        }
        Some(())
    }

    /// How many of `n` things there can still be: each is a byte at least.
    pub(crate) fn room(&self, n: u32) -> usize {
        (n as usize).min(self.data.len() - self.at)
    }

    /// The names that were written, as this document has them.
    pub(crate) fn names(&self) -> &[Atom] {
        &self.names
    }

    #[inline]
    fn byte(&mut self) -> Option<u8> {
        let b = *self.data.get(self.at)?;
        self.at += 1;
        Some(b)
    }

    #[inline]
    pub(crate) fn count(&mut self) -> Option<u32> {
        let b = self.byte()?;
        if b < 0x80 {
            return Some(u32::from(b));
        }
        self.long_count(b)
    }

    #[inline(never)]
    fn long_count(&mut self, first: u8) -> Option<u32> {
        let mut v = u32::from(first & 0x7f);
        for shift in [7, 14, 21, 28] {
            let b = self.byte()?;
            v |= u32::from(b & 0x7f) << shift;
            if b < 0x80 {
                return Some(v);
            }
        }
        None
    }

    pub(crate) fn str(&mut self) -> Option<&'a str> {
        let id = self.count()? as usize;
        Some(self.strings.get(id)?.text)
    }

    fn shared(&mut self) -> Option<Arc<str>> {
        let id = self.count()? as usize;
        let s = self.strings.get_mut(id)?;
        Some(s.shared.get_or_insert_with(|| Arc::from(s.text)).clone())
    }

    /// One of the names that are in Ruin's own code: a property's, a diagnostic's code.
    fn own(&mut self) -> Option<&'static str> {
        let id = self.count()? as usize;
        let s = self.strings.get_mut(id)?;
        if s.own.is_none() {
            s.own = own(s.text);
        }
        s.own
    }

    /// Whether everything written was read.
    pub(super) fn at_end(&self) -> bool {
        self.at == self.data.len()
    }
}

/// `name` for good, once for the whole program. They're names in Ruin's own code, so there are only so many: `None` once
/// there are more than that.
fn own(name: &str) -> Option<&'static str> {
    static NAMES: Mutex<Option<FastSet<&'static str>>> = Mutex::new(None);
    const MOST: usize = 4096;
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    let names = names.get_or_insert_default();
    if let Some(name) = names.get(name) {
        return Some(name);
    }
    if names.len() == MOST || name.len() > 64 {
        return None;
    }
    let name: &'static str = Box::leak(name.into());
    names.insert(name);
    Some(name)
}

/// A value that others share by its address, and that may have one before it that it goes on from.
pub(crate) trait Chain: Any + Send + Sync + Sized {
    fn before(&self) -> Option<&Arc<Self>>;
    /// What it has besides the one before it.
    fn write_own(&self, w: &mut Writer<'_>);
    fn read_own(before: Option<Arc<Self>>, r: &mut Reader<'_>) -> Option<Self>;
}

/// Writes `last` and those before it, each once however many share it.
pub(crate) fn write_chain<T: Chain>(last: Option<&Arc<T>>, w: &mut Writer<'_>) {
    let address = |a: &Arc<T>| Arc::as_ptr(a) as usize;
    let mut new = Vec::new();
    let mut from = 0;
    let mut next = last;
    while let Some(a) = next {
        if let Some(&id) = w.kept.get(&address(a)) {
            from = id + 1;
            break;
        }
        new.push(a);
        next = a.before();
    }
    w.count(from as u32);
    w.count(new.len() as u32);
    for a in new.into_iter().rev() {
        a.write_own(w);
        let id = w.kept.len();
        w.kept.insert(address(a), id);
    }
}

/// Reads what [`write_chain`] wrote.
pub(crate) fn read_chain<T: Chain>(r: &mut Reader<'_>) -> Option<Option<Arc<T>>> {
    let mut last = match r.count()?.checked_sub(1) {
        None => None,
        Some(id) => Some(Arc::clone(r.kept.get(id as usize)?).downcast::<T>().ok()?),
    };
    for _ in 0..r.count()? {
        let a = Arc::new(T::read_own(last.take(), r)?);
        r.kept.push(Arc::clone(&a) as Arc<dyn Any + Send + Sync>);
        last = Some(a);
    }
    Some(last)
}

/// [`Wire`] for enums and structs, from lists of their variants and fields. A field is only a name here (`a` for a
/// tuple's first); its type says how it's written.
macro_rules! wire {
    ($($kind:ident $name:ident $(($($t:ident),*))? $({$($body:tt)*})?)*) => {
        $($crate::cook::wire::wire! { @$kind $name $(($($t),*))? $({$($body)*})? })*
    };
    (@enum $name:ident { $($v:ident $(($($t:ident),*))? $({$($f:ident),*})?),* $(,)? }) => {
        impl $crate::cook::wire::Wire for $name {
            fn write(&self, w: &mut $crate::cook::wire::Writer<'_>) {
                #[allow(clippy::enum_variant_names)]
                enum Place { $($v),* }
                match self {
                    $(Self::$v $(($($t),*))? $({$($f),*})? => {
                        w.count(Place::$v as u32);
                        $($($crate::cook::wire::Wire::write($t, w);)*)?
                        $($($crate::cook::wire::Wire::write($f, w);)*)?
                    })*
                }
            }

            #[inline(never)]
            fn read(r: &mut $crate::cook::wire::Reader<'_>) -> Option<Self> {
                #[allow(clippy::enum_variant_names)]
                enum Place { $($v),* }
                let place = r.count()?;
                $(if place == Place::$v as u32 {
                    $($(let $t = $crate::cook::wire::Wire::read(r)?;)*)?
                    $($(let $f = $crate::cook::wire::Wire::read(r)?;)*)?
                    return Some(Self::$v $(($($t),*))? $({$($f),*})?);
                })*
                None
            }
        }
    };
    (@struct $name:ident ($($t:ident),*)) => {
        impl $crate::cook::wire::Wire for $name {
            fn write(&self, w: &mut $crate::cook::wire::Writer<'_>) {
                let Self($($t),*) = self;
                $($crate::cook::wire::Wire::write($t, w);)*
            }

            fn read(r: &mut $crate::cook::wire::Reader<'_>) -> Option<Self> {
                $(let $t = $crate::cook::wire::Wire::read(r)?;)*
                Some(Self($($t),*))
            }
        }
    };
    (@struct $name:ident { $($f:ident),* $(,)? }) => {
        impl $crate::cook::wire::Wire for $name {
            fn write(&self, w: &mut $crate::cook::wire::Writer<'_>) {
                let Self { $($f),* } = self;
                $($crate::cook::wire::Wire::write($f, w);)*
            }

            fn read(r: &mut $crate::cook::wire::Reader<'_>) -> Option<Self> {
                $(let $f = $crate::cook::wire::Wire::read(r)?;)*
                Some(Self { $($f),* })
            }
        }
    };
}
pub(crate) use wire;

impl Wire for bool {
    fn write(&self, w: &mut Writer<'_>) {
        w.out.push(u8::from(*self));
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(r.byte()? != 0)
    }
}

macro_rules! unsigned {
    ($($t:ty)*) => {$(
        impl Wire for $t {
            fn write(&self, w: &mut Writer<'_>) {
                match u32::try_from(*self) {
                    Ok(v) => w.count(v),
                    Err(_) => w.refuse("a number of more than 32 bits"),
                }
            }
            fn read(r: &mut Reader<'_>) -> Option<Self> {
                r.count()?.try_into().ok()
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
            fn read(r: &mut Reader<'_>) -> Option<Self> {
                let v = r.count()?;
                Some(((v >> 1) as i32 ^ -((v & 1) as i32)) as $t)
            }
        }
    )*};
}
signed! { i16 i32 }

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
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(match r.byte()? {
            whole @ ..253 => f32::from(whole),
            255 => {
                let bits = r.data.get(r.at..)?.first_chunk()?;
                r.at += 4;
                f32::from_bits(u32::from_le_bytes(*bits))
            }
            tag => f32::from(r.byte()?) / FRACTIONS[usize::from(tag - 253)].1,
        })
    }
}

impl Wire for char {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(*self as u32);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        char::from_u32(r.count()?)
    }
}

/// A name in Ruin's own code.
impl Wire for &'static str {
    fn write(&self, w: &mut Writer<'_>) {
        w.str(self);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        r.own()
    }
}

impl Wire for String {
    fn write(&self, w: &mut Writer<'_>) {
        w.str(self);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(r.str()?.into())
    }
}

impl Wire for Arc<str> {
    fn write(&self, w: &mut Writer<'_>) {
        w.str(self);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        r.shared()
    }
}

/// By its place among the sheet's names, which are written before anything that has one.
impl Wire for Atom {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.index() as u32);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        let i = r.count()? as usize;
        r.names.get(i).copied()
    }
}

/// Which source it's from is the document's to say.
impl Wire for SourceId {
    fn write(&self, _: &mut Writer<'_>) {}
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(r.source)
    }
}

/// From where the last one started, and how long it is.
impl Wire for Span {
    fn write(&self, w: &mut Writer<'_>) {
        (self.start.wrapping_sub(w.span) as i32).write(w);
        w.count(self.end.wrapping_sub(self.start));
        w.span = self.start;
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        let start = r.span.wrapping_add(i32::read(r)? as u32);
        let end = start.checked_add(r.count()?)?;
        r.span = start;
        Some(Span { start, end })
    }
}

impl<T: Wire> Wire for Option<T> {
    fn write(&self, w: &mut Writer<'_>) {
        self.is_some().write(w);
        if let Some(v) = self {
            v.write(w);
        }
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(match bool::read(r)? {
            true => Some(T::read(r)?),
            false => None,
        })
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
            fn read(r: &mut Reader<'_>) -> Option<Self> {
                $(let $t = $t::read(r)?;)*
                Some(($($t,)*))
            }
        }
    )*};
}
tuples! { (A B) (A B C) }

impl<T: Wire, const N: usize> Wire for [T; N] {
    fn write(&self, w: &mut Writer<'_>) {
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        let mut all = true;
        let items = std::array::from_fn(|_| {
            let item = T::read(r);
            all &= item.is_some();
            item
        });
        all.then(|| items.map(|i| i.expect("all of them are there")))
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.len() as u32);
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        let n = r.count()?;
        let mut items = Vec::with_capacity(r.room(n));
        for _ in 0..n {
            items.push(T::read(r)?);
        }
        Some(items)
    }
}

impl<T: Wire> Wire for Rare<T> {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.len() as u32);
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(Vec::read(r)?.into())
    }
}

impl<T: Wire> Wire for Arc<[T]> {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.len() as u32);
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(Vec::read(r)?.into())
    }
}

impl<T: Wire> Wire for Arc<T> {
    fn write(&self, w: &mut Writer<'_>) {
        (**self).write(w);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(Arc::new(T::read(r)?))
    }
}

impl<T: Wire> Wire for Box<T> {
    fn write(&self, w: &mut Writer<'_>) {
        (**self).write(w);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(Box::new(T::read(r)?))
    }
}

impl Wire for SmallString {
    fn write(&self, w: &mut Writer<'_>) {
        w.str(self);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(r.str()?.into())
    }
}

impl<T: Wire> Wire for Few<T> {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.len() as u32);
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(match r.count()? {
            0 => Few::Empty,
            1 => Few::One(T::read(r)?),
            n => {
                let mut items = Vec::with_capacity(r.room(n));
                for _ in 0..n {
                    items.push(T::read(r)?);
                }
                Few::Many(items)
            }
        })
    }
}

impl<T: Wire + Copy, const N: usize> Wire for Packed<T, N> {
    fn write(&self, w: &mut Writer<'_>) {
        w.count(self.len() as u32);
        self.iter().for_each(|v| v.write(w));
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        let mut items = Packed::Empty;
        for _ in 0..r.count()? {
            items.push(T::read(r)?);
        }
        Some(items)
    }
}

wire! { enum Severity { Error, Warning } }

/// Its source is the one being read.
impl Wire for Diagnostic {
    fn write(&self, w: &mut Writer<'_>) {
        let Diagnostic {
            severity,
            code,
            message,
            source,
            span,
            help,
        } = self;
        severity.write(w);
        code.write(w);
        message.write(w);
        source.write(w);
        span.write(w);
        help.write(w);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(Diagnostic {
            severity: <_>::read(r)?,
            code: <_>::read(r)?,
            message: <_>::read(r)?,
            source: <_>::read(r)?,
            span: <_>::read(r)?,
            help: <_>::read(r)?,
        })
    }
}
