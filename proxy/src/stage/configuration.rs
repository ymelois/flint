use packet_io::{
    Packet,
    PacketId as _,
};
use protocol::configuration::{
    ClearDialog,
    ClientInformation,
    ClientboundCustomPayload,
    ClientboundFinishConfiguration,
    ClientboundKeepAlive,
    ClientboundSelectKnownPacks,
    CookieRequest,
    CookieResponse,
    CustomClickAction,
    CustomReportDetails,
    Disconnect,
    Ping,
    Pong,
    RegistryData,
    ResetChat,
    ResourcePack,
    ResourcePackPop,
    ResourcePackPush,
    ServerLinks,
    ServerboundCustomPayload,
    ServerboundFinishConfiguration,
    ServerboundKeepAlive,
    ServerboundSelectKnownPacks,
    ShowDialog,
    StoreCookie,
    Transfer,
    UpdateEnabledFeatures,
    UpdateTags,
};
use tracing::debug;

use crate::context::{
    ConnectionContext,
    ConnectionStage,
    PlayerContext,
    ProxyContext,
};
use crate::error::{
    Error,
    Result,
};
use crate::packet::FromPacket as _;

#[allow(
    clippy::too_many_lines,
    reason = "Large match statement for packet handling"
)]
pub async fn handle_clientbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        CookieRequest::ID => {
            let cookie_request = CookieRequest::from_packet(packet)?;
            debug!("Received: {cookie_request:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ClientboundCustomPayload::ID => {
            let custom_payload = ClientboundCustomPayload::from_packet(packet)?;
            debug!("Received: {custom_payload:?}");

            conn_context.client.write_packet(packet).await?;
        }
        Disconnect::ID => {
            let disconnect = Disconnect::from_packet(packet)?;
            debug!("Received: {disconnect:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ClientboundFinishConfiguration::ID => {
            let clientbound_finish_configuration =
                ClientboundFinishConfiguration::from_packet(packet)?;
            debug!("Received: {clientbound_finish_configuration:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ClientboundKeepAlive::ID => {
            let keep_alive = ClientboundKeepAlive::from_packet(packet)?;
            debug!("Received: {keep_alive:?}");

            conn_context.client.write_packet(packet).await?;
        }
        Ping::ID => {
            let ping = Ping::from_packet(packet)?;
            debug!("Received: {ping:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ResetChat::ID => {
            let reset_chat = ResetChat::from_packet(packet)?;
            debug!("Received: {reset_chat:?}");

            conn_context.client.write_packet(packet).await?;
        }
        RegistryData::ID => {
            let registry_data = RegistryData::from_packet(packet)?;
            debug!("Received: {registry_data:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ResourcePackPop::ID => {
            let resource_pack_pop = ResourcePackPop::from_packet(packet)?;
            debug!("Received: {resource_pack_pop:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ResourcePackPush::ID => {
            let resource_pack_push = ResourcePackPush::from_packet(packet)?;
            debug!("Received: {resource_pack_push:?}");

            conn_context.client.write_packet(packet).await?;
        }
        StoreCookie::ID => {
            let store_cookie = StoreCookie::from_packet(packet)?;
            debug!("Received: {store_cookie:?}");

            conn_context.client.write_packet(packet).await?;
        }
        Transfer::ID => {
            let transfer = Transfer::from_packet(packet)?;
            debug!("Received: {transfer:?}");

            conn_context.client.write_packet(packet).await?;
        }
        UpdateEnabledFeatures::ID => {
            let update_enabled_features = UpdateEnabledFeatures::from_packet(packet)?;
            debug!("Received: {update_enabled_features:?}");

            conn_context.client.write_packet(packet).await?;
        }
        UpdateTags::ID => {
            let update_tags = UpdateTags::from_packet(packet)?;
            debug!("Received: {update_tags:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ClientboundSelectKnownPacks::ID => {
            let select_known_packs = ClientboundSelectKnownPacks::from_packet(packet)?;
            debug!("Received: {select_known_packs:?}");

            conn_context.client.write_packet(packet).await?;
        }
        CustomReportDetails::ID => {
            let custom_report_details = CustomReportDetails::from_packet(packet)?;
            debug!("Received: {custom_report_details:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ServerLinks::ID => {
            let server_links = ServerLinks::from_packet(packet)?;
            debug!("Received: {server_links:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ClearDialog::ID => {
            let clear_dialog = ClearDialog::from_packet(packet)?;
            debug!("Received: {clear_dialog:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ShowDialog::ID => {
            let show_dialog = ShowDialog::from_packet(packet)?;
            debug!("Received: {show_dialog:?}");

            conn_context.client.write_packet(packet).await?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}

pub async fn handle_serverbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        ClientInformation::ID => {
            let client_information = ClientInformation::from_packet(packet)?;
            debug!("Received: {client_information:?}");

            conn_context.server.write_packet(packet).await?;
        }
        CookieResponse::ID => {
            let cookie_response = CookieResponse::from_packet(packet)?;
            debug!("Received: {cookie_response:?}");

            conn_context.server.write_packet(packet).await?;
        }
        ServerboundCustomPayload::ID => {
            let serverbound_custom_payload = ServerboundCustomPayload::from_packet(packet)?;
            debug!("Received: {serverbound_custom_payload:?}");

            conn_context.server.write_packet(packet).await?;
        }
        ServerboundFinishConfiguration::ID => {
            let serverbound_finish_configuration =
                ServerboundFinishConfiguration::from_packet(packet)?;
            debug!("Received: {serverbound_finish_configuration:?}");

            conn_context.server.write_packet(packet).await?;

            conn_context.stage = ConnectionStage::Play;
        }
        ServerboundKeepAlive::ID => {
            let serverbound_keep_alive = ServerboundKeepAlive::from_packet(packet)?;
            debug!("Received: {serverbound_keep_alive:?}");

            conn_context.server.write_packet(packet).await?;
        }
        Pong::ID => {
            let pong = Pong::from_packet(packet)?;
            debug!("Received: {pong:?}");

            conn_context.server.write_packet(packet).await?;
        }
        ResourcePack::ID => {
            let resource_pack = ResourcePack::from_packet(packet)?;
            debug!("Received: {resource_pack:?}");

            conn_context.server.write_packet(packet).await?;
        }
        ServerboundSelectKnownPacks::ID => {
            let serverbound_select_known_packs = ServerboundSelectKnownPacks::from_packet(packet)?;
            debug!("Received: {serverbound_select_known_packs:?}");

            conn_context.server.write_packet(packet).await?;
        }
        CustomClickAction::ID => {
            let custom_click_action = CustomClickAction::from_packet(packet)?;
            debug!("Received: {custom_click_action:?}");

            conn_context.server.write_packet(packet).await?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}
