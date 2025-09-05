use alloc::string::String;
use alloc::vec::Vec;

use bytebuf::reader::ByteBufRead;
use bytebuf::writer::ByteBufWrite;
use bytebuf::{
    BufError,
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

use crate::types::{
    Property,
    Uuid,
};

#[derive(Debug)]
pub struct ClientboundPlayerInfoUpdate {
    // enum-set / bit-set
    pub actions: u8,
    pub players: Vec<PlayerInfo>,
}

#[derive(Debug)]
pub struct PlayerInfo {
    pub uuid: Uuid,
    pub actions: Vec<PlayerAction>,
}

#[derive(Debug)]
pub enum PlayerAction {
    AddPlayer {
        name: String,
        property: Vec<Property>,
    },
    InitializeChat {
        data: Option<Data>,
    },
    UpdateGameMode {
        game_mode: i32,
    },
    UpdateListed {
        listed: bool,
    },
    UpdateLatency {
        ping: i32,
    },
    UpdateDisplayName {
        display_name: Option<Vec<u8>>,
    },
    UpdateListPriority {
        priority: i32,
    },
    UpdateHat {
        visible: bool,
    },
}

#[derive(Debug)]
pub struct Data {
    pub chat_session_id: Uuid,
    pub public_key_expiry_time: i64,
    pub encoded_public_key: Vec<u8>,
    pub public_key_signature: Vec<u8>,
}

impl ClientboundPlayerInfoUpdate {
    const ID: i32 = 0x3F;
}

impl TryFrom<&Packet> for ClientboundPlayerInfoUpdate {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        let actions_bit_set = reader.read_u8()?;
        let action_count = actions_bit_set.count_ones();

        let players_len = reader.read_varint()?;
        let players_len = if players_len < 0 {
            return Err(PacketError::Data(BufError::NegativeLength));
        } else {
            players_len.cast_unsigned() as usize
        };

        let mut players = Vec::with_capacity(players_len);

        for _ in 0..players_len {
            let uuid = reader.read()?;

            let mut actions = Vec::with_capacity(action_count as usize);

            if actions_bit_set & 0b0000_0001 != 0 {
                let add_player = PlayerAction::AddPlayer {
                    name: reader.read()?,
                    property: reader.read()?,
                };

                actions.push(add_player);
            }
            if actions_bit_set & 0b0000_0010 != 0 {
                let has_data = reader.read_bool()?;
                let data = if has_data { Some(reader.read()?) } else { None };

                let initialize_chat = PlayerAction::InitializeChat {
                    data,
                };

                actions.push(initialize_chat);
            }
            if actions_bit_set & 0b0000_0100 != 0 {
                let update_game_mode = PlayerAction::UpdateGameMode {
                    game_mode: reader.read_varint()?,
                };

                actions.push(update_game_mode);
            }
            if actions_bit_set & 0b0000_1000 != 0 {
                let update_listed = PlayerAction::UpdateListed {
                    listed: reader.read_bool()?,
                };

                actions.push(update_listed);
            }
            if actions_bit_set & 0b0001_0000 != 0 {
                let update_latency = PlayerAction::UpdateLatency {
                    ping: reader.read_varint()?,
                };

                actions.push(update_latency);
            }
            if actions_bit_set & 0b0010_0000 != 0 {
                let has_display_name = reader.read_bool()?;
                let display_name = if has_display_name {
                    Some(reader.read()?)
                } else {
                    None
                };

                let update_display_name = PlayerAction::UpdateDisplayName {
                    display_name,
                };

                actions.push(update_display_name);
            }
            if actions_bit_set & 0b0100_0000 != 0 {
                let update_list_priority = PlayerAction::UpdateListPriority {
                    priority: reader.read_varint()?,
                };

                actions.push(update_list_priority);
            }
            if actions_bit_set & 0b1000_0000 != 0 {
                let update_hat = PlayerAction::UpdateHat {
                    visible: reader.read_bool()?,
                };

                actions.push(update_hat);
            }

            players.push(PlayerInfo {
                uuid,
                actions,
            });
        }

        Ok(Self {
            actions: actions_bit_set,
            players,
        })
    }
}

impl From<&ClientboundPlayerInfoUpdate> for Packet {
    fn from(value: &ClientboundPlayerInfoUpdate) -> Self {
        let mut writer = ByteBufWriter::new(Vec::new());

        writer.write(value.actions);
        writer.write(&value.players);

        Self {
            id: ClientboundPlayerInfoUpdate::ID,
            data: writer.into_inner(),
        }
    }
}

impl ByteBufWrite for PlayerInfo {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write(self.uuid);

        for action in &self.actions {
            writer.write(action);
        }
    }
}

impl ByteBufWrite for PlayerAction {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        match self {
            Self::AddPlayer {
                name,
                property,
            } => {
                writer.write(name);
                writer.write(property);
            }
            Self::InitializeChat {
                data,
            } => {
                writer.write_bool(data.is_some());
                if let Some(data) = data {
                    writer.write(data);
                }
            }
            Self::UpdateGameMode {
                game_mode,
            } => {
                writer.write_varint(*game_mode);
            }
            Self::UpdateListed {
                listed,
            } => {
                writer.write_bool(*listed);
            }
            Self::UpdateLatency {
                ping,
            } => {
                writer.write_varint(*ping);
            }
            Self::UpdateDisplayName {
                display_name,
            } => {
                writer.write_bool(display_name.is_some());
                if let Some(display_name) = display_name {
                    writer.write(display_name);
                }
            }
            Self::UpdateListPriority {
                priority,
            } => {
                writer.write_varint(*priority);
            }
            Self::UpdateHat {
                visible,
            } => {
                writer.write_bool(*visible);
            }
        }
    }
}

impl ByteBufRead for Data {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self, BufError> {
        let chat_session_id = reader.read()?;
        let public_key_expiry_time = reader.read()?;
        let encoded_public_key = reader.read()?;
        let public_key_signature = reader.read()?;

        Ok(Self {
            chat_session_id,
            public_key_expiry_time,
            encoded_public_key,
            public_key_signature,
        })
    }
}

impl ByteBufWrite for Data {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write(self.chat_session_id);
        writer.write(self.public_key_expiry_time);
        writer.write(&self.encoded_public_key);
        writer.write(&self.public_key_signature);
    }
}
