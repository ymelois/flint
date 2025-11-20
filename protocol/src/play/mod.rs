mod chat_session_update;
mod configuration_acknowledged;
pub mod player_info_update;

pub use chat_session_update::ChatSessionUpdate;
pub use configuration_acknowledged::ConfigurationAcknowledged;
pub use player_info_update::PlayerInfoUpdate;

// Clientbound
packet_io::impl_packet_id!(PlayerInfoUpdate, 0x3F);

// Serverbound
packet_io::impl_packet_id!(ChatSessionUpdate, 0x09);
packet_io::impl_packet_id!(ConfigurationAcknowledged, 0x0F);
