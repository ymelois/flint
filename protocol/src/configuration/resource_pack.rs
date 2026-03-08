use uuid::Uuid;

use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::Error;

#[derive(Debug)]
pub struct ResourcePack {
    pub uuid: Uuid,
    pub result: OpResult,
}

impl Decode for ResourcePack {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            uuid: Uuid::decode(decoder)?,
            result: OpResult::decode(decoder)?,
        })
    }
}

impl Encode for ResourcePack {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        self.uuid.encode(encoder)?;
        self.result.encode(encoder)?;
        Ok(())
    }
}

#[derive(Debug)]
pub enum OpResult {
    SuccessfullyDownloaded,
    Declined,
    FailedToDownload,
    Accepted,
    Downloaded,
    InvalidUrl,
    FailedToReload,
    Discarded,
}

impl Decode for OpResult {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let value = decoder.decode_varint()?;
        match value {
            0 => Ok(Self::SuccessfullyDownloaded),
            1 => Ok(Self::Declined),
            2 => Ok(Self::FailedToDownload),
            3 => Ok(Self::Accepted),
            4 => Ok(Self::Downloaded),
            5 => Ok(Self::InvalidUrl),
            6 => Ok(Self::FailedToReload),
            7 => Ok(Self::Discarded),
            _ => Err(Error::custom(format!("Invalid result: {value}"))),
        }
    }
}

impl Encode for OpResult {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(match self {
            Self::SuccessfullyDownloaded => 0,
            Self::Declined => 1,
            Self::FailedToDownload => 2,
            Self::Accepted => 3,
            Self::Downloaded => 4,
            Self::InvalidUrl => 5,
            Self::FailedToReload => 6,
            Self::Discarded => 7,
        })?;
        Ok(())
    }
}
