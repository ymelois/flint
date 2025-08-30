use codec::dec::Decode;
use codec::enc::Encode;

#[derive(Debug, Decode, Encode)]
pub struct ClientInformation {
    locale: String,
    view_distance: i8,
    chat_mode: ChatMode,
    chat_colors: bool,
    displayed_skin_parts: u8,
    main_hand: MainHand,
    enable_text_filtering: bool,
    allow_server_listings: bool,
    particle_status: ParticleStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Decode, Encode)]
#[codec(varint)]
pub enum ChatMode {
    Enabled = 0,
    CommandsOnly = 1,
    Hidden = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Decode, Encode)]
#[codec(varint)]
pub enum MainHand {
    Left = 0,
    Right = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Decode, Encode)]
#[codec(varint)]
pub enum ParticleStatus {
    All = 0,
    Decreased = 1,
    Minimal = 2,
}
