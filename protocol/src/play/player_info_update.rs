use uuid::Uuid;

use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::{
    Error,
    Result,
};
use crate::login::login_finished::Property;
use crate::types::TextComponent;

#[derive(Debug)]
pub struct PlayerInfoUpdate {
    // enum-set / bit-set
    pub actions: u8,
    pub players: Vec<Player>,
}

impl Decode for PlayerInfoUpdate {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        let actions = decoder.decode_u8()?;

        let players_len = decoder.decode_varint()?;
        let players_len = usize::try_from(players_len).map_err(|_| Error::NegativeLength)?;

        let mut players = Vec::with_capacity(players_len);

        for _ in 0..players_len {
            players.push(Player::decode(decoder, actions)?);
        }

        Ok(Self {
            actions,
            players,
        })
    }
}

impl Encode for PlayerInfoUpdate {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_u8(self.actions);
        encoder.encode_array(&self.players);
    }
}

#[derive(Debug)]
pub struct Player {
    pub uuid: Uuid,
    pub actions: Vec<PlayerAction>,
}

impl Player {
    fn decode<D: Decoder>(
        decoder: &mut D,
        action_bit_set: u8,
    ) -> Result<Self> {
        Ok(Self {
            uuid: Uuid::decode(decoder)?,
            actions: PlayerAction::decode_all(decoder, action_bit_set)?,
        })
    }
}

impl Encode for Player {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        self.uuid.encode(encoder);
        for action in &self.actions {
            action.encode(encoder);
        }
    }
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
        display_name: Option<TextComponent>,
    },
    UpdateListPriority {
        priority: i32,
    },
    UpdateHat {
        visible: bool,
    },
}

impl PlayerAction {
    fn decode_all<D: Decoder>(
        decoder: &mut D,
        action_bit_set: u8,
    ) -> Result<Vec<Self>> {
        let mut actions = Vec::with_capacity(action_bit_set.count_ones() as usize);

        if action_bit_set & 0x01 != 0 {
            actions.push(Self::AddPlayer {
                name: decoder.decode_string()?,
                property: decoder.decode_vec()?,
            });
        }

        if action_bit_set & 0x02 != 0 {
            actions.push(Self::InitializeChat {
                data: decoder.decode_prefixed_option()?,
            });
        }

        if action_bit_set & 0x04 != 0 {
            actions.push(Self::UpdateGameMode {
                game_mode: decoder.decode_varint()?,
            });
        }

        if action_bit_set & 0x08 != 0 {
            actions.push(Self::UpdateListed {
                listed: decoder.decode_bool()?,
            });
        }

        if action_bit_set & 0x10 != 0 {
            actions.push(Self::UpdateLatency {
                ping: decoder.decode_varint()?,
            });
        }

        if action_bit_set & 0x20 != 0 {
            actions.push(Self::UpdateDisplayName {
                display_name: decoder.decode_prefixed_option()?,
            });
        }

        if action_bit_set & 0x40 != 0 {
            actions.push(Self::UpdateListPriority {
                priority: decoder.decode_varint()?,
            });
        }

        if action_bit_set & 0x80 != 0 {
            actions.push(Self::UpdateHat {
                visible: decoder.decode_bool()?,
            });
        }

        Ok(actions)
    }
}

impl Encode for PlayerAction {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        match self {
            Self::AddPlayer {
                name,
                property,
            } => {
                encoder.encode_str(name);
                encoder.encode_array(property);
            }
            Self::InitializeChat {
                data,
            } => {
                encoder.encode_prefixed_option(data);
            }
            Self::UpdateGameMode {
                game_mode,
            } => {
                encoder.encode_varint(*game_mode);
            }
            Self::UpdateListed {
                listed,
            } => {
                encoder.encode_bool(*listed);
            }
            Self::UpdateLatency {
                ping,
            } => {
                encoder.encode_varint(*ping);
            }
            Self::UpdateDisplayName {
                display_name,
            } => {
                encoder.encode_prefixed_option(display_name);
            }
            Self::UpdateListPriority {
                priority,
            } => {
                encoder.encode_varint(*priority);
            }
            Self::UpdateHat {
                visible,
            } => {
                encoder.encode_bool(*visible);
            }
        }
    }
}

#[derive(Debug)]
pub struct Data {
    pub chat_session_id: Uuid,
    pub public_key_expiry_time: i64,
    pub encoded_public_key: Vec<u8>,
    pub public_key_signature: Vec<u8>,
}

impl Decode for Data {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Self {
            chat_session_id: Uuid::decode(decoder)?,
            public_key_expiry_time: decoder.decode_i64()?,
            encoded_public_key: decoder.decode_bytes()?,
            public_key_signature: decoder.decode_bytes()?,
        })
    }
}

impl Encode for Data {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        self.chat_session_id.encode(encoder);
        encoder.encode_i64(self.public_key_expiry_time);
        encoder.encode_bytes(&self.encoded_public_key);
        encoder.encode_bytes(&self.public_key_signature);
    }
}
