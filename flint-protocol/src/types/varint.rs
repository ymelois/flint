//! Variable-length integer encoding and decoding.
//!
//! A `VarInt` encodes a `u32` into 1-5 bytes using the following layout:
//!
//! - Each byte contributes 7 bits of payload (bits 0-6).
//! - Bit 7 (the continuation bit) is set on every byte except the last.
//! - Bytes are in little-endian order.
//!
//! ```text
//! value = 0x0000_0001 -> [0x01]
//! value = 0x0000_0080 -> [0x80, 0x01]
//! value = 0xFFFF_FFFF -> [0xFF, 0xFF, 0xFF, 0xFF, 0x0F]
//! ```
//!
//! The 5th byte can only use its lower 4 bits (bits 0-3), since 4 * 7 = 28 bits
//! are covered by bytes 1-4 and `u32` has 32 bits total.
//! Any value with bits 4-6 set in the 5th byte would overflow as `u32` and is
//! rejected as [`Error::Invalid`].

use tokio_util::bytes::{
    BufMut as _,
    BytesMut,
};

/// Error when decoding a `VarInt`.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// The encoded value overflows a `u32`, likely a `VarLong`.
    #[error("Invalid data when decoding a VarInt")]
    Invalid,

    /// The slice ended mid-varint; more bytes are needed.
    #[error("Incomplete data when decoding a VarInt")]
    Incomplete,
}

/// A variable-length encoded `u32`.
///
/// Stores both the decoded value and the number of bytes it occupies
/// in the stream, so the caller can advance their buffer cursor without
/// re-scanning.
#[derive(Debug, PartialEq, Eq)]
pub struct VarInt {
    /// The decoded integer value.
    value: u32,
    /// Number of bytes this varint occupies in the encoded stream (1-5).
    size: u8,
}

impl VarInt {
    /// Creates a `VarInt` from a `u32`, computing the encoded byte count.
    ///
    /// The size is `ceil(bit_length / 7)` where `bit_length` is the minimum
    /// number of bits needed to represent `value`. The `| 1` ensures `value =
    /// 0` is treated as having a bit length of 1, producing `size = 1`.
    #[must_use]
    #[inline]
    #[allow(clippy::cast_possible_truncation, reason = "size is at most 5")]
    pub const fn new(value: u32) -> Self {
        let size = 32_u32
            .saturating_sub((value | 1).leading_zeros())
            .saturating_add(6)
            / 7;

        Self {
            value,
            size: size as u8,
        }
    }

