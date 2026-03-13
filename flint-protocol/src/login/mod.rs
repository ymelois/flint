mod clientbound_hello;
mod cookie_request;
mod cookie_response;
mod custom_query;
mod custom_query_answer;
mod key;
mod login_acknowledged;
mod login_compression;
mod login_disconnect;
pub mod login_finished;
mod serverbound_hello;

pub use clientbound_hello::ClientboundHello;
pub use cookie_request::CookieRequest;
pub use cookie_response::CookieResponse;
pub use custom_query::CustomQuery;
pub use custom_query_answer::CustomQueryAnswer;
pub use key::Key;
pub use login_acknowledged::LoginAcknowledged;
pub use login_compression::LoginCompression;
pub use login_disconnect::LoginDisconnect;
pub use login_finished::LoginFinished;
pub use serverbound_hello::ServerboundHello;

// Clientbound
packet_io::impl_packet_id!(LoginDisconnect, 0x00);
packet_io::impl_packet_id!(ClientboundHello, 0x01);
packet_io::impl_packet_id!(LoginFinished, 0x02);
packet_io::impl_packet_id!(LoginCompression, 0x03);
packet_io::impl_packet_id!(CustomQuery, 0x04);
packet_io::impl_packet_id!(CookieRequest, 0x05);

// Serverbound
packet_io::impl_packet_id!(ServerboundHello, 0x00);
packet_io::impl_packet_id!(Key, 0x01);
packet_io::impl_packet_id!(CustomQueryAnswer, 0x02);
packet_io::impl_packet_id!(LoginAcknowledged, 0x03);
packet_io::impl_packet_id!(CookieResponse, 0x04);
