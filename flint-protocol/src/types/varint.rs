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
//! rejected as [`Error::InvalidVarInt`].

use bytes::{
    Buf,
    BufMut,
};

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::Bounded;

/// A variable-length encoded `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VarInt(pub(crate) u32);

impl VarInt {
    /// Returns the underlying `u32` value.
    #[must_use]
    #[inline]
    pub const fn value(&self) -> u32 { self.0 }

    /// Returns how many bytes the encoded `VarInt` takes (1-5).
    ///
    /// Compute the encoded byte count: `ceil(bit_length / 7)`, where
    /// `bit_length` is the minimum number of bits needed to represent the
    /// value. The `| 1` ensures value = 0 is treated as having a bit
    /// length of 1, producing size = 1.
    #[must_use]
    #[inline]
    pub const fn size(&self) -> u32 {
        32_u32
            .saturating_sub((self.0 | 1).leading_zeros())
            .saturating_add(6)
            / 7
    }
}

impl From<u32> for VarInt {
    fn from(value: u32) -> Self { Self(value) }
}

impl From<i32> for VarInt {
    fn from(value: i32) -> Self { Self(value.cast_unsigned()) }
}

#[doc(hidden)]
macro_rules! impl_bounded_partial_eq {
    ($type:ty => $convert:expr) => {
        impl<const MAX: usize> core::cmp::PartialEq<$type> for Bounded<VarInt, MAX> {
            fn eq(
                &self,
                other: &$type,
            ) -> bool {
                ($convert)(&self.0).eq(other)
            }
        }

        impl<const MAX: usize> core::cmp::PartialEq<Bounded<VarInt, MAX>> for $type {
            fn eq(
                &self,
                other: &Bounded<VarInt, MAX>,
            ) -> bool {
                other.eq(self)
            }
        }
    };
    ($($type:ty => $convert:expr),+ $(,)?) => {
        $(impl_bounded_partial_eq!($type => $convert);)+
    };
}

#[doc(hidden)]
macro_rules! impl_bounded_partial_ord {
    ($type:ty => $convert:expr) => {
        impl<const MAX: usize> core::cmp::PartialOrd<$type> for Bounded<VarInt, MAX> {
            fn partial_cmp(
                &self,
                other: &$type,
            ) -> Option<core::cmp::Ordering> {
                ($convert)(&self.0).partial_cmp(other)
            }
        }

        impl<const MAX: usize> core::cmp::PartialOrd<Bounded<VarInt, MAX>> for $type {
            fn partial_cmp(
                &self,
                other: &Bounded<VarInt, MAX>,
            ) -> Option<core::cmp::Ordering> {
                other.partial_cmp(self).map(core::cmp::Ordering::reverse)
            }
        }
    };
    ($($type:ty => $convert:expr),+ $(,)?) => {
        $(impl_bounded_partial_ord!($type => $convert);)+
    };
}

#[doc(hidden)]
macro_rules! impl_partial_eq {
    ($type:ty => $convert:expr) => {
        impl core::cmp::PartialEq<$type> for VarInt {
            fn eq(
                &self,
                other: &$type,
            ) -> bool {
                ($convert)(self).eq(other)
            }
        }

        impl core::cmp::PartialEq<VarInt> for $type {
            fn eq(
                &self,
                other: &VarInt,
            ) -> bool {
                other.eq(self)
            }
        }

        impl_bounded_partial_eq!($type => $convert);
    };
    ($($type:ty => $convert:expr),+ $(,)?) => {
        $(impl_partial_eq!($type => $convert);)+
    };
}

#[doc(hidden)]
macro_rules! impl_partial_ord {
    ($type:ty => $convert:expr) => {
        impl core::cmp::PartialOrd<$type> for VarInt {
            fn partial_cmp(
                &self,
                other: &$type,
            ) -> Option<core::cmp::Ordering> {
                ($convert)(self).partial_cmp(other)
            }
        }

        impl core::cmp::PartialOrd<VarInt> for $type {
            fn partial_cmp(
                &self,
                other: &VarInt,
            ) -> Option<core::cmp::Ordering> {
                other.partial_cmp(self).map(core::cmp::Ordering::reverse)
            }
        }

        impl_bounded_partial_ord!($type => $convert);
    };
    ($($type:ty => $convert:expr),+ $(,)?) => {
        $(impl_partial_ord!($type => $convert);)+
    };
}

