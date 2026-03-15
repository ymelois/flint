//! Variable-length long integer encoding and decoding.
//!
//! A `VarLong` encodes a `u64` into 1-10 bytes using the following layout:
//!
//! - Each byte contributes 7 bits of payload (bits 0-6).
//! - Bit 7 (the continuation bit) is set on every byte except the last.
//! - Bytes are in little-endian order.
//!
//! ```text
//! value = 0x0000_0000_0000_0001 -> [0x01]
//! value = 0x0000_0000_0000_0080 -> [0x80, 0x01]
//! value = 0xFFFF_FFFF_FFFF_FFFF -> [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01]
//! ```
//!
//! The 10th byte can only use its lower 1 bit (bit 0), since 9 * 7 = 63 bits
//! are covered by bytes 1-9 and `u64` has 64 bits total.
//! Any value with bits 1-6 set in the 10th byte would overflow as `u64` and is
//! rejected as [`Error::InvalidVarInt`].

use bytes::{
    Buf,
    BufMut,
};

use crate::dec::{
    Decode,
    Error as DecodeError,
};
use crate::enc::Encode;
use crate::types::Bounded;

/// A variable-length encoded `u64`.
#[derive(Debug, PartialEq, Eq)]
pub struct VarLong(pub(crate) u64);

impl VarLong {
    /// Creates a `VarLong` from a `u64`.
    #[must_use]
    #[inline]
    pub const fn new(value: u64) -> Self { Self(value) }

    /// Returns the decoded integer value.
    #[must_use]
    #[inline]
    pub const fn value(&self) -> u64 { self.0 }
}

impl Decode<'_> for VarLong {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, DecodeError> {
        if !src.has_remaining() {
            return Err(DecodeError::Incomplete {
                requested: 1,
                available: 0,
            });
        }

        // Copy up to 10 bytes into a 16-byte buffer so we can do a single
        // u128 load. Bytes beyond n stay zero, which have bit 7 clear and
        // act as synthetic terminators during the search below.
        let n = src.chunk().len().min(10);
        let mut buf = [0_u8; 16];
        buf[..n].copy_from_slice(&src.chunk()[..n]);
        let packed = u128::from_le_bytes(buf);

        // The 10th byte may only use bit 0. If any of bits 1-6 are set,
        // force bit 7 of that byte high so that `terminators` below becomes
        // 0, which maps to Error::Invalid.
        let bits_1_6 = (packed >> 73) & 0x3F;
        let packed = packed | (((bits_1_6 | bits_1_6.wrapping_neg()) >> 127) << 79);

        // Mask covering bit 7 of each of the 10 candidate bytes.
        let cont_bits: u128 = 0x0000_0000_0000_8080_8080_8080_8080_8080;

        // A terminator byte has bit 7 clear. Find all such positions within
        // the 10-byte window. If none exist, all 10 real bytes were
        // continuation bytes (or the overflow contamination triggered):
        // invalid.
        let terminators = !packed & cont_bits;
        if terminators == 0 {
            return Err(DecodeError::InvalidVarInt);
        }

        // The first terminator's byte index gives the varlong length.
        let size = (terminators.trailing_zeros() / 8).saturating_add(1);

        // If the first apparent terminator was a zero-padded byte past the
        // end of src, the varlong was truncated: incomplete.
        #[allow(
            clippy::cast_possible_truncation,
            reason = "n is at most 10 so fits in u32"
        )]
        if size > n as u32 {
            return Err(DecodeError::Incomplete {
                requested: size as usize,
                available: n,
            });
        }

        // Mask off bytes beyond size so trailing bytes in src do not bleed
        // their payload bits into value.
        let size_mask = (1_u128 << (size << 3)).wrapping_sub(1);

        // Strip all continuation bits, then shift each byte's 7-bit payload
        // into its correct position. Each successive byte needs one extra
        // right shift to account for the stripped continuation bit gap.
        //
        //   byte 0: bits   6:0   -> value bits   6:0   (no shift)
        //   byte 1: bits  14:8   -> value bits  13:7   (>> 1)
        //   byte 2: bits  22:16  -> value bits  20:14  (>> 2)
        //   byte 3: bits  30:24  -> value bits  27:21  (>> 3)
        //   byte 4: bits  38:32  -> value bits  34:28  (>> 4)
        //   byte 5: bits  46:40  -> value bits  41:35  (>> 5)
        //   byte 6: bits  54:48  -> value bits  48:42  (>> 6)
        //   byte 7: bits  62:56  -> value bits  55:49  (>> 7)
        //   byte 8: bits  70:64  -> value bits  62:56  (>> 8)
        //   byte 9: bits  78:72  -> value bits  69:63  (>> 9, upper bits dropped)
        let data = packed & !cont_bits & size_mask;
        let value = (data & 0x7F)
            | ((data & (0x7F << 8)) >> 1)
            | ((data & (0x7F << 16)) >> 2)
            | ((data & (0x7F << 24)) >> 3)
            | ((data & (0x7F << 32)) >> 4)
            | ((data & (0x7F << 40)) >> 5)
            | ((data & (0x7F << 48)) >> 6)
            | ((data & (0x7F << 56)) >> 7)
            | ((data & (0x7F << 64)) >> 8)
            | ((data & (0x7F << 72)) >> 9);

        src.advance(size as usize);

        #[allow(
            clippy::cast_possible_truncation,
            reason = "value upper bits are intentionally discarded by as u64"
        )]
        Ok(VarLong(value as u64))
    }
}

