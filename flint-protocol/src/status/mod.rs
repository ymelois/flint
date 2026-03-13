mod ping_request;
mod pong_response;
mod status_request;
pub mod status_response;

pub use ping_request::PingRequest;
pub use pong_response::PongResponse;
pub use status_request::StatusRequest;
pub use status_response::StatusResponse;

// Clientbound
packet_io::impl_packet_id!(StatusResponse, 0x00);
packet_io::impl_packet_id!(PongResponse, 0x01);

// Serverbound
packet_io::impl_packet_id!(StatusRequest, 0x00);
packet_io::impl_packet_id!(PingRequest, 0x01);
