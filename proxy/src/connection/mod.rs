mod state;

use alloc::sync::Arc;
use core::time::Duration;
use std::net::TcpStream;

use data::packet::Packet;

pub use self::state::ConnectionStage;
use self::state::ConnectionState;
use crate::error::{
    Error,
    ErrorContext as _,
};

#[derive(Debug)]
pub struct Connection {
    client: TcpStream,
    server: TcpStream,
    server_host: Arc<str>,
    server_port: u16,
    state: ConnectionState,
}

impl Connection {
    pub fn new(
        client: &TcpStream,
        server: &TcpStream,
        server_host: &str,
        server_port: u16,
    ) -> Result<Self, Error> {
        let client = client.try_clone().map_err(Error::TcpStreamClone)?;
        let server = server.try_clone().map_err(Error::TcpStreamClone)?;

        _ = client.set_nodelay(true);
        _ = server.set_nodelay(true);

        let timeout = Duration::from_millis(200);

        client
            .set_read_timeout(Some(timeout))
            .expect("non zero timeout");
        server
            .set_read_timeout(Some(timeout))
            .expect("non zero timeout");

        Ok(Self {
            client,
            server,
            server_host: Arc::from(server_host),
            server_port,
            state: ConnectionState::default(),
        })
    }

    pub fn try_clone(&self) -> Result<Self, Error> {
        let client = self.client.try_clone().map_err(Error::TcpStreamClone)?;
        let server = self.server.try_clone().map_err(Error::TcpStreamClone)?;

        Ok(Self {
            client,
            server,
            server_host: Arc::clone(&self.server_host),
            server_port: self.server_port,
            state: self.state.clone(),
        })
    }

    pub fn server_host(&self) -> &str { &self.server_host }

    pub fn server_port(&self) -> u16 { self.server_port }

    pub fn read_client(&mut self) -> Result<Packet, Error> {
        let packet = Packet::read_packet(&mut self.client, self.state.packet_min_compression())
            .map_err(Error::from)
            .err_context("Failed to read packet from client")?;
        Ok(packet)
    }

    pub fn read_server(&mut self) -> Result<Packet, Error> {
        let packet = Packet::read_packet(&mut self.server, self.state.packet_min_compression())
            .map_err(Error::from)
            .err_context("Failed to read packet from server")?;
        Ok(packet)
    }

    pub fn write_client(
        &mut self,
        packet: &Packet,
    ) -> Result<(), Error> {
        packet
            .write_packet(&mut self.client, self.state.packet_min_compression())
            .map_err(Error::from)
            .err_context("Failed to write packet to client")?;
        Ok(())
    }

    pub fn write_server(
        &mut self,
        packet: &Packet,
    ) -> Result<(), Error> {
        packet
            .write_packet(&mut self.server, self.state.packet_min_compression())
            .map_err(Error::from)
            .err_context("Failed to write packet to server")?;
        Ok(())
    }

    pub fn stage(&self) -> ConnectionStage { self.state.stage() }

    pub fn set_stage(
        &mut self,
        stage: ConnectionStage,
    ) {
        self.state.set_stage(stage);
    }

    pub fn set_packet_min_compression(
        &self,
        min_compression: i32,
    ) {
        self.state.set_packet_min_compression(min_compression);
    }
}
