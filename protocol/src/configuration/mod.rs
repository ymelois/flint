pub mod client_information;
mod serverbound_finish_configuration;

pub use client_information::ClientInformation;
pub use serverbound_finish_configuration::ServerboundFinishConfiguration;

// Clientbound
packet_io::impl_packet_id!(ClientInformation, 0x00);

// Serverbound
packet_io::impl_packet_id!(ServerboundFinishConfiguration, 0x03);