impl_partial_eq!(
    u32 => |x: &VarInt| x.0,
    i32 => |x: &VarInt| x.0.cast_signed(),
    usize => |x: &VarInt| x.0 as usize,
    isize => |x: &VarInt| x.0.cast_signed() as isize,
);
impl_partial_ord!(
    u32 => |x: &VarInt| x.0,
    i32 => |x: &VarInt| x.0.cast_signed(),
    usize => |x: &VarInt| x.0 as usize,
    isize => |x: &VarInt| x.0.cast_signed() as isize,
);

impl<const MAX_VALUE: usize> core::cmp::PartialEq<Bounded<VarInt, MAX_VALUE>> for VarInt {
    fn eq(
        &self,
        other: &Bounded<VarInt, MAX_VALUE>,
    ) -> bool {
        self.eq(&other.0)
    }
}

impl<const MAX_VALUE: usize> core::cmp::PartialOrd<Bounded<VarInt, MAX_VALUE>> for VarInt {
    fn partial_cmp(
        &self,
        other: &Bounded<VarInt, MAX_VALUE>,
    ) -> Option<core::cmp::Ordering> {
        self.partial_cmp(&other.0)
    }
}

impl Decode for VarInt {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        if !src.has_remaining() {
            return Err(Error::Incomplete {
                requested: 1,
                available: 0,
            });
        }

        // Copy up to 5 bytes into an 8-byte buffer so we can do a single u64 load.
        // Bytes beyond n stay zero, which have bit 7 clear and act as synthetic
        // terminators during the search below.
        let n = src.chunk().len().min(5);
        let mut buf = [0_u8; 8];
        buf[..n].copy_from_slice(&src.chunk()[..n]);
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
            return Err(Error::InvalidVarInt);
        }

        // The first terminator's byte index gives the varint length.
        // trailing_zeros finds bit 7 of the lowest terminator byte;
        // dividing by 8 gives the byte index, +1 gives the byte count.
        let size = (terminators.trailing_zeros() / 8).saturating_add(1);

        // If the first apparent terminator was a zero-padded byte past the
        // end of src, the varint was truncated: incomplete.
        #[allow(
            clippy::cast_possible_truncation,
            reason = "n is at most 5 so fits in u32"
        )]
        if size > n as u32 {
            return Err(Error::Incomplete {
                requested: size as usize,
                available: n,
            });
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

        src.advance(size as usize);

        #[allow(
            clippy::cast_possible_truncation,
            reason = "value upper bits are intentionally discarded by as u32"
        )]
        Ok(VarInt(value as u32))
    }
}

impl<const MAX_VALUE: usize> Decode for Bounded<VarInt, MAX_VALUE> {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, Error> {
        let varint = VarInt::decode(buf)?;
        let value = varint.0 as usize;
        if value > MAX_VALUE {
            Err(Error::BoundingExceeded {
                max: MAX_VALUE,
                value,
            })
        } else {
            Ok(Bounded(varint))
        }
    }
}

impl Encode for VarInt {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let v = u64::from(self.0);

        // Pack all 5 bytes with continuation bits pre-set everywhere.
        // The last byte will have its continuation bit cleared below.
        let mut packed = (v & 0x7F)
            | 0x80
            | (((v >> 7) & 0x7F | 0x80) << 8)
            | (((v >> 14) & 0x7F | 0x80) << 16)
            | (((v >> 21) & 0x7F | 0x80) << 24)
            | (((v >> 28) | 0x80) << 32);

        let size = self.size();

        // Clear bit 7 of the last byte: it must not have the continuation bit
        // set since it signals the end of the varint.
        packed &= !(0x80_u64 << size.saturating_sub(1).saturating_mul(8));

        dst.put_slice(&packed.to_le_bytes()[..size as usize]);
        Ok(())
    }
}