impl<const MAX_BITS: usize> Decode<'_> for Bounded<VarLong, MAX_BITS> {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, DecodeError> {
        let value = VarLong::decode(buf)?;
        if value.0 > 1 << MAX_BITS {
            Err(DecodeError::InvalidVarInt)
        } else {
            Ok(Bounded(value))
        }
    }
}

impl Encode for VarLong {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) {
        let v = u128::from(self.0);

        // Pack all 10 bytes with continuation bits pre-set everywhere.
        // The last byte will have its continuation bit cleared below.
        let mut packed = (v & 0x7F)
            | 0x80
            | (((v >> 7) & 0x7F | 0x80) << 8)
            | (((v >> 14) & 0x7F | 0x80) << 16)
            | (((v >> 21) & 0x7F | 0x80) << 24)
            | (((v >> 28) & 0x7F | 0x80) << 32)
            | (((v >> 35) & 0x7F | 0x80) << 40)
            | (((v >> 42) & 0x7F | 0x80) << 48)
            | (((v >> 49) & 0x7F | 0x80) << 56)
            | (((v >> 56) & 0x7F | 0x80) << 64)
            | (((v >> 63) | 0x80) << 72);

        // Compute the encoded byte count: ceil(bit_length / 7), where
        // bit_length is the minimum number of bits needed to represent the
        // value. The `| 1` ensures value = 0 is treated as having a bit
        // length of 1, producing size = 1.
        let size = 64_u32
            .saturating_sub((self.0 | 1).leading_zeros())
            .saturating_add(6)
            / 7;

        // Clear bit 7 of the last byte: it must not have the continuation
        // bit set since it signals the end of the varlong.
        packed &= !(0x80_u128 << size.saturating_sub(1).saturating_mul(8));

        dst.put_slice(&packed.to_le_bytes()[..size as usize]);
    }
}

impl<const MAX_BYTES: usize> Encode for Bounded<VarLong, MAX_BYTES> {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) {
        self.0.encode(dst);
    }
}

#[cfg(test)]
mod tests {

    use bytes::{
        BufMut as _,
        BytesMut,
    };

    use super::*;

    fn encode_to_vec(value: u64) -> Vec<u8> {
        let mut buf = BytesMut::new();
        VarLong::new(value).encode(&mut buf);
        buf.to_vec()
    }

    fn round_trip(value: u64) {
        let encoded = encode_to_vec(value);
        let decoded = VarLong::decode(&mut encoded.as_slice()).expect("round-trip decode failed");
        assert_eq!(decoded.value(), value);
    }

    // --- decode ---

