use std::io;

use log::debug;
use protocol::dec::{
    Decode,
    Decoder,
    from_bytes,
};
use protocol::enc::{
    Encode,
    Encoder,
};
use protocol::error::Error as ProtocolError;

use crate::context::{
    ConnectionContext,
    ProxyContext,
};
use crate::error::{
    Error,
    Result,
};
use crate::packet::{
    Packet,
    ToPacket,
};

pub fn handle_clientbound_packet<'packet_ref, CW, SW, P>(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext<CW, SW>,
    packet: P,
) -> Result<()>
where
    CW: io::Write,
    SW: io::Write,
    P: AsRef<Packet<'packet_ref>>,
{
    let packet = packet.as_ref();

    match packet.id() {
        StatusResponse::ID => {
            use self::status_response::Description;

            let mut status_response: StatusResponse = from_bytes(packet.data())?;
            debug!("Received: {status_response:?}");

            match &mut status_response.response.description {
                None => {
                    status_response.response.description = Some(Description {
                        text: "proxied by minecraft-rs 🦀".to_owned(),
                        color: Some("#d34516".to_owned()),
                        extra: None,
                    });
                }
                Some(description) => match &mut description.extra {
                    None => {
                        description.extra = Some(vec![Description {
                            text: "\nproxied by minecraft-rs 🦀".to_owned(),
                            color: Some("#d34516".to_owned()),
                            extra: None,
                        }]);
                    }
                    Some(extra) => extra.push(Description {
                        text: "\nproxied by minecraft-rs 🦀".to_owned(),
                        color: Some("#d34516".to_owned()),
                        extra: None,
                    }),
                },
            }

            debug!("Sending: {status_response:?}");

            conn_context
                .client
                .write_packet(status_response.to_packet())?;
        }
        PongResponse::ID => {
            let pong_response: PongResponse = from_bytes(packet.data())?;
            debug!("Received: {pong_response:?}");

            conn_context.client.write_packet(packet)?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}

#[derive(Debug)]
struct StatusResponse {
    pub response: status_response::Response,
}

mod status_response {
    use miniserde::{
        Deserialize,
        Serialize,
    };
    use uuid::Uuid;

    #[derive(Debug, Deserialize, Serialize)]
    pub struct Response {
        pub version: Version,
        pub players: Option<Players>,
        pub description: Option<Description>,
        pub favicon: Option<String>,
    }

    #[derive(Debug, Deserialize, Serialize)]
    pub struct Version {
        pub name: String,
        pub protocol: usize,
    }

    #[derive(Debug, Deserialize, Serialize)]
    pub struct Players {
        pub max: usize,
        pub online: usize,
        pub sample: Option<Vec<Player>>,
    }

    #[derive(Debug)]
    pub struct Player {
        pub id: Uuid,
        pub name: String,
    }

    mod player_impl {
        use std::borrow::Cow;

        use miniserde::{
            Deserialize,
            Error,
            Result,
            Serialize,
            de,
            make_place,
            ser,
        };
        use uuid::Uuid;

        use super::Player;

        impl Deserialize for Player {
            fn begin(out: &mut Option<Self>) -> &mut dyn de::Visitor {
                make_place!(Place);

                impl de::Visitor for Place<Player> {
                    fn map(&mut self) -> Result<Box<dyn de::Map + '_>> {
                        Ok(Box::new(PlayerBuilder {
                            out: &mut self.out,
                            id: None,
                            name: None,
                        }))
                    }
                }

                struct PlayerBuilder<'de> {
                    out: &'de mut Option<Player>,
                    id: Option<String>,
                    name: Option<String>,
                }

                impl de::Map for PlayerBuilder<'_> {
                    fn key(
                        &mut self,
                        k: &str,
                    ) -> Result<&mut dyn de::Visitor> {
                        match k {
                            "id" => Ok(Deserialize::begin(&mut self.id)),
                            "name" => Ok(Deserialize::begin(&mut self.name)),
                            _ => Err(Error),
                        }
                    }

                    fn finish(&mut self) -> Result<()> {
                        if let Some(id) = self.id.take()
                            && let Some(name) = self.name.take()
                        {
                            *self.out = Some(Player {
                                id: Uuid::parse_str(&id).map_err(|_| Error)?,
                                name,
                            });
                            Ok(())
                        } else {
                            Err(Error)
                        }
                    }
                }

                Place::new(out)
            }
        }

        impl Serialize for Player {
            fn begin(&self) -> ser::Fragment<'_> {
                struct PlayerSer<'ser> {
                    id: String,
                    name: &'ser str,
                    state: usize,
                }

                impl ser::Map for PlayerSer<'_> {
                    fn next(&mut self) -> Option<(Cow<'_, str>, &dyn Serialize)> {
                        let state = self.state;
                        self.state += 1;
                        match state {
                            0 => Some((Cow::Borrowed("id"), &self.id)),
                            1 => Some((Cow::Borrowed("name"), &self.name)),
                            _ => None,
                        }
                    }
                }

                ser::Fragment::Map(Box::new(PlayerSer {
                    id: self.id.to_string(),
                    name: &self.name,
                    state: 0,
                }))
            }
        }
    }

    #[derive(Debug, Serialize)]
    pub struct Description {
        pub text: String,
        pub color: Option<String>,
        pub extra: Option<Vec<Description>>,
    }

    mod description_impl {
        use miniserde::{
            Deserialize,
            Error,
            Result,
            de,
            make_place,
        };

        use super::Description;

        impl Deserialize for Description {
            fn begin(out: &mut Option<Self>) -> &mut dyn de::Visitor {
                make_place!(Place);

                impl de::Visitor for Place<Description> {
                    fn string(
                        &mut self,
                        s: &str,
                    ) -> Result<()> {
                        self.out = Some(Description {
                            text: s.to_owned(),
                            color: None,
                            extra: None,
                        });
                        Ok(())
                    }

                    fn map(&mut self) -> Result<Box<dyn de::Map + '_>> {
                        Ok(Box::new(DescriptionBuilder {
                            out: &mut self.out,
                            text: None,
                            color: None,
                            extra: None,
                        }))
                    }
                }

                struct DescriptionBuilder<'de> {
                    out: &'de mut Option<Description>,
                    text: Option<String>,
                    color: Option<String>,
                    extra: Option<Vec<Description>>,
                }

                impl de::Map for DescriptionBuilder<'_> {
                    fn key(
                        &mut self,
                        k: &str,
                    ) -> Result<&mut dyn de::Visitor> {
                        match k {
                            "text" => Ok(Deserialize::begin(&mut self.text)),
                            "color" => Ok(Deserialize::begin(&mut self.color)),
                            "extra" => Ok(Deserialize::begin(&mut self.extra)),
                            _ => Err(Error),
                        }
                    }

                    fn finish(&mut self) -> Result<()> {
                        if let Some(text) = self.text.take() {
                            *self.out = Some(Description {
                                text,
                                color: self.color.take(),
                                extra: self.extra.take(),
                            });
                            Ok(())
                        } else {
                            Err(Error)
                        }
                    }
                }

                Place::new(out)
            }
        }
    }
}

