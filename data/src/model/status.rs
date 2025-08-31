use codec::dec::Decode;
use codec::enc::Encode;
use json::JsonValue;

#[derive(Debug, Decode, Encode)]
pub struct StatusResponse {
    pub response: JsonValue,
}
