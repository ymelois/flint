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
use crate::login::login_finished::Property;
use crate::types::TextComponent;

#[derive(Debug)]
pub struct PlayerInfoUpdate {
    // enum-set / bit-set
    pub actions: u8,
    pub players: Vec<Player>,
}

impl Decode for PlayerInfoUpdate {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let actions = decoder.decode_u8()?;
        let players = decoder.decode_vec_with(|decoder| Player::decode(decoder, actions))?;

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
    ) -> Result<(), Error> {
        encoder.encode_u8(self.actions)?;
        encoder.encode_slice_with(&self.players, |encoder, player| player.encode(encoder))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Player {
    pub uuid: Uuid,
    pub actions: PlayerActions,
}

impl Player {
    fn decode<D: Decoder>(
        decoder: &mut D,
        action_bit_set: u8,
    ) -> Result<Self, Error> {
        Ok(Self {
            uuid: Uuid::decode(decoder)?,
            actions: PlayerActions::decode(decoder, action_bit_set)?,
        })
    }
}

impl Encode for Player {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        self.uuid.encode(encoder)?;
        self.actions.encode(encoder)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct PlayerActions {
    pub add_player: Option<AddPlayer>,
    pub initialize_chat: Option<InitializeChat>,
    pub update_game_mode: Option<UpdateGameMode>,
    pub update_listed: Option<UpdateListed>,
    pub update_latency: Option<UpdateLatency>,
    pub update_display_name: Option<UpdateDisplayName>,
    pub update_list_priority: Option<UpdateListPriority>,
    pub update_hat: Option<UpdateHat>,
}

impl PlayerActions {
    fn decode<D: Decoder>(
        decoder: &mut D,
        action_bit_set: u8,
    ) -> Result<Self, Error> {
        macro_rules! decode_if {
            ($mask:expr, $result:expr) => {
                if action_bit_set & $mask != 0 {
                    Some($result?)
                } else {
                    None
                }
            };
        }

        Ok(Self {
            add_player: decode_if!(0x01, AddPlayer::decode(decoder)),
            initialize_chat: decode_if!(0x02, InitializeChat::decode(decoder)),
            update_game_mode: decode_if!(0x04, UpdateGameMode::decode(decoder)),
            update_listed: decode_if!(0x08, UpdateListed::decode(decoder)),
            update_latency: decode_if!(0x10, UpdateLatency::decode(decoder)),
            update_display_name: decode_if!(0x20, UpdateDisplayName::decode(decoder)),
            update_list_priority: decode_if!(0x40, UpdateListPriority::decode(decoder)),
            update_hat: decode_if!(0x80, UpdateHat::decode(decoder)),
        })
    }
}

impl Encode for PlayerActions {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        macro_rules! encode_if {
            ($option:expr) => {
                if let Some(value) = $option {
                    value.encode(encoder)?;
                }
            };
        }

        encode_if!(&self.add_player);
        encode_if!(&self.initialize_chat);
        encode_if!(&self.update_game_mode);
        encode_if!(&self.update_listed);
        encode_if!(&self.update_latency);
        encode_if!(&self.update_display_name);
        encode_if!(&self.update_list_priority);
        encode_if!(&self.update_hat);

        Ok(())
    }
}

#[derive(Debug)]
pub struct AddPlayer {
    pub name: String,
    pub property: Vec<Property>,
}

impl Decode for AddPlayer {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            name: decoder.decode_string()?,
            property: decoder.decode_vec_with(Property::decode)?,
        })
    }
}

impl Encode for AddPlayer {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.name)?;
        encoder.encode_slice_with(&self.property, |encoder, property| property.encode(encoder))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct InitializeChat {
    pub data: Option<Data>,
}

impl Decode for InitializeChat {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            data: decoder.decode_prefixed_option_with(Data::decode)?,
        })
    }
}

impl Encode for InitializeChat {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_prefixed_option_with(&self.data, |encoder, data| data.encode(encoder))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct UpdateGameMode {
    pub game_mode: i32,
}

impl Decode for UpdateGameMode {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            game_mode: decoder.decode_varint()?,
        })
    }
}

impl Encode for UpdateGameMode {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(self.game_mode)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct UpdateListed {
    pub listed: bool,
}

impl Decode for UpdateListed {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            listed: decoder.decode_bool()?,
        })
    }
}

impl Encode for UpdateListed {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_bool(self.listed)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct UpdateLatency {
    pub ping: i32,
}

impl Decode for UpdateLatency {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            ping: decoder.decode_varint()?,
        })
    }
}

impl Encode for UpdateLatency {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(self.ping)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct UpdateDisplayName {
    pub display_name: Option<TextComponent>,
}

impl Decode for UpdateDisplayName {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            display_name: decoder.decode_prefixed_option_with(TextComponent::decode)?,
        })
    }
}

impl Encode for UpdateDisplayName {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_prefixed_option_with(&self.display_name, |encoder, display_name| {
            display_name.encode(encoder)
        })?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct UpdateListPriority {
    pub priority: i32,
}

impl Decode for UpdateListPriority {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            priority: decoder.decode_varint()?,
        })
    }
}

impl Encode for UpdateListPriority {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(self.priority)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct UpdateHat {
    pub visible: bool,
}

impl Decode for UpdateHat {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            visible: decoder.decode_bool()?,
        })
    }
}

impl Encode for UpdateHat {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_bool(self.visible)?;
        Ok(())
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
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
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
    ) -> Result<(), Error> {
        self.chat_session_id.encode(encoder)?;
        encoder.encode_i64(self.public_key_expiry_time)?;
        encoder.encode_bytes(&self.encoded_public_key)?;
        encoder.encode_bytes(&self.public_key_signature)?;
        Ok(())
    }
}
