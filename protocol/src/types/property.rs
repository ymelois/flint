use alloc::string::String;

use bytebuf::reader::ByteBufRead;
use bytebuf::writer::ByteBufWrite;
use bytebuf::{
    BufError,
    ByteBufReader,
    ByteBufWriter,
};

#[cfg_attr(feature = "serde", derive(serde_derive::Deserialize))]
#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub value: String,
    pub signature: Option<String>,
}

impl ByteBufRead for Property {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self, BufError> {
        let name = reader.read()?;
        let value = reader.read()?;

        let has_signature = reader.read_bool()?;
        let signature = if has_signature {
            Some(reader.read()?)
        } else {
            None
        };

        Ok(Self {
            name,
            value,
            signature,
        })
    }
}

impl ByteBufWrite for Property {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write(&self.name);
        writer.write(&self.value);

        let has_signature = self.signature.is_some();
        writer.write_bool(has_signature);

        if has_signature {
            writer.write(&self.signature);
        }
    }
}
