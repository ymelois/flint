use core::fmt;

use bytebuf::BufError;
use bytebuf::reader::ByteBufRead;
use bytebuf::writer::ByteBufWrite;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Uuid(pub u128);

impl fmt::Debug for Uuid {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "Uuid({self})")
    }
}

impl fmt::Display for Uuid {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(
            f,
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            self.0 >> (4 * 24) & 0xFFFF_FFFF,
            self.0 >> (4 * 20) & 0xFFFF,
            self.0 >> (4 * 16) & 0xFFFF,
            self.0 >> (4 * 12) & 0xFFFF,
            self.0 & 0xFFFF_FFFF_FFFF,
        )
    }
}

impl ByteBufRead for Uuid {
    fn read(reader: &mut bytebuf::ByteBufReader<'_>) -> Result<Self, BufError> {
        reader.read_u128().map(Self)
    }
}

impl ByteBufWrite for Uuid {
    fn write(
        &self,
        writer: &mut bytebuf::ByteBufWriter,
    ) {
        writer.write_u128(self.0);
    }
}
