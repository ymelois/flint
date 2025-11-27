use std::io::Result;

use io_ext::{
    AsyncPeek,
    AsyncReadExt as _,
};
use tokio::io::{
    AsyncRead,
    AsyncReadExt as _,
};

use super::Frame;

#[derive(Debug)]
pub struct FrameReader<R> {
    inner: R,
    maybe_legacy: bool,
}

impl<R> FrameReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
            maybe_legacy: true,
        }
    }

    pub fn get_ref(&mut self) -> &R { &self.inner }

    pub fn get_mut(&mut self) -> &mut R { &mut self.inner }

    pub fn maybe_legacy(
        &mut self,
        maybe_legacy: bool,
    ) {
        self.maybe_legacy = maybe_legacy;
    }
}

impl<R: AsyncRead + AsyncPeek + Unpin> FrameReader<R> {
    pub async fn read_frame(&mut self) -> Result<(Frame<'static>, usize)> {
        let byte = self.inner.peek().await?;

        // Check whether we received a legacy packet
        if self.maybe_legacy && byte == 0xFE {
            // https://minecraft.wiki/w/Java_Edition_protocol/Server_List_Ping#Client_to_server
            // FE: packet identifier for a server list ping
            // 01: server list ping's payload (always 1)
            // FA: packet identifier for a plugin message
            // 00 0B: length of following string, in code units, as a short (always 11)
            // 00 4D 00 43 00 7C 00 50 00 69 00 6E 00 67 00 48 00 6F 00 73 00 74: the string
            //     MC|PingHost encoded as a UTF-16BE string
            // XX XX: length of the rest of the data, as a short.
            // XX: protocol version
            // XX XX: length of following string, in code units, as a short
            // ...: hostname the client is connecting to, encoded as a UTF-16BE string
            // XX XX XX XX: port the client is connecting to, as an int.
            let mut data = vec![0_u8; 29];
            self.inner.read_exact(&mut data).await?;

            let remaining_len = usize::from(u16::from_be_bytes([data[27], data[28]]));
            data.resize(29 + remaining_len, 0);
            self.inner.read_exact(&mut data[29..]).await?;

            return Ok((
                Frame::LegacyOwned {
                    data,
                },
                29 + remaining_len,
            ));
        } else if self.maybe_legacy && byte == 0xFF {
            // https://minecraft.wiki/w/Java_Edition_protocol/Server_List_Ping#Server_to_client
            // FF: server kick packet identifier
            // XX XX: length of the rest of the data
            // ...: 00 00 delimited fields:
            //   - §1
            //   - Protocol version
            //   - Minecraft server version
            //   - Message of the day
            //   - Current player count
            //   - Max players
            let mut data = vec![0_u8; 3];
            self.inner.read_exact(&mut data).await?;

            let remaining_len = usize::from(u16::from_be_bytes([data[1], data[2]]) * 2);
            data.resize(3 + remaining_len, 0);
            self.inner.read_exact(&mut data[3..]).await?;

            return Ok((
                Frame::LegacyOwned {
                    data,
                },
                3 + remaining_len,
            ));
        }

        let (len, read) = self.inner.read_len().await?;

        let mut data = vec![0; len];
        self.inner.read_exact(&mut data).await?;

        Ok((Frame::new_owned(data), read + len))
    }
}