    fn assert_decode(
        input: &[u8],
        expected_value: u64,
    ) {
        let v = VarLong::decode(&mut &input[..]).expect("decode failed");
        assert_eq!(v.value(), expected_value);
    }

    #[test]
    fn decode_single_byte_zero() { assert_decode(&[0x00], 0); }

    #[test]
    fn decode_single_byte_max() { assert_decode(&[0x7F], 127); }

    #[test]
    fn decode_two_bytes() {
        // [0x80, 0x01]: payload = 0 | (1 << 7) = 128
        assert_decode(&[0x80, 0x01], 128);
    }

    #[test]
    fn decode_three_bytes() {
        // [0xFF, 0xFF, 0x7F]: 127 | (127 << 7) | (127 << 14) = 2_097_151
        assert_decode(&[0xFF, 0xFF, 0x7F], 2_097_151);
    }

    #[test]
    fn decode_five_bytes_u32_max() {
        assert_decode(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F], u64::from(u32::MAX));
    }

    #[test]
    fn decode_nine_bytes_i64_max() {
        assert_decode(
            &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F],
            i64::MAX.cast_unsigned(),
        );
    }

    #[test]
    fn decode_ten_bytes_i64_min() {
        assert_decode(
            &[0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01],
            i64::MIN.cast_unsigned(),
        );
    }

    #[test]
    fn decode_ten_bytes_u64_max() {
        assert_decode(
            &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01],
            u64::MAX,
        );
    }

    #[test]
    fn decode_ignores_trailing_bytes() { assert_decode(&[0x01, 0xAA, 0xBB], 1); }

    #[test]
    fn decode_error_empty_slice() {
        let err = VarLong::decode(&mut [].as_slice()).expect_err("should fail");
        assert!(matches!(err, DecodeError::Incomplete { .. }));
    }

    #[test]
    fn decode_error_truncated_after_one_continuation_byte() {
        let err = VarLong::decode(&mut [0x80].as_slice()).expect_err("should fail");
        assert!(matches!(err, DecodeError::Incomplete { .. }));
    }

    #[test]
    fn decode_error_truncated_after_nine_continuation_bytes() {
        let err =
            VarLong::decode(&mut [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80].as_slice())
                .expect_err("should fail");
        assert!(matches!(err, DecodeError::Incomplete { .. }));
    }

    #[test]
    fn decode_error_all_ten_continuation_bits_set() {
        let err = VarLong::decode(
            &mut [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80].as_slice(),
        )
        .expect_err("should fail");
        assert!(matches!(err, DecodeError::InvalidVarInt));
    }

    #[test]
    fn decode_error_tenth_byte_overflow() {
        // 10th byte = 0x02: bit 1 set, value would exceed u64::MAX
        let err = VarLong::decode(
            &mut [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x02].as_slice(),
        )
        .expect_err("should fail");
        assert!(matches!(err, DecodeError::InvalidVarInt));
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
    fn encode_u32_max() {
        assert_eq!(encode_to_vec(u64::from(u32::MAX)), &[
            0xFF, 0xFF, 0xFF, 0xFF, 0x0F
        ]);
    }

    #[test]
    fn encode_i64_max() {
        assert_eq!(encode_to_vec(i64::MAX.cast_unsigned()), &[
            0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F
        ]);
    }

    #[test]
    fn encode_i64_min() {
        assert_eq!(encode_to_vec(i64::MIN.cast_unsigned()), &[
            0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01
        ]);
    }

    #[test]
    fn encode_u64_max() {
        assert_eq!(encode_to_vec(u64::MAX), &[
            0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01
        ]);
    }

    #[test]
    fn encode_appends_to_existing_buffer() {
        let mut buf = BytesMut::new();
        buf.put_u8(0xAA);
        VarLong::new(1).encode(&mut buf);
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
            u64::from(u32::MAX),
            i64::MAX.cast_unsigned(),
            i64::MIN.cast_unsigned(),
            u64::MAX,
        ] {
            round_trip(value);
        }
    }

    #[test]
    fn round_trip_powers_of_two() {
        for exp in 0..64_u32 {
            round_trip(1_u64.wrapping_shl(exp));
        }
    }
}
