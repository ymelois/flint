use anyhow::{
    Result,
    anyhow,
};
use framed_transport::FramedStream;
use log::{
    debug,
    trace,
};
use packet::Packet;
use protocol::play::{
    ClientboundPlayerInfoUpdate,
    PlayerAction,
    ServerboundChatSessionUpdate,
};

use crate::state::{
    ConnectionStage,
    SharedConnectionState,
};

#[allow(
    clippy::too_many_lines,
    reason = "Large match statement for packet handling"
)]
pub fn relay_clientbound_packet(
    client_stream: &mut FramedStream,
    _server_stream: &mut FramedStream,
    state: &SharedConnectionState,
    packet: &Packet,
) -> Result<()> {
    match packet.id {
        // 0x00 bundle_delimiter
        0x00 => {
            trace!("Clientbound (0x00 bundle_delimiter): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x01 add_entity
        0x01 => {
            trace!("Clientbound (0x01 add_entity): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x02 animate
        0x02 => {
            trace!("Clientbound (0x02 animate): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x03 award_stats
        0x03 => {
            trace!("Clientbound (0x03 award_stats): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x04 block_changed_ack
        0x04 => {
            trace!("Clientbound (0x04 block_changed_ack): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x05 block_destruction
        0x05 => {
            trace!("Clientbound (0x05 block_destruction): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x06 block_entity_data
        0x06 => {
            trace!("Clientbound (0x06 block_entity_data): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x07 block_event
        0x07 => {
            trace!("Clientbound (0x07 block_event): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x08 block_update
        0x08 => {
            trace!("Clientbound (0x08 block_update): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x09 boss_event
        0x09 => {
            trace!("Clientbound (0x09 boss_event): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0A change_difficulty
        0x0A => {
            trace!("Clientbound (0x0A change_difficulty): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0B chunk_batch_finished
        0x0B => {
            trace!("Clientbound (0x0B chunk_batch_finished): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0C chunk_batch_start
        0x0C => {
            trace!("Clientbound (0x0C chunk_batch_start): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0D chunks_biomes
        0x0D => {
            trace!("Clientbound (0x0D chunks_biomes): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0E clear_titles
        0x0E => {
            trace!("Clientbound (0x0E clear_titles): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0F command_suggestions
        0x0F => {
            trace!("Clientbound (0x0F command_suggestions): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x10 commands
        0x10 => {
            trace!("Clientbound (0x10 commands): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x11 container_close
        0x11 => {
            trace!("Clientbound (0x11 container_close): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x12 container_set_content
        0x12 => {
            trace!("Clientbound (0x12 container_set_content): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x13 container_set_data
        0x13 => {
            trace!("Clientbound (0x13 container_set_data): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x14 container_set_slot
        0x14 => {
            trace!("Clientbound (0x14 container_set_slot): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x15 cookie_request
        0x15 => {
            trace!("Clientbound (0x15 cookie_request): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x16 cooldown
        0x16 => {
            trace!("Clientbound (0x16 cooldown): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x17 custom_chat_completions
        0x17 => {
            trace!("Clientbound (0x17 custom_chat_completions): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x18 custom_payload
        0x18 => {
            trace!("Clientbound (0x18 custom_payload): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x19 damage_event
        0x19 => {
            trace!("Clientbound (0x19 damage_event): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x1A debug_sample
        0x1A => {
            trace!("Clientbound (0x1A debug_sample): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x1B delete_chat
        0x1B => {
            trace!("Clientbound (0x1B delete_chat): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x1C disconnect
        0x1C => {
            trace!("Clientbound (0x1C disconnect): {packet:?}");
            client_stream.write_packet(packet)?;
            state.set_stage(ConnectionStage::End);
        }
        // 0x1D disguised_chat
        0x1D => {
            trace!("Clientbound (0x1D disguised_chat): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x1E entity_event
        0x1E => {
            trace!("Clientbound (0x1E entity_event): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x1F entity_position_sync
        0x1F => {
            trace!("Clientbound (0x1F entity_position_sync): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x20 explode
        0x20 => {
            trace!("Clientbound (0x20 explode): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x21 forget_level_chunk
        0x21 => {
            trace!("Clientbound (0x21 forget_level_chunk): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x22 game_event
        0x22 => {
            trace!("Clientbound (0x22 game_event): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x23 horse_screen_open
        0x23 => {
            trace!("Clientbound (0x23 horse_screen_open): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x24 hurt_animation
        0x24 => {
            trace!("Clientbound (0x24 hurt_animation): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x25 initialize_border
        0x25 => {
            trace!("Clientbound (0x25 initialize_border): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x26 keep_alive
        0x26 => {
            trace!("Clientbound (0x26 keep_alive): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x27 level_chunk_with_light
        0x27 => {
            trace!("Clientbound (0x27 level_chunk_with_light): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x28 level_event
        0x28 => {
            trace!("Clientbound (0x28 level_event): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x29 level_particles
        0x29 => {
            trace!("Clientbound (0x29 level_particles): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x2A light_update
        0x2A => {
            trace!("Clientbound (0x2A light_update): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x2B login
        0x2B => {
            trace!("Clientbound (0x2B login): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x2C map_item_data
        0x2C => {
            trace!("Clientbound (0x2C map_item_data): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x2D merchant_offers
        0x2D => {
            trace!("Clientbound (0x2D merchant_offers): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x2E move_entity_pos
        0x2E => {
            trace!("Clientbound (0x2E move_entity_pos): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x2F move_entity_pos_rot
        0x2F => {
            trace!("Clientbound (0x2F move_entity_pos_rot): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x30 move_minecart_along_track
        0x30 => {
            trace!("Clientbound (0x30 move_minecart_along_track): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x31 move_entity_rot
        0x31 => {
            trace!("Clientbound (0x31 move_entity_rot): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x32 move_vehicle
        0x32 => {
            trace!("Clientbound (0x32 move_vehicle): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x33 open_book
        0x33 => {
            trace!("Clientbound (0x33 open_book): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x34 open_screen
        0x34 => {
            trace!("Clientbound (0x34 open_screen): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x35 open_sign_editor
        0x35 => {
            trace!("Clientbound (0x35 open_sign_editor): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x36 ping
        0x36 => {
            trace!("Clientbound (0x36 ping): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x37 pong_response
        0x37 => {
            trace!("Clientbound (0x37 pong_response): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x38 place_ghost_recipe
        0x38 => {
            trace!("Clientbound (0x38 place_ghost_recipe): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x39 player_abilities
        0x39 => {
            trace!("Clientbound (0x39 player_abilities): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x3A player_chat
        0x3A => {
            trace!("Clientbound (0x3A player_chat): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x3B player_combat_end
        0x3B => {
            trace!("Clientbound (0x3B player_combat_end): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x3C player_combat_enter
        0x3C => {
            trace!("Clientbound (0x3C player_combat_enter): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x3D player_combat_kill
        0x3D => {
            trace!("Clientbound (0x3D player_combat_kill): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x3E player_info_remove
        0x3E => {
            trace!("Clientbound (0x3E player_info_remove): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x3F player_info_update
        0x3F => {
            trace!("Clientbound (0x3F player_info_update): {packet:?}");

            let mut player_info_update = ClientboundPlayerInfoUpdate::try_from(packet)?;
            debug!("{player_info_update:?}");

            state.with_player_data(|player_data| {
                for player in &mut player_info_update.players {
                    if player.uuid == player_data.offline_uuid {
                        player.uuid = player_data.online_uuid;

                        for action in &mut player.actions {
                            if let PlayerAction::AddPlayer {
                                property, ..
                            } = action
                            {
                                property.append(&mut player_data.properties.clone());
                            }
                        }
                    }
                }
            });

            let packet = Packet::from(&player_info_update);
            client_stream.write_packet(&packet)?;
        }
        // 0x40 player_look_at
        0x40 => {
            trace!("Clientbound (0x40 player_look_at): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x41 player_position
        0x41 => {
            trace!("Clientbound (0x41 player_position): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x42 player_rotation
        0x42 => {
            trace!("Clientbound (0x42 player_rotation): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x43 recipe_book_add
        0x43 => {
            trace!("Clientbound (0x43 recipe_book_add): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x44 recipe_book_remove
        0x44 => {
            trace!("Clientbound (0x44 recipe_book_remove): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x45 recipe_book_settings
        0x45 => {
            trace!("Clientbound (0x45 recipe_book_settings): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x46 remove_entities
        0x46 => {
            trace!("Clientbound (0x46 remove_entities): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x47 remove_mob_effect
        0x47 => {
            trace!("Clientbound (0x47 remove_mob_effect): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x48 reset_score
        0x48 => {
            trace!("Clientbound (0x48 reset_score): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x49 resource_pack_pop
        0x49 => {
            trace!("Clientbound (0x49 resource_pack_pop): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x4A resource_pack_push
        0x4A => {
            trace!("Clientbound (0x4A resource_pack_push): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x4B respawn
        0x4B => {
            trace!("Clientbound (0x4B respawn): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x4C rotate_head
        0x4C => {
            trace!("Clientbound (0x4C rotate_head): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x4D section_blocks_update
        0x4D => {
            trace!("Clientbound (0x4D section_blocks_update): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x4E select_advancements_tab
        0x4E => {
            trace!("Clientbound (0x4E select_advancements_tab): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x4F server_data
        0x4F => {
            trace!("Clientbound (0x4F server_data): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x50 set_action_bar_text
        0x50 => {
            trace!("Clientbound (0x50 set_action_bar_text): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x51 set_border_center
        0x51 => {
            trace!("Clientbound (0x51 set_border_center): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x52 set_border_lerp_size
        0x52 => {
            trace!("Clientbound (0x52 set_border_lerp_size): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x53 set_border_size
        0x53 => {
            trace!("Clientbound (0x53 set_border_size): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x54 set_border_warning_delay
        0x54 => {
            trace!("Clientbound (0x54 set_border_warning_delay): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x55 set_border_warning_distance
        0x55 => {
            trace!("Clientbound (0x55 set_border_warning_distance): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x56 set_camera
        0x56 => {
            trace!("Clientbound (0x56 set_camera): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x57 set_chunk_cache_center
        0x57 => {
            trace!("Clientbound (0x57 set_chunk_cache_center): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x58 set_chunk_cache_radius
        0x58 => {
            trace!("Clientbound (0x58 set_chunk_cache_radius): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x59 set_cursor_item
        0x59 => {
            trace!("Clientbound (0x59 set_cursor_item): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x5A set_default_spawn_position
        0x5A => {
            trace!("Clientbound (0x5A set_default_spawn_position): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x5B set_display_objective
        0x5B => {
            trace!("Clientbound (0x5B set_display_objective): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x5C set_entity_data
        0x5C => {
            trace!("Clientbound (0x5C set_entity_data): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x5D set_entity_link
        0x5D => {
            trace!("Clientbound (0x5D set_entity_link): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x5E set_entity_motion
        0x5E => {
            trace!("Clientbound (0x5E set_entity_motion): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x5F set_equipment
        0x5F => {
            trace!("Clientbound (0x5F set_equipment): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x60 set_experience
        0x60 => {
            trace!("Clientbound (0x60 set_experience): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x61 set_health
        0x61 => {
            trace!("Clientbound (0x61 set_health): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x62 set_held_slot
        0x62 => {
            trace!("Clientbound (0x62 set_held_slot): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x63 set_objective
        0x63 => {
            trace!("Clientbound (0x63 set_objective): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x64 set_passengers
        0x64 => {
            trace!("Clientbound (0x64 set_passengers): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x65 set_player_inventory
        0x65 => {
            trace!("Clientbound (0x65 set_player_inventory): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x66 set_player_team
        0x66 => {
            trace!("Clientbound (0x66 set_player_team): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x67 set_score
        0x67 => {
            trace!("Clientbound (0x67 set_score): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x68 set_simulation_distance
        0x68 => {
            trace!("Clientbound (0x68 set_simulation_distance): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x69 set_subtitle_text
        0x69 => {
            trace!("Clientbound (0x69 set_subtitle_text): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x6A set_time
        0x6A => {
            trace!("Clientbound (0x6A set_time): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x6B set_title_text
        0x6B => {
            trace!("Clientbound (0x6B set_title_text): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x6C set_titles_animation
        0x6C => {
            trace!("Clientbound (0x6C set_titles_animation): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x6D sound_entity
        0x6D => {
            trace!("Clientbound (0x6D sound_entity): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x6E sound
        0x6E => {
            trace!("Clientbound (0x6E sound): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x6F start_configuration
        0x6F => {
            trace!("Clientbound (0x6F start_configuration): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x70 stop_sound
        0x70 => {
            trace!("Clientbound (0x70 stop_sound): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x71 store_cookie
        0x71 => {
            trace!("Clientbound (0x71 store_cookie): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x72 system_chat
        0x72 => {
            trace!("Clientbound (0x72 system_chat): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x73 tab_list
        0x73 => {
            trace!("Clientbound (0x73 tab_list): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x74 tag_query
        0x74 => {
            trace!("Clientbound (0x74 tag_query): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x75 take_item_entity
        0x75 => {
            trace!("Clientbound (0x75 take_item_entity): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x76 teleport_entity
        0x76 => {
            trace!("Clientbound (0x76 teleport_entity): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x77 test_instance_block_status
        0x77 => {
            trace!("Clientbound (0x77 test_instance_block_status): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x78 ticking_state
        0x78 => {
            trace!("Clientbound (0x78 ticking_state): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x79 ticking_step
        0x79 => {
            trace!("Clientbound (0x79 ticking_step): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x7A transfer
        0x7A => {
            trace!("Clientbound (0x6F start_configuration): {packet:?}");
            client_stream.write_packet(packet)?;
            todo!("handle transfer packet");
        }
        // 0x7B update_advancements
        0x7B => {
            trace!("Clientbound (0x7B update_advancements): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x7C update_attributes
        0x7C => {
            trace!("Clientbound (0x7C update_attributes): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x7D update_mob_effect
        0x7D => {
            trace!("Clientbound (0x7D update_mob_effect): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x7E update_recipes
        0x7E => {
            trace!("Clientbound (0x7E update_recipes): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x7F update_tags
        0x7F => {
            trace!("Clientbound (0x7F update_tags): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x80 projectile_power
        0x80 => {
            trace!("Clientbound (0x80 projectile_power): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x81 custom_report_details
        0x81 => {
            trace!("Clientbound (0x81 custom_report_details): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x82 server_links
        0x82 => {
            trace!("Clientbound (0x82 server_links): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x83 waypoint
        0x83 => {
            trace!("Clientbound (0x83 waypoint): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x84 clear_dialog
        0x84 => {
            trace!("Clientbound (0x84 clear_dialog): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x85 show_dialog
        0x85 => {
            trace!("Clientbound (0x85 show_dialog): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Large match statement for packet handling"
)]
pub fn relay_serverbound_packet(
    _client_stream: &mut FramedStream,
    server_stream: &mut FramedStream,
    state: &SharedConnectionState,
    packet: &Packet,
) -> Result<()> {
    match packet.id {
        // 0x00 accept_teleportation
        0x00 => {
            trace!("Serverbound (0x00 accept_teleportation): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x01 block_entity_tag_query
        0x01 => {
            trace!("Serverbound (0x01 block_entity_tag_query): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x02 bundle_item_selected
        0x02 => {
            trace!("Serverbound (0x02 bundle_item_selected): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x03 change_difficulty
        0x03 => {
            trace!("Serverbound (0x03 change_difficulty): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x04 change_game_mode
        0x04 => {
            trace!("Serverbound (0x04 change_game_mode): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x05 chat_ack
        0x05 => {
            trace!("Serverbound (0x05 chat_ack): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x06 chat_command
        0x06 => {
            trace!("Serverbound (0x06 chat_command): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x07 chat_command_signed
        0x07 => {
            trace!("Serverbound (0x07 chat_command_signed): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x08 chat
        0x08 => {
            trace!("Serverbound (0x08 chat): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x09 chat_session_update
        0x09 => {
            trace!("Serverbound (0x09 chat_session_update): {packet:?}");

            let chat_session_update = ServerboundChatSessionUpdate::try_from(packet)?;
            debug!("{chat_session_update:?}");

            // TODO: Implement chat session update

            // skip for now
            // server_stream.write_packet(packet)?;
        }
        // 0x0A chunk_batch_received
        0x0A => {
            trace!("Serverbound (0x0A chunk_batch_received): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x0B client_command
        0x0B => {
            trace!("Serverbound (0x0B client_command): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x0C client_tick_end
        0x0C => {
            trace!("Serverbound (0x0C client_tick_end): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x0D client_information
        0x0D => {
            trace!("Serverbound (0x0D client_information): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x0E command_suggestion
        0x0E => {
            trace!("Serverbound (0x0E command_suggestion): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x0F configuration_acknowledged
        0x0F => {
            trace!("Serverbound (0x0F configuration_acknowledged): {packet:?}");
            server_stream.write_packet(packet)?;
            state.set_stage(ConnectionStage::Configuration);
        }
        // 0x10 container_button_click
        0x10 => {
            trace!("Serverbound (0x10 container_button_click): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x11 container_click
        0x11 => {
            trace!("Serverbound (0x11 container_click): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x12 container_close
        0x12 => {
            trace!("Serverbound (0x12 container_close): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x13 container_slot_state_changed
        0x13 => {
            trace!("Serverbound (0x13 container_slot_state_changed): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x14 cookie_response
        0x14 => {
            trace!("Serverbound (0x14 cookie_response): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x15 custom_payload
        0x15 => {
            trace!("Serverbound (0x15 custom_payload): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x16 debug_sample_subscription
        0x16 => {
            trace!("Serverbound (0x16 debug_sample_subscription): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x17 edit_book
        0x17 => {
            trace!("Serverbound (0x17 edit_book): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x18 entity_tag_query
        0x18 => {
            trace!("Serverbound (0x18 entity_tag_query): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x19 interact
        0x19 => {
            trace!("Serverbound (0x19 interact): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x1A jigsaw_generate
        0x1A => {
            trace!("Serverbound (0x1A jigsaw_generate): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x1B keep_alive
        0x1B => {
            trace!("Serverbound (0x1B keep_alive): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x1C lock_difficulty
        0x1C => {
            trace!("Serverbound (0x1C lock_difficulty): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x1D move_player_pos
        0x1D => {
            trace!("Serverbound (0x1D move_player_pos): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x1E move_player_pos_rot
        0x1E => {
            trace!("Serverbound (0x1E move_player_pos_rot): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x1F move_player_rot
        0x1F => {
            trace!("Serverbound (0x1F move_player_rot): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x20 move_player_status_only
        0x20 => {
            trace!("Serverbound (0x20 move_player_status_only): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x21 move_vehicle
        0x21 => {
            trace!("Serverbound (0x21 move_vehicle): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x22 paddle_boat
        0x22 => {
            trace!("Serverbound (0x22 paddle_boat): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x23 pick_item_from_block
        0x23 => {
            trace!("Serverbound (0x23 pick_item_from_block): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x24 pick_item_from_entity
        0x24 => {
            trace!("Serverbound (0x24 pick_item_from_entity): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x25 ping_request
        0x25 => {
            trace!("Serverbound (0x25 ping_request): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x26 place_recipe
        0x26 => {
            trace!("Serverbound (0x26 place_recipe): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x27 player_abilities
        0x27 => {
            trace!("Serverbound (0x27 player_abilities): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x28 player_action
        0x28 => {
            trace!("Serverbound (0x28 player_action): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x29 player_command
        0x29 => {
            trace!("Serverbound (0x29 player_command): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x2A player_input
        0x2A => {
            trace!("Serverbound (0x2A player_input): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x2B player_loaded
        0x2B => {
            trace!("Serverbound (0x2B player_loaded): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x2C pong
        0x2C => {
            trace!("Serverbound (0x2C pong): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x2D recipe_book_change_settings
        0x2D => {
            trace!("Serverbound (0x2D recipe_book_change_settings): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x2E recipe_book_seen_recipe
        0x2E => {
            trace!("Serverbound (0x2E recipe_book_seen_recipe): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x2F rename_item
        0x2F => {
            trace!("Serverbound (0x2F rename_item): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x30 resource_pack
        0x30 => {
            trace!("Serverbound (0x30 resource_pack): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x31 seen_advancements
        0x31 => {
            trace!("Serverbound (0x31 seen_advancements): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x32 select_trade
        0x32 => {
            trace!("Serverbound (0x32 select_trade): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x33 set_beacon
        0x33 => {
            trace!("Serverbound (0x33 set_beacon): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x34 set_carried_item
        0x34 => {
            trace!("Serverbound (0x34 set_carried_item): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x35 set_command_block
        0x35 => {
            trace!("Serverbound (0x35 set_command_block): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x36 set_command_minecart
        0x36 => {
            trace!("Serverbound (0x36 set_command_minecart): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x37 set_creative_mode_slot
        0x37 => {
            trace!("Serverbound (0x37 set_creative_mode_slot): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x38 set_jigsaw_block
        0x38 => {
            trace!("Serverbound (0x38 set_jigsaw_block): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x39 set_structure_block
        0x39 => {
            trace!("Serverbound (0x39 set_structure_block): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x3A set_test_block
        0x3A => {
            trace!("Serverbound (0x3A set_test_block): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x3B sign_update
        0x3B => {
            trace!("Serverbound (0x3B sign_update): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x3C swing
        0x3C => {
            trace!("Serverbound (0x3C swing): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x3D teleport_to_entity
        0x3D => {
            trace!("Serverbound (0x3D teleport_to_entity): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x3E test_instance_block_action
        0x3E => {
            trace!("Serverbound (0x3E test_instance_block_action): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x3F use_item_on
        0x3F => {
            trace!("Serverbound (0x3F use_item_on): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x40 use_item
        0x40 => {
            trace!("Serverbound (0x40 use_item): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x41 custom_click_action
        0x41 => {
            trace!("Serverbound (0x41 custom_click_action): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}
