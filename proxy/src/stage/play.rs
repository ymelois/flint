use data::packet::Packet;
use log::trace;

use crate::connection::{
    Connection,
    ConnectionStage,
};
use crate::error::Error;

#[allow(
    clippy::too_many_lines,
    reason = "Large match statement for packet handling"
)]
pub fn relay_clientbound_packet(
    connection: &mut Connection,
    packet: &Packet,
) -> Result<(), Error> {
    match packet.id {
        // 0x00 bundle_delimiter
        0x00 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x00 bundle_delimiter): {packet:?}");
        }
        // 0x01 add_entity
        0x01 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x01 add_entity): {packet:?}");
        }
        // 0x02 animate
        0x02 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x02 animate): {packet:?}");
        }
        // 0x03 award_stats
        0x03 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x03 award_stats): {packet:?}");
        }
        // 0x04 block_changed_ack
        0x04 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x04 block_changed_ack): {packet:?}");
        }
        // 0x05 block_destruction
        0x05 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x05 block_destruction): {packet:?}");
        }
        // 0x06 block_entity_data
        0x06 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x06 block_entity_data): {packet:?}");
        }
        // 0x07 block_event
        0x07 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x07 block_event): {packet:?}");
        }
        // 0x08 block_update
        0x08 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x08 block_update): {packet:?}");
        }
        // 0x09 boss_event
        0x09 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x09 boss_event): {packet:?}");
        }
        // 0x0A change_difficulty
        0x0A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0A change_difficulty): {packet:?}");
        }
        // 0x0B chunk_batch_finished
        0x0B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0B chunk_batch_finished): {packet:?}");
        }
        // 0x0C chunk_batch_start
        0x0C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0C chunk_batch_start): {packet:?}");
        }
        // 0x0D chunks_biomes
        0x0D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0D chunks_biomes): {packet:?}");
        }
        // 0x0E clear_titles
        0x0E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0E clear_titles): {packet:?}");
        }
        // 0x0F command_suggestions
        0x0F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0F command_suggestions): {packet:?}");
        }
        // 0x10 commands
        0x10 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x10 commands): {packet:?}");
        }
        // 0x11 container_close
        0x11 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x11 container_close): {packet:?}");
        }
        // 0x12 container_set_content
        0x12 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x12 container_set_content): {packet:?}");
        }
        // 0x13 container_set_data
        0x13 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x13 container_set_data): {packet:?}");
        }
        // 0x14 container_set_slot
        0x14 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x14 container_set_slot): {packet:?}");
        }
        // 0x15 cookie_request
        0x15 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x15 cookie_request): {packet:?}");
        }
        // 0x16 cooldown
        0x16 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x16 cooldown): {packet:?}");
        }
        // 0x17 custom_chat_completions
        0x17 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x17 custom_chat_completions): {packet:?}");
        }
        // 0x18 custom_payload
        0x18 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x18 custom_payload): {packet:?}");
        }
        // 0x19 damage_event
        0x19 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x19 damage_event): {packet:?}");
        }
        // 0x1A debug_sample
        0x1A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x1A debug_sample): {packet:?}");
        }
        // 0x1B delete_chat
        0x1B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x1B delete_chat): {packet:?}");
        }
        // 0x1C disconnect
        0x1C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x1C disconnect): {packet:?}");
            connection.set_stage(ConnectionStage::End);
        }
        // 0x1D disguised_chat
        0x1D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x1D disguised_chat): {packet:?}");
        }
        // 0x1E entity_event
        0x1E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x1E entity_event): {packet:?}");
        }
        // 0x1F entity_position_sync
        0x1F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x1F entity_position_sync): {packet:?}");
        }
        // 0x20 explode
        0x20 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x20 explode): {packet:?}");
        }
        // 0x21 forget_level_chunk
        0x21 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x21 forget_level_chunk): {packet:?}");
        }
        // 0x22 game_event
        0x22 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x22 game_event): {packet:?}");
        }
        // 0x23 horse_screen_open
        0x23 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x23 horse_screen_open): {packet:?}");
        }
        // 0x24 hurt_animation
        0x24 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x24 hurt_animation): {packet:?}");
        }
        // 0x25 initialize_border
        0x25 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x25 initialize_border): {packet:?}");
        }
        // 0x26 keep_alive
        0x26 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x26 keep_alive): {packet:?}");
        }
        // 0x27 level_chunk_with_light
        0x27 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x27 level_chunk_with_light): {packet:?}");
        }
        // 0x28 level_event
        0x28 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x28 level_event): {packet:?}");
        }
        // 0x29 level_particles
        0x29 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x29 level_particles): {packet:?}");
        }
        // 0x2A light_update
        0x2A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x2A light_update): {packet:?}");
        }
        // 0x2B login
        0x2B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x2B login): {packet:?}");
        }
        // 0x2C map_item_data
        0x2C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x2C map_item_data): {packet:?}");
        }
        // 0x2D merchant_offers
        0x2D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x2D merchant_offers): {packet:?}");
        }
        // 0x2E move_entity_pos
        0x2E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x2E move_entity_pos): {packet:?}");
        }
        // 0x2F move_entity_pos_rot
        0x2F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x2F move_entity_pos_rot): {packet:?}");
        }
        // 0x30 move_minecart_along_track
        0x30 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x30 move_minecart_along_track): {packet:?}");
        }
        // 0x31 move_entity_rot
        0x31 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x31 move_entity_rot): {packet:?}");
        }
        // 0x32 move_vehicle
        0x32 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x32 move_vehicle): {packet:?}");
        }
        // 0x33 open_book
        0x33 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x33 open_book): {packet:?}");
        }
        // 0x34 open_screen
        0x34 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x34 open_screen): {packet:?}");
        }
        // 0x35 open_sign_editor
        0x35 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x35 open_sign_editor): {packet:?}");
        }
        // 0x36 ping
        0x36 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x36 ping): {packet:?}");
        }
        // 0x37 pong_response
        0x37 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x37 pong_response): {packet:?}");
        }
        // 0x38 place_ghost_recipe
        0x38 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x38 place_ghost_recipe): {packet:?}");
        }
        // 0x39 player_abilities
        0x39 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x39 player_abilities): {packet:?}");
        }
        // 0x3A player_chat
        0x3A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x3A player_chat): {packet:?}");
        }
        // 0x3B player_combat_end
        0x3B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x3B player_combat_end): {packet:?}");
        }
        // 0x3C player_combat_enter
        0x3C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x3C player_combat_enter): {packet:?}");
        }
        // 0x3D player_combat_kill
        0x3D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x3D player_combat_kill): {packet:?}");
        }
        // 0x3E player_info_remove
        0x3E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x3E player_info_remove): {packet:?}");
        }
        // 0x3F player_info_update
        0x3F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x3F player_info_update): {packet:?}");
        }
        // 0x40 player_look_at
        0x40 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x40 player_look_at): {packet:?}");
        }
        // 0x41 player_position
        0x41 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x41 player_position): {packet:?}");
        }
        // 0x42 player_rotation
        0x42 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x42 player_rotation): {packet:?}");
        }
        // 0x43 recipe_book_add
        0x43 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x43 recipe_book_add): {packet:?}");
        }
        // 0x44 recipe_book_remove
        0x44 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x44 recipe_book_remove): {packet:?}");
        }
        // 0x45 recipe_book_settings
        0x45 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x45 recipe_book_settings): {packet:?}");
        }
        // 0x46 remove_entities
        0x46 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x46 remove_entities): {packet:?}");
        }
        // 0x47 remove_mob_effect
        0x47 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x47 remove_mob_effect): {packet:?}");
        }
        // 0x48 reset_score
        0x48 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x48 reset_score): {packet:?}");
        }
        // 0x49 resource_pack_pop
        0x49 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x49 resource_pack_pop): {packet:?}");
        }
        // 0x4A resource_pack_push
        0x4A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x4A resource_pack_push): {packet:?}");
        }
        // 0x4B respawn
        0x4B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x4B respawn): {packet:?}");
        }
        // 0x4C rotate_head
        0x4C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x4C rotate_head): {packet:?}");
        }
        // 0x4D section_blocks_update
        0x4D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x4D section_blocks_update): {packet:?}");
        }
        // 0x4E select_advancements_tab
        0x4E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x4E select_advancements_tab): {packet:?}");
        }
        // 0x4F server_data
        0x4F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x4F server_data): {packet:?}");
        }
        // 0x50 set_action_bar_text
        0x50 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x50 set_action_bar_text): {packet:?}");
        }
        // 0x51 set_border_center
        0x51 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x51 set_border_center): {packet:?}");
        }
        // 0x52 set_border_lerp_size
        0x52 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x52 set_border_lerp_size): {packet:?}");
        }
        // 0x53 set_border_size
        0x53 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x53 set_border_size): {packet:?}");
        }
        // 0x54 set_border_warning_delay
        0x54 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x54 set_border_warning_delay): {packet:?}");
        }
        // 0x55 set_border_warning_distance
        0x55 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x55 set_border_warning_distance): {packet:?}");
        }
        // 0x56 set_camera
        0x56 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x56 set_camera): {packet:?}");
        }
        // 0x57 set_chunk_cache_center
        0x57 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x57 set_chunk_cache_center): {packet:?}");
        }
        // 0x58 set_chunk_cache_radius
        0x58 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x58 set_chunk_cache_radius): {packet:?}");
        }
        // 0x59 set_cursor_item
        0x59 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x59 set_cursor_item): {packet:?}");
        }
        // 0x5A set_default_spawn_position
        0x5A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x5A set_default_spawn_position): {packet:?}");
        }
        // 0x5B set_display_objective
        0x5B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x5B set_display_objective): {packet:?}");
        }
        // 0x5C set_entity_data
        0x5C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x5C set_entity_data): {packet:?}");
        }
        // 0x5D set_entity_link
        0x5D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x5D set_entity_link): {packet:?}");
        }
        // 0x5E set_entity_motion
        0x5E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x5E set_entity_motion): {packet:?}");
        }
        // 0x5F set_equipment
        0x5F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x5F set_equipment): {packet:?}");
        }
        // 0x60 set_experience
        0x60 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x60 set_experience): {packet:?}");
        }
        // 0x61 set_health
        0x61 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x61 set_health): {packet:?}");
        }
        // 0x62 set_held_slot
        0x62 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x62 set_held_slot): {packet:?}");
        }
        // 0x63 set_objective
        0x63 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x63 set_objective): {packet:?}");
        }
        // 0x64 set_passengers
        0x64 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x64 set_passengers): {packet:?}");
        }
        // 0x65 set_player_inventory
        0x65 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x65 set_player_inventory): {packet:?}");
        }
        // 0x66 set_player_team
        0x66 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x66 set_player_team): {packet:?}");
        }
        // 0x67 set_score
        0x67 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x67 set_score): {packet:?}");
        }
        // 0x68 set_simulation_distance
        0x68 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x68 set_simulation_distance): {packet:?}");
        }
        // 0x69 set_subtitle_text
        0x69 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x69 set_subtitle_text): {packet:?}");
        }
        // 0x6A set_time
        0x6A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x6A set_time): {packet:?}");
        }
        // 0x6B set_title_text
        0x6B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x6B set_title_text): {packet:?}");
        }
        // 0x6C set_titles_animation
        0x6C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x6C set_titles_animation): {packet:?}");
        }
        // 0x6D sound_entity
        0x6D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x6D sound_entity): {packet:?}");
        }
        // 0x6E sound
        0x6E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x6E sound): {packet:?}");
        }
        // 0x6F start_configuration
        0x6F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x6F start_configuration): {packet:?}");
        }
        // 0x70 stop_sound
        0x70 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x70 stop_sound): {packet:?}");
        }
        // 0x71 store_cookie
        0x71 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x71 store_cookie): {packet:?}");
        }
        // 0x72 system_chat
        0x72 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x72 system_chat): {packet:?}");
        }
        // 0x73 tab_list
        0x73 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x73 tab_list): {packet:?}");
        }
        // 0x74 tag_query
        0x74 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x74 tag_query): {packet:?}");
        }
        // 0x75 take_item_entity
        0x75 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x75 take_item_entity): {packet:?}");
        }
        // 0x76 teleport_entity
        0x76 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x76 teleport_entity): {packet:?}");
        }
        // 0x77 test_instance_block_status
        0x77 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x77 test_instance_block_status): {packet:?}");
        }
        // 0x78 ticking_state
        0x78 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x78 ticking_state): {packet:?}");
        }
        // 0x79 ticking_step
        0x79 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x79 ticking_step): {packet:?}");
        }
        // 0x7A transfer
        0x7A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x6F start_configuration): {packet:?}");
            todo!("handle transfer packet");
        }
        // 0x7B update_advancements
        0x7B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x7B update_advancements): {packet:?}");
        }
        // 0x7C update_attributes
        0x7C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x7C update_attributes): {packet:?}");
        }
        // 0x7D update_mob_effect
        0x7D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x7D update_mob_effect): {packet:?}");
        }
        // 0x7E update_recipes
        0x7E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x7E update_recipes): {packet:?}");
        }
        // 0x7F update_tags
        0x7F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x7F update_tags): {packet:?}");
        }
        // 0x80 projectile_power
        0x80 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x80 projectile_power): {packet:?}");
        }
        // 0x81 custom_report_details
        0x81 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x81 custom_report_details): {packet:?}");
        }
        // 0x82 server_links
        0x82 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x82 server_links): {packet:?}");
        }
        // 0x83 waypoint
        0x83 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x83 waypoint): {packet:?}");
        }
        // 0x84 clear_dialog
        0x84 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x84 clear_dialog): {packet:?}");
        }
        // 0x85 show_dialog
        0x85 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x85 show_dialog): {packet:?}");
        }
        _ => return Err(Error::UnknownPacketId(packet.id)),
    }

    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Large match statement for packet handling"
)]
pub fn relay_serverbound_packet(
    connection: &mut Connection,
    packet: &Packet,
) -> Result<(), Error> {
    match packet.id {
        // 0x00 accept_teleportation
        0x00 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x00 accept_teleportation): {packet:?}");
        }
        // 0x01 block_entity_tag_query
        0x01 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x01 block_entity_tag_query): {packet:?}");
        }
        // 0x02 bundle_item_selected
        0x02 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x02 bundle_item_selected): {packet:?}");
        }
        // 0x03 change_difficulty
        0x03 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x03 change_difficulty): {packet:?}");
        }
        // 0x04 change_game_mode
        0x04 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x04 change_game_mode): {packet:?}");
        }
        // 0x05 chat_ack
        0x05 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x05 chat_ack): {packet:?}");
        }
        // 0x06 chat_command
        0x06 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x06 chat_command): {packet:?}");
        }
        // 0x07 chat_command_signed
        0x07 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x07 chat_command_signed): {packet:?}");
        }
        // 0x08 chat
        0x08 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x08 chat): {packet:?}");
        }
        // 0x09 chat_session_update
        0x09 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x09 chat_session_update): {packet:?}");
        }
        // 0x0A chunk_batch_received
        0x0A => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x0A chunk_batch_received): {packet:?}");
        }
        // 0x0B client_command
        0x0B => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x0B client_command): {packet:?}");
        }
        // 0x0C client_tick_end
        0x0C => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x0C client_tick_end): {packet:?}");
        }
        // 0x0D client_information
        0x0D => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x0D client_information): {packet:?}");
        }
        // 0x0E command_suggestion
        0x0E => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x0E command_suggestion): {packet:?}");
        }
        // 0x0F configuration_acknowledged
        0x0F => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x0F configuration_acknowledged): {packet:?}");
            connection.set_stage(ConnectionStage::Configuration);
        }
        // 0x10 container_button_click
        0x10 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x10 container_button_click): {packet:?}");
        }
        // 0x11 container_click
        0x11 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x11 container_click): {packet:?}");
        }
        // 0x12 container_close
        0x12 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x12 container_close): {packet:?}");
        }
        // 0x13 container_slot_state_changed
        0x13 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x13 container_slot_state_changed): {packet:?}");
        }
        // 0x14 cookie_response
        0x14 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x14 cookie_response): {packet:?}");
        }
        // 0x15 custom_payload
        0x15 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x15 custom_payload): {packet:?}");
        }
        // 0x16 debug_sample_subscription
        0x16 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x16 debug_sample_subscription): {packet:?}");
        }
        // 0x17 edit_book
        0x17 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x17 edit_book): {packet:?}");
        }
        // 0x18 entity_tag_query
        0x18 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x18 entity_tag_query): {packet:?}");
        }
        // 0x19 interact
        0x19 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x19 interact): {packet:?}");
        }
        // 0x1A jigsaw_generate
        0x1A => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x1A jigsaw_generate): {packet:?}");
        }
        // 0x1B keep_alive
        0x1B => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x1B keep_alive): {packet:?}");
        }
        // 0x1C lock_difficulty
        0x1C => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x1C lock_difficulty): {packet:?}");
        }
        // 0x1D move_player_pos
        0x1D => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x1D move_player_pos): {packet:?}");
        }
        // 0x1E move_player_pos_rot
        0x1E => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x1E move_player_pos_rot): {packet:?}");
        }
        // 0x1F move_player_rot
        0x1F => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x1F move_player_rot): {packet:?}");
        }
        // 0x20 move_player_status_only
        0x20 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x20 move_player_status_only): {packet:?}");
        }
        // 0x21 move_vehicle
        0x21 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x21 move_vehicle): {packet:?}");
        }
        // 0x22 paddle_boat
        0x22 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x22 paddle_boat): {packet:?}");
        }
        // 0x23 pick_item_from_block
        0x23 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x23 pick_item_from_block): {packet:?}");
        }
        // 0x24 pick_item_from_entity
        0x24 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x24 pick_item_from_entity): {packet:?}");
        }
        // 0x25 ping_request
        0x25 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x25 ping_request): {packet:?}");
        }
        // 0x26 place_recipe
        0x26 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x26 place_recipe): {packet:?}");
        }
        // 0x27 player_abilities
        0x27 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x27 player_abilities): {packet:?}");
        }
        // 0x28 player_action
        0x28 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x28 player_action): {packet:?}");
        }
        // 0x29 player_command
        0x29 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x29 player_command): {packet:?}");
        }
        // 0x2A player_input
        0x2A => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x2A player_input): {packet:?}");
        }
        // 0x2B player_loaded
        0x2B => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x2B player_loaded): {packet:?}");
        }
        // 0x2C pong
        0x2C => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x2C pong): {packet:?}");
        }
        // 0x2D recipe_book_change_settings
        0x2D => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x2D recipe_book_change_settings): {packet:?}");
        }
        // 0x2E recipe_book_seen_recipe
        0x2E => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x2E recipe_book_seen_recipe): {packet:?}");
        }
        // 0x2F rename_item
        0x2F => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x2F rename_item): {packet:?}");
        }
        // 0x30 resource_pack
        0x30 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x30 resource_pack): {packet:?}");
        }
        // 0x31 seen_advancements
        0x31 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x31 seen_advancements): {packet:?}");
        }
        // 0x32 select_trade
        0x32 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x32 select_trade): {packet:?}");
        }
        // 0x33 set_beacon
        0x33 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x33 set_beacon): {packet:?}");
        }
        // 0x34 set_carried_item
        0x34 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x34 set_carried_item): {packet:?}");
        }
        // 0x35 set_command_block
        0x35 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x35 set_command_block): {packet:?}");
        }
        // 0x36 set_command_minecart
        0x36 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x36 set_command_minecart): {packet:?}");
        }
        // 0x37 set_creative_mode_slot
        0x37 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x37 set_creative_mode_slot): {packet:?}");
        }
        // 0x38 set_jigsaw_block
        0x38 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x38 set_jigsaw_block): {packet:?}");
        }
        // 0x39 set_structure_block
        0x39 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x39 set_structure_block): {packet:?}");
        }
        // 0x3A set_test_block
        0x3A => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x3A set_test_block): {packet:?}");
        }
        // 0x3B sign_update
        0x3B => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x3B sign_update): {packet:?}");
        }
        // 0x3C swing
        0x3C => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x3C swing): {packet:?}");
        }
        // 0x3D teleport_to_entity
        0x3D => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x3D teleport_to_entity): {packet:?}");
        }
        // 0x3E test_instance_block_action
        0x3E => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x3E test_instance_block_action): {packet:?}");
        }
        // 0x3F use_item_on
        0x3F => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x3F use_item_on): {packet:?}");
        }
        // 0x40 use_item
        0x40 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x40 use_item): {packet:?}");
        }
        // 0x41 custom_click_action
        0x41 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x41 custom_click_action): {packet:?}");
        }
        _ => return Err(Error::UnknownPacketId(packet.id)),
    }

    Ok(())
}
