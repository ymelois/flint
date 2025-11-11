use std::fmt;

use serde::{
    Deserialize,
    de,
    forward_to_deserialize_any,
};

use crate::error::{
    Error,
    Result,
};

pub struct Deserializer<'de> {
    input: &'de [u8],
    pos: usize,
}

impl<'de> Deserializer<'de> {
    fn from_slice(input: &'de [u8]) -> Self {
        Self {
            input,
            pos: 0,
        }
    }

    fn take(
        &mut self,
        n: usize,
    ) -> Result<&'de [u8]> {
        let start = self.pos;
        let end = self.pos.checked_add(n).ok_or(Error::UnexpectedEnd)?;

        if end > self.input.len() {
            return Err(Error::UnexpectedEnd);
        }

        let slice = &self.input[start..end];
        self.pos = end;

        Ok(slice)
    }

    fn read_u16_be(&mut self) -> Result<u16> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn read_varint(&mut self) -> Result<i32> {
        const SEGMENT_MASK: u8 = 0b0111_1111;
        const CONTINUE_MASK: u8 = 0b1000_0000;

        let mut value = 0;
        let mut shift = 0;

        for _ in 0..5 {
            let byte = self.take(1)?[0];

            value |= i32::from(byte & SEGMENT_MASK) << shift;
            if (byte & CONTINUE_MASK) == 0 {
                return Ok(value);
            }
            shift += 7;
        }

        Err(Error::InvalidVarint)
    }

    fn read_len(&mut self) -> Result<usize> {
        let len = self.read_varint()?;
        usize::try_from(len).map_err(|_| Error::NegativeLength)
    }

    fn read_str(&mut self) -> Result<&'de str> {
        let len = self.read_len()?;
        let bytes = self.take(len)?;
        str::from_utf8(bytes).map_err(|_| Error::InvalidUtf8)
    }
}

impl<'de> de::Deserializer<'de> for &mut Deserializer<'de> {
    type Error = Error;

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u32 u64 f32 f64 char
        bytes byte_buf option unit unit_struct
        seq tuple tuple_struct map enum identifier ignored_any
    }

    fn deserialize_any<V>(
        self,
        _visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        unimplemented!()
    }

    fn deserialize_u16<V>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_u16(self.read_u16_be()?)
    }

    fn deserialize_str<V>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_str(self.read_str()?)
    }

    fn deserialize_string<V>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_str(self.read_str()?)
    }

    fn deserialize_newtype_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        match name {
            "VarInt" => visitor.visit_i32(self.read_varint()?),
            _ => self.deserialize_any(visitor),
        }
    }

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        struct PosSeq<'de, 'sub> {
            deserializer: &'sub mut Deserializer<'de>,
            remaining: usize,
        }

        impl<'de> de::SeqAccess<'de> for PosSeq<'de, '_> {
            type Error = Error;

            fn next_element_seed<T>(
                &mut self,
                seed: T,
            ) -> Result<Option<T::Value>, Self::Error>
            where
                T: de::DeserializeSeed<'de>,
            {
                if self.remaining == 0 {
                    return Ok(None);
                }
                self.remaining -= 1;
                let v = seed.deserialize(&mut *self.deserializer)?;
                Ok(Some(v))
            }
        }

        let remaining = fields.len();
        visitor.visit_seq(PosSeq {
            deserializer: self,
            remaining,
        })
    }

    fn is_human_readable(&self) -> bool { false }
}

pub fn from_slice<'local, T>(v: &'local [u8]) -> Result<T>
where
    T: Deserialize<'local>,
{
    let mut deserializer = Deserializer::from_slice(v);
    let t = T::deserialize(&mut deserializer)?;
    Ok(t)
}

pub fn deserialize_varint<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
    D: de::Deserializer<'de>,
{
    struct VarintVisitor;

    impl de::Visitor<'_> for VarintVisitor {
        type Value = i32;

        fn expecting(
            &self,
            formatter: &mut fmt::Formatter,
        ) -> fmt::Result {
            formatter.write_str("VarInt")
        }

        fn visit_i32<E>(
            self,
            v: i32,
        ) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(v)
        }
    }

    deserializer.deserialize_newtype_struct("VarInt", VarintVisitor)
}
