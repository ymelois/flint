use codec::dec::Decode;
use codec::enc::Encode;

#[derive(Debug, Decode, Encode)]
pub struct Handshake {
    #[codec(varint)]
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub intent: Intent,
}

#[derive(Debug, Decode, Encode, Clone, Copy, PartialEq, Eq)]
#[codec(varint)]
pub enum Intent {
    Status = 1,
    Login = 2,
    Transfer = 3,
}