    /// Decodes a `VarInt` from the front of `src`.
    ///
    /// Trailing bytes beyond the varint are ignored; use [`VarInt::size`] to
    /// advance the stream cursor.
    ///
    /// # Errors
    ///
    /// - [`Error::Incomplete`]: `src` ended before the varint was complete.
    /// - [`Error::Invalid`]: all 5 bytes had the continuation bit set, or the
    ///   5th byte has bits 4-6 set (value would overflow `u32`).
    #[inline]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "size is at most 5 so fits in u8; value upper bits are intentionally discarded \
                  by as u32"
    )]
    pub fn decode(src: &[u8]) -> Result<Self, Error> {
        if src.is_empty() {
            return Err(Error::Incomplete);
        }

        // Copy up to 5 bytes into an 8-byte buffer so we can do a single u64 load.
        // Bytes beyond n stay zero, which have bit 7 clear and act as synthetic
        // terminators during the search below.
        let n = src.len().min(5);
        let mut buf = [0_u8; 8];
        buf[..n].copy_from_slice(&src[..n]);
        let packed = u64::from_le_bytes(buf);

        // The 5th byte may only use its lower 4 bits (bits 0-3). If any of
        // bits 4-6 are set, force bit 7 of that byte high so that
        // `terminators` below becomes 0, which maps to Error::Invalid.
        //
        // `bits_4_6 | bits_4_6.wrapping_neg()` is nonzero iff bits_4_6 != 0;
        // shifting right 63 produces a 0 or 1 branchlessly.
        let bits_4_6 = (packed >> 36) & 0x7;
        let packed = packed | (((bits_4_6 | bits_4_6.wrapping_neg()) >> 63) << 39);

        // Mask covering bit 7 of each of the 5 candidate bytes.
        let cont_bits = 0x0000_0080_8080_8080_u64;

        // A terminator byte has bit 7 clear. Find all such positions within
        // the 5-byte window. If none exist, all 5 real bytes were continuation
        // bytes (or the overflow contamination above triggered): invalid.
        let terminators = !packed & cont_bits;
        if terminators == 0 {
            return Err(Error::Invalid);
        }

        // The first terminator's byte index gives the varint length.
        // trailing_zeros finds bit 7 of the lowest terminator byte;
        // dividing by 8 gives the byte index, +1 gives the byte count.
        let size = (terminators.trailing_zeros() / 8).saturating_add(1);

        // If the first apparent terminator was a zero-padded byte past the
        // end of src, the varint was truncated: incomplete.
        if size > n as u32 {
            return Err(Error::Incomplete);
        }

        // Mask off bytes beyond size so trailing bytes in src do not bleed
        // their payload bits into value.
        let size_mask = (1_u64 << (size << 3)).wrapping_sub(1);

        // Strip all continuation bits, then shift each byte's 7-bit payload
        // into its correct position. Each successive byte needs one extra
        // right shift to account for the stripped continuation bit gap.
        //
        //   byte 0: bits  6:0  -> value bits  6:0   (no shift)
        //   byte 1: bits 14:8  -> value bits 13:7   (>> 1)
        //   byte 2: bits 22:16 -> value bits 20:14  (>> 2)
        //   byte 3: bits 30:24 -> value bits 27:21  (>> 3)
        //   byte 4: bits 38:32 -> value bits 34:28  (>> 4, upper bits dropped)
        let data = packed & !cont_bits & size_mask;
        let value = (data & 0x7F)
            | ((data & (0x7F << 8)) >> 1)
            | ((data & (0x7F << 16)) >> 2)
            | ((data & (0x7F << 24)) >> 3)
            | ((data & (0x7F << 32)) >> 4);

        Ok(VarInt {
            value: value as u32,
            size: size as u8,
        })
    }

    /// Encodes this `VarInt` and appends the bytes to `dst`.
    ///
    /// Pre-builds all 5 bytes into a `u64` with continuation bits set on
    /// every byte, then clears the continuation bit on the last byte only,
    /// and writes the used portion in a single `put_slice` call.
    pub fn encode(
        &self,
        dst: &mut BytesMut,
    ) {
        let v = u64::from(self.value);

        // Pack all 5 bytes with continuation bits pre-set everywhere.
        // The last byte will have its continuation bit cleared below.
        let mut packed = (v & 0x7F)
            | 0x80
            | (((v >> 7) & 0x7F | 0x80) << 8)
            | (((v >> 14) & 0x7F | 0x80) << 16)
            | (((v >> 21) & 0x7F | 0x80) << 24)
            | (((v >> 28) | 0x80) << 32);

        // Clear bit 7 of the last byte: it must not have the continuation bit
        // set since it signals the end of the varint.
        packed &= !(0x80_u64 << self.size.saturating_sub(1).saturating_mul(8));

        dst.put_slice(&packed.to_le_bytes()[..self.size as usize]);
    }

    /// Returns the number of bytes this `VarInt` occupies in the stream.
    #[must_use]
    #[inline]
    pub const fn size(&self) -> u8 { self.size }

    /// Returns the decoded integer value.
    #[must_use]
    #[inline]
    pub const fn value(&self) -> u32 { self.value }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_to_vec(value: u32) -> Vec<u8> {
        let mut buf = BytesMut::new();
        VarInt::new(value).encode(&mut buf);
        buf.to_vec()
    }

    fn round_trip(value: u32) {
        let encoded = encode_to_vec(value);
        let decoded = VarInt::decode(&encoded).expect("round-trip decode failed");
        assert_eq!(decoded.value(), value);
        assert_eq!(decoded.size() as usize, encoded.len());
    }

    // --- decode ---

    #[test]
    fn decode_single_byte_zero() {
        assert_eq!(
            VarInt::decode(&[0x00]),
            Ok(VarInt {
                value: 0,
                size: 1
            })
        );
    }

    #[test]
    fn decode_single_byte_max() {
        // 127 = 0x7F, fits in one byte with no continuation bit
        assert_eq!(
            VarInt::decode(&[0x7F]),
            Ok(VarInt {
                value: 127,
                size: 1
            })
        );
    }

    #[test]
    fn decode_two_bytes() {
        // [0x80, 0x01]: payload = 0 | (1 << 7) = 128
        assert_eq!(
            VarInt::decode(&[0x80, 0x01]),
            Ok(VarInt {
                value: 128,
                size: 2
            })
        );
    }

    #[test]
    fn decode_three_bytes() {
        // [0xFF, 0xFF, 0x7F]: 127 | (127 << 7) | (127 << 14) = 2_097_151
        assert_eq!(
            VarInt::decode(&[0xFF, 0xFF, 0x7F]),
            Ok(VarInt {
                value: 2_097_151,
                size: 3
            })
        );
    }

    #[test]
    fn decode_four_bytes() {
        assert_eq!(
            VarInt::decode(&[0xFF, 0xFF, 0xFF, 0x7F]),
            Ok(VarInt {
                value: 268_435_455,
                size: 4
            })
        );
    }

    #[test]
    fn decode_five_bytes_i32_max() {
        // i32::MAX = 0x7FFF_FFFF -> [0xFF, 0xFF, 0xFF, 0xFF, 0x07]
        assert_eq!(
            VarInt::decode(&[0xFF, 0xFF, 0xFF, 0xFF, 0x07]),
            Ok(VarInt {
                value: i32::MAX.cast_unsigned(),
                size: 5
            })
        );
    }

    #[test]
    fn decode_five_bytes_i32_min() {
        // i32::MIN as u32 = 0x8000_0000 -> [0x80, 0x80, 0x80, 0x80, 0x08]
        assert_eq!(
            VarInt::decode(&[0x80, 0x80, 0x80, 0x80, 0x08]),
            Ok(VarInt {
                value: i32::MIN.cast_unsigned(),
                size: 5
            })
        );
    }

    #[test]
    fn decode_ignores_trailing_bytes() {
        // Only the first complete varint is consumed; 0xAA and 0xBB are ignored
        assert_eq!(
            VarInt::decode(&[0x01, 0xAA, 0xBB]),
            Ok(VarInt {
                value: 1,
                size: 1
            })
        );
    }

    #[test]
    fn decode_error_empty_slice() {
        assert_eq!(VarInt::decode(&[]), Err(Error::Incomplete));
    }

    #[test]
    fn decode_error_truncated_after_one_continuation_byte() {
        // 0x80 signals more bytes follow but there are none
        assert_eq!(VarInt::decode(&[0x80]), Err(Error::Incomplete));
    }

    #[test]
    fn decode_error_truncated_after_four_continuation_bytes() {
        assert_eq!(
            VarInt::decode(&[0x80, 0x80, 0x80, 0x80]),
            Err(Error::Incomplete)
        );
    }

    #[test]
    fn decode_error_all_five_continuation_bits_set() {
        // No terminating byte in the 5-byte window: value exceeds u32
        assert_eq!(
            VarInt::decode(&[0x80, 0x80, 0x80, 0x80, 0x80]),
            Err(Error::Invalid)
        );
    }

    #[test]
    fn decode_error_fifth_byte_overflow() {
        // 5th byte = 0x10: bits 4-6 are set, value would exceed u32::MAX
        assert_eq!(
            VarInt::decode(&[0x80, 0x80, 0x80, 0x80, 0x10]),
            Err(Error::Invalid)
        );
    }

    // --- encode ---

    #[test]
    fn encode_zero() {
        assert_eq!(encode_to_vec(0), &[0x00]);
    }

    #[test]
    fn encode_single_byte_max() {
        assert_eq!(encode_to_vec(127), &[0x7F]);
    }

    #[test]
    fn encode_two_bytes() {
        assert_eq!(encode_to_vec(128), &[0x80, 0x01]);
    }

    #[test]
    fn encode_three_bytes() {
        assert_eq!(encode_to_vec(2_097_151), &[0xFF, 0xFF, 0x7F]);
    }

    #[test]
    fn encode_four_bytes() {
        assert_eq!(encode_to_vec(268_435_455), &[0xFF, 0xFF, 0xFF, 0x7F]);
    }

    #[test]
    fn encode_i32_max() {
        assert_eq!(encode_to_vec(i32::MAX.cast_unsigned()), &[
            0xFF, 0xFF, 0xFF, 0xFF, 0x07
        ]);
    }

    #[test]
    fn encode_i32_min() {
        // i32::MIN as u32 = 0x8000_0000
        assert_eq!(encode_to_vec(i32::MIN.cast_unsigned()), &[
            0x80, 0x80, 0x80, 0x80, 0x08
        ]);
    }

    #[test]
    fn encode_u32_max() {
        assert_eq!(encode_to_vec(u32::MAX), &[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]);
    }

    #[test]
    fn encode_appends_to_existing_buffer() {
        let mut buf = BytesMut::new();
        buf.put_u8(0xAA);
        VarInt::new(1).encode(&mut buf);
        assert_eq!(buf.to_vec(), &[0xAA, 0x01]);
    }

    // --- round-trip ---

    #[test]
    fn round_trip_boundary_values() {
        for value in [
            0,
            1,
            127,
            128,
            16_383,
            16_384,
            2_097_151,
            268_435_455,
            i32::MAX.cast_unsigned(),
            i32::MIN.cast_unsigned(),
            u32::MAX,
        ] {
            round_trip(value);
        }
    }

    #[test]
    fn round_trip_powers_of_two() {
        for exp in 0..32_u32 {
            round_trip(1_u32.wrapping_shl(exp));
        }
    }

    #[test]
    fn new_size_matches_encode_length() {
        for value in [0_u32, 127, 128, 16_383, 16_384, 2_097_151, u32::MAX] {
            let v = VarInt::new(value);
            let encoded = encode_to_vec(value);
            assert_eq!(
                v.size() as usize,
                encoded.len(),
                "size mismatch for value {value}"
            );
        }
    }
}