impl<const MAX_VALUE: usize> Encode for Bounded<VarInt, MAX_VALUE> {
    /// Encodes a `VarInt` after checking it does not exceed `MAX_VALUE`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::BoundingExceeded`] if the inner value exceeds
    /// `MAX_VALUE`.
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let value = self.0.0 as usize;
        if value > MAX_VALUE {
            return Err(Error::BoundingExceeded {
                max: MAX_VALUE,
                value,
            });
        }

        self.0.encode(dst)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    use bytes::{
        BufMut as _,
        BytesMut,
    };

    use super::*;

    fn encode_to_vec(value: u32) -> Vec<u8> {
        let mut buf = BytesMut::new();
        VarInt(value).encode(&mut buf).expect("encode failed");
        buf.to_vec()
    }

    fn round_trip(value: u32) {
        let encoded = encode_to_vec(value);
        let decoded = VarInt::decode(&mut encoded.as_slice()).expect("round-trip decode failed");
        assert_eq!(decoded.0, value);
    }

    // --- decode ---

    fn assert_decode(
        input: &[u8],
        expected_value: u32,
    ) {
        let v = VarInt::decode(&mut &input[..]).expect("decode failed");
        assert_eq!(v.0, expected_value);
    }

    #[test]
    fn decode_single_byte_zero() { assert_decode(&[0x00], 0); }

    #[test]
    fn decode_single_byte_max() {
        // 127 = 0x7F, fits in one byte with no continuation bit
        assert_decode(&[0x7F], 127);
    }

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
    fn decode_four_bytes() { assert_decode(&[0xFF, 0xFF, 0xFF, 0x7F], 268_435_455); }

    #[test]
    fn decode_five_bytes_i32_max() {
        // i32::MAX = 0x7FFF_FFFF -> [0xFF, 0xFF, 0xFF, 0xFF, 0x07]
        assert_decode(&[0xFF, 0xFF, 0xFF, 0xFF, 0x07], i32::MAX.cast_unsigned());
    }

    #[test]
    fn decode_five_bytes_i32_min() {
        // i32::MIN as u32 = 0x8000_0000 -> [0x80, 0x80, 0x80, 0x80, 0x08]
        assert_decode(&[0x80, 0x80, 0x80, 0x80, 0x08], i32::MIN.cast_unsigned());
    }

    #[test]
    fn decode_ignores_trailing_bytes() {
        // Only the first complete varint is consumed; 0xAA and 0xBB are ignored
        assert_decode(&[0x01, 0xAA, 0xBB], 1);
    }

    #[test]
    fn decode_error_empty_slice() {
        let err = VarInt::decode(&mut [].as_slice()).expect_err("should fail");
        assert!(matches!(err, Error::Incomplete { .. }));
    }

    #[test]
    fn decode_error_truncated_after_one_continuation_byte() {
        // 0x80 signals more bytes follow but there are none
        let err = VarInt::decode(&mut [0x80].as_slice()).expect_err("should fail");
        assert!(matches!(err, Error::Incomplete { .. }));
    }

    #[test]
    fn decode_error_truncated_after_four_continuation_bytes() {
        let err =
            VarInt::decode(&mut [0x80, 0x80, 0x80, 0x80].as_slice()).expect_err("should fail");
        assert!(matches!(err, Error::Incomplete { .. }));
    }

    #[test]
    fn decode_error_all_five_continuation_bits_set() {
        // No terminating byte in the 5-byte window: value exceeds u32
        let err = VarInt::decode(&mut [0x80, 0x80, 0x80, 0x80, 0x80].as_slice())
            .expect_err("should fail");
        assert!(matches!(err, Error::InvalidVarInt));
    }

    #[test]
    fn decode_error_fifth_byte_overflow() {
        // 5th byte = 0x10: bits 4-6 are set, value would exceed u32::MAX
        let err = VarInt::decode(&mut [0x80, 0x80, 0x80, 0x80, 0x10].as_slice())
            .expect_err("should fail");
        assert!(matches!(err, Error::InvalidVarInt));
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
        VarInt(1).encode(&mut buf).expect("encode failed");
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
}
