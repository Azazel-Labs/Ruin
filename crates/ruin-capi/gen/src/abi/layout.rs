//! Where C puts a struct's fields, on a target whose pointers have 8 bytes and on one whose have 4.

use syn::Type;

use super::{Known, Record, last_ident};
use crate::tokens;

impl Known {
    /// The size and alignment of `ty` where a pointer has `width` bytes.
    fn layout(&self, ty: &Type, width: u64) -> Result<(u64, u64), String> {
        if let Type::Array(a) = ty {
            let (size, align) = self.layout(&a.elem, width)?;
            return Ok((size * self.length(&a.len)?, align));
        }
        let name = last_ident(ty);
        if matches!(ty, Type::Ptr(_)) || self.callbacks.contains(&name) {
            return Ok((width, width));
        }
        if self.records.contains_key(&name) {
            return self.record_layout(&name, width);
        }
        let size = match self.int_of(&name).unwrap_or(&name) {
            "bool" | "u8" | "i8" => 1,
            "u16" | "i16" => 2,
            "u32" | "i32" | "f32" => 4,
            // Aligned to 8 on 32-bit ARM and in WebAssembly, though not on 32-bit x86 Linux.
            "u64" | "i64" | "f64" => 8,
            "usize" | "isize" => width,
            _ => return Err(format!("{} has no size", tokens(ty))),
        };
        Ok((size, size))
    }

    pub(super) fn record_layout(&self, name: &str, width: u64) -> Result<(u64, u64), String> {
        let r = self
            .records
            .get(name)
            .ok_or_else(|| format!("{name} isn't a struct"))?;
        let (mut end, mut align) = (0, 1);
        for ((_, ty), offset) in r.fields.iter().zip(self.offsets(r, width)?) {
            let (size, a) = self.layout(ty, width)?;
            end = offset + size;
            align = align.max(a);
        }
        Ok((end.next_multiple_of(align), align))
    }

    /// Where each field of `r` is.
    pub(super) fn offsets(&self, r: &Record, width: u64) -> Result<Vec<u64>, String> {
        let mut end = 0u64;
        r.fields
            .iter()
            .map(|(_, ty)| {
                let (size, align) = self.layout(ty, width)?;
                let offset = end.next_multiple_of(align);
                end = offset + size;
                Ok(offset)
            })
            .collect()
    }
}
