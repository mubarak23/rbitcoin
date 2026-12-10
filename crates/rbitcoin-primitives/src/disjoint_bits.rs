//! Two fields that do not share bits of one word.
//!
//! [`DisjointBits::place_above`] is `lo + (hi << shift)`. Callers that
//! already reject an overlapping low field keep the word a bitwise or
//! would have built. Adding or subtracting `1 << 63` is the same `u64`,
//! so [`DisjointBits::with_top_bit`] sets that bit by adding 128 to the
//! low seven bits of the top byte, on a `u16`.

/// Join of two fields that occupy different bits.
#[doc(hidden)]
pub struct DisjointBits;

impl DisjointBits {
    /// `lo` in the low `shift` bits, `hi` above them.
    ///
    /// `shift` is below 64. `hi` fits in the bits above `shift`. An
    /// overlapping `lo` carries; callers reject that input first.
    #[inline]
    pub fn place_above(lo: u64, hi: u64, shift: u32) -> u64 {
        lo + (hi << shift)
    }

    /// `word` with bit 63 set. Bits 0..=62 stay.
    #[inline]
    pub fn with_top_bit(word: u64) -> u64 {
        let mut bytes = word.to_le_bytes();
        let low = u16::from(bytes[7] & 127);
        bytes[7] = (128 + low) as u8;
        u64::from_le_bytes(bytes)
    }
}