#[derive(Debug)]
struct PongResponse {
    timestamp: i64,
}

impl ToPacket for StatusResponse {
    const ID: i32 = 0x00;
}

impl ToPacket for PongResponse {
    const ID: i32 = 0x01;
}

impl Decode for StatusResponse {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, ProtocolError> {
        let raw_response = decoder.decode_string()?;
        debug!("Received status response: {raw_response}");
        let response = miniserde::json::from_str(&raw_response)
            .map_err(|_| ProtocolError::custom("Malformed JSON".to_owned()))?;

        Ok(Self {
            response,
        })
    }
}

impl Encode for StatusResponse {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        let raw_response = miniserde::json::to_string(&self.response);

        encoder.encode_str(&raw_response);
    }
}

impl Decode for PongResponse {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, ProtocolError> {
        Ok(Self {
            timestamp: decoder.decode_i64()?,
        })
    }
}

impl Encode for PongResponse {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_i64(self.timestamp);
    }
}

pub fn handle_serverbound_packet<'packet_ref, CW, SW, P>(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext<CW, SW>,
    packet: P,
) -> Result<()>
where
    CW: io::Write,
    SW: io::Write,
    P: AsRef<Packet<'packet_ref>>,
{
    let packet = packet.as_ref();

    match packet.id() {
        StatusRequest::ID => {
            let status_request: StatusRequest = from_bytes(packet.data())?;
            debug!("Received: {status_request:?}");

            conn_context.server.write_packet(packet)?;
        }
        PingRequest::ID => {
            let ping_request: PingRequest = from_bytes(packet.data())?;
            debug!("Received: {ping_request:?}");

            conn_context.server.write_packet(packet)?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}

#[derive(Debug)]
struct StatusRequest;

#[derive(Debug)]
struct PingRequest {
    timestamp: i64,
}

impl ToPacket for StatusRequest {
    const ID: i32 = 0x00;
}

impl ToPacket for PingRequest {
    const ID: i32 = 0x01;
}

impl Decode for StatusRequest {
    fn decode<D: Decoder>(_decoder: &mut D) -> Result<Self, ProtocolError> { Ok(Self) }
}

impl Encode for StatusRequest {
    fn encode<E: Encoder>(
        &self,
        _encoder: &mut E,
    ) {
    }
}

impl Decode for PingRequest {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, ProtocolError> {
        Ok(PingRequest {
            timestamp: decoder.decode_i64()?,
        })
    }
}

impl Encode for PingRequest {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_i64(self.timestamp);
    }
}
