//! A screen's changes as one binary frame (the batched-crossings spike,
//! docs/spikes/batched-crossings.md): the generated model writes the values that changed,
//! each after its id (its place among the values the view shows, fields then methods, as the
//! checker lists them), and the generated Compose store reads them back in the same order. The
//! ids and the types come from one checked screen on both sides, so they agree by construction.
//!
//! Layout, little-endian: `seq: u64`, `full: u8` (a snapshot: every value), then until the
//! end `id: u16` and the value. A String is its UTF-8 length (`u32`) and bytes; an Option a `u8`
//! (0: None) and then the value; a list's change is a patch: `reset: u8`, the splices
//! (`count: u32`, then `at`, `remove`, `insert`, each `u32`), the items (`count: u32`, then each
//! item). A record is its fields in order.

use crate::list::Patch;

#[derive(Default)]
pub struct Writer {
    pub bytes: Vec<u8>,
}

impl Writer {
    pub fn new(seq: u64, full: bool) -> Self {
        let mut w = Writer { bytes: Vec::with_capacity(64) };
        w.bytes.extend_from_slice(&seq.to_le_bytes());
        w.bytes.push(full as u8);
        w
    }

    #[inline]
    pub fn id(&mut self, id: u16) {
        self.bytes.extend_from_slice(&id.to_le_bytes());
    }

    #[inline]
    pub fn put<T: Encode + ?Sized>(&mut self, value: &T) {
        value.encode(self);
    }

    pub fn patch<T: Encode>(&mut self, patch: &Patch<T>) {
        self.bytes.push(patch.reset as u8);
        (patch.splices.len() as u32).encode(self);
        for s in &patch.splices {
            s.at.encode(self);
            s.remove.encode(self);
            s.insert.encode(self);
        }
        (patch.items.len() as u32).encode(self);
        for item in &patch.items {
            item.encode(self);
        }
    }

    /// A list sent whole, as a patch that resets it.
    pub fn whole<T: Encode>(&mut self, items: &[T]) {
        self.bytes.push(1);
        0u32.encode(self);
        (items.len() as u32).encode(self);
        for item in items {
            item.encode(self);
        }
    }

    pub fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

/// What a frame carries.
pub trait Encode {
    fn encode(&self, w: &mut Writer);
}

macro_rules! le {
    ($($ty:ty),*) => {$(
        impl Encode for $ty {
            #[inline]
            fn encode(&self, w: &mut Writer) {
                w.bytes.extend_from_slice(&self.to_le_bytes());
            }
        }
    )*};
}
le!(u16, u32, i32, i64, u64, f64);

impl Encode for bool {
    #[inline]
    fn encode(&self, w: &mut Writer) {
        w.bytes.push(*self as u8);
    }
}

impl Encode for str {
    #[inline]
    fn encode(&self, w: &mut Writer) {
        (self.len() as u32).encode(w);
        w.bytes.extend_from_slice(self.as_bytes());
    }
}

impl Encode for String {
    #[inline]
    fn encode(&self, w: &mut Writer) {
        self.as_str().encode(w);
    }
}

impl<T: Encode> Encode for Option<T> {
    #[inline]
    fn encode(&self, w: &mut Writer) {
        match self {
            None => w.bytes.push(0),
            Some(v) => {
                w.bytes.push(1);
                v.encode(w);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::Splice;

    #[test]
    fn a_frame_is_its_header_then_ids_and_values() {
        let mut w = Writer::new(7, false);
        w.id(2);
        w.put("hé");
        w.id(0);
        w.put(&Some(5i32));
        w.id(1);
        w.patch(&Patch { version: 3, reset: false, splices: vec![Splice { at: 1, remove: 0, insert: 1 }], items: vec![true] });
        let b = w.finish();
        assert_eq!(&b[..9], &[7, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&b[9..11], &[2, 0]);
        assert_eq!(&b[11..18], &[3, 0, 0, 0, b'h', 0xc3, 0xa9]);
        assert_eq!(&b[18..25], &[0, 0, 1, 5, 0, 0, 0]);
        assert_eq!(&b[25..], &[1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1]);
    }
}
