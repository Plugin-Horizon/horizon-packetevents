//! Ported from packetevents (https://github.com/retrooper/packetevents), Copyright (C) 2026
//! retrooper and contributors, GPL-3.0-or-later. See NOTICE.
//!
//! Small wire types shared by the generated wrappers (`gen_wrappers.py`): the codecs Horizon's
//! protocol crate writes by hand (holder ids, signatures, hashed and delimited item slots ...).

pub(crate) use super::{read_item, read_list, read_opt, write_opt};
use super::RawParticle;
use crate::horizon_packetevents_core::pe::codec::{Error, Reader, Registry, Result, Writer};
use crate::horizon_packetevents_core::pe::nbt::Tag;

/// A holder reference as written: registry id plus one; 0 (an inline value) is not supported.
pub(crate) fn read_holder_id(r: &mut Reader) -> Result<i32> {
    match r.varint()? {
        0 => Err(Error::new("inline registry values are not supported")),
        id => Ok(id.wrapping_sub(1)),
    }
}

/// `MessageSignature.Packed`: a cache index (`(index, None)`) or a full 256-byte signature
/// (`(-1, Some(bytes))`).
pub(crate) fn read_packed_signature(r: &mut Reader) -> Result<(i32, Option<Vec<u8>>)> {
    match r.varint()? {
        0 => Ok((-1, Some(r.bytes(256)?.to_vec()))),
        id if id > 0 => Ok((id - 1, None)),
        id => Err(Error::new(format!("message signature index {id}"))),
    }
}

pub(crate) fn write_packed_signature(w: &mut Writer, v: &(i32, Option<Vec<u8>>)) {
    w.varint(v.0 + 1);
    if let Some(sig) = &v.1 {
        w.raw(sig);
    }
}

/// `FilterMask`: 0 pass through, 1 fully filtered, 2 partially (with the bits as longs).
pub(crate) fn read_filter_mask(r: &mut Reader) -> Result<(i32, Vec<i64>)> {
    let kind = r.varint()?;
    let longs = if kind == 2 { r.long_array()? } else { Vec::new() };
    Ok((kind, longs))
}

pub(crate) fn write_filter_mask(w: &mut Writer, v: &(i32, Vec<i64>)) {
    w.varint(v.0);
    if v.0 == 2 {
        w.long_array(&v.1);
    }
}

/// An optional tag behind its length, as a dialog's custom click answers it (`End` is none).
pub(crate) fn read_click_payload(r: &mut Reader) -> Result<Option<Tag>> {
    let n = r.count(65536)?;
    let tag = Reader::new(r.bytes(n)?).nbt()?;
    Ok((tag != Tag::End).then_some(tag))
}

pub(crate) fn write_click_payload(w: &mut Writer, v: &Option<Tag>) {
    let mut tag = Writer::new();
    tag.nbt(v.as_ref().unwrap_or(&Tag::End));
    w.varint(tag.data.len() as i32);
    w.raw(&tag.data);
}

/// A hashed item stack (`HashedStack`): the item, the count and the hashes of the components
/// the client sees (the container click carries these instead of full stacks).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HashedStack {
    pub item: i32,
    pub count: i32,
    /// Component type id and the 32-bit hash of its value.
    pub added: Vec<(i32, i32)>,
    pub removed: Vec<i32>,
}

impl HashedStack {
    #[cfg(test)]
    pub(crate) fn sample() -> HashedStack {
        HashedStack { item: 3, count: 2, added: vec![(1, 99), (2, -5)], removed: vec![7] }
    }
}

pub(crate) fn read_hashed(r: &mut Reader) -> Result<Option<HashedStack>> {
    if !r.bool()? {
        return Ok(None);
    }
    let item = r.varint()?;
    let count = r.varint()?;
    let added = read_list(r, 256, |r| Ok((r.varint()?, r.i32()?)))?;
    let removed = read_list(r, 256, |r| r.varint())?;
    Ok(Some(HashedStack { item, count, added, removed }))
}

pub(crate) fn write_hashed(w: &mut Writer, v: &Option<HashedStack>) {
    match v {
        None => w.bool(false),
        Some(h) => {
            w.bool(true);
            w.varint(h.item);
            w.varint(h.count);
            w.varint(h.added.len() as i32);
            for (k, hash) in &h.added {
                w.varint(*k);
                w.i32(*hash);
            }
            w.varint(h.removed.len() as i32);
            for k in &h.removed {
                w.varint(*k);
            }
        }
    }
}

/// An item stack whose components are each behind their length (the creative inventory slot):
/// kept as the bytes, the count is the first VarInt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DelimitedItem(pub Vec<u8>);

impl DelimitedItem {
    pub fn empty() -> DelimitedItem {
        DelimitedItem(vec![0])
    }

    /// The stack size (0 for an empty slot).
    pub fn count(&self) -> i32 {
        Reader::new(&self.0).varint().unwrap_or(0)
    }

    #[cfg(test)]
    pub(crate) fn sample() -> DelimitedItem {
        // count 1, item 5, one added component (id 3, 2 bytes), none removed
        DelimitedItem(vec![1, 5, 1, 0, 3, 2, 9, 9])
    }
}

pub(crate) fn read_delimited(r: &mut Reader, _reg: &dyn Registry) -> Result<DelimitedItem> {
    let start = r.peek();
    let mut m = Reader::new(start);
    let count = m.varint()?;
    if count > 0 {
        m.varint()?;
        let added = m.count(65536)?;
        let removed = m.count(65536)?;
        for _ in 0..added {
            m.varint()?;
            let len = m.count(m.remaining())?;
            m.skip(len)?;
        }
        for _ in 0..removed {
            m.varint()?;
        }
    }
    Ok(DelimitedItem(r.bytes(m.position())?.to_vec()))
}

pub(crate) fn write_delimited(w: &mut Writer, v: &DelimitedItem) {
    w.raw(&v.0);
}

/// A particle: its type VarInt and the payload that type takes, measured by the registry.
pub(crate) fn read_particle(r: &mut Reader, reg: &dyn Registry) -> Result<RawParticle> {
    let n = reg.particle_len(r.peek())?;
    Ok(RawParticle(r.bytes(n)?.to_vec()))
}


/// The `minecraft:game_rule` registry in id order (26.4.1): `ServerboundSetGameRulePacket` names a rule by its id.
pub const GAME_RULES: [&str; 59] = [
    "minecraft:advance_time",
    "minecraft:advance_weather",
    "minecraft:allow_entering_nether_using_portals",
    "minecraft:block_drops",
    "minecraft:block_explosion_drop_decay",
    "minecraft:command_blocks_work",
    "minecraft:command_block_output",
    "minecraft:drowning_damage",
    "minecraft:elytra_movement_check",
    "minecraft:ender_pearls_vanish_on_death",
    "minecraft:entity_drops",
    "minecraft:fall_damage",
    "minecraft:fire_damage",
    "minecraft:fire_spread_radius_around_player",
    "minecraft:forgive_dead_players",
    "minecraft:freeze_damage",
    "minecraft:global_sound_events",
    "minecraft:immediate_respawn",
    "minecraft:keep_inventory",
    "minecraft:lava_source_conversion",
    "minecraft:limited_crafting",
    "minecraft:locator_bar",
    "minecraft:log_admin_commands",
    "minecraft:max_block_modifications",
    "minecraft:max_command_forks",
    "minecraft:max_command_sequence_length",
    "minecraft:max_entity_cramming",
    "minecraft:max_minecart_speed",
    "minecraft:max_snow_accumulation_height",
    "minecraft:mob_drops",
    "minecraft:mob_explosion_drop_decay",
    "minecraft:mob_griefing",
    "minecraft:natural_health_regeneration",
    "minecraft:player_movement_check",
    "minecraft:players_nether_portal_creative_delay",
    "minecraft:players_nether_portal_default_delay",
    "minecraft:players_sleeping_percentage",
    "minecraft:projectiles_can_break_blocks",
    "minecraft:pvp",
    "minecraft:raids",
    "minecraft:random_tick_speed",
    "minecraft:reduced_debug_info",
    "minecraft:respawn_radius",
    "minecraft:send_command_feedback",
    "minecraft:show_advancement_messages",
    "minecraft:show_death_messages",
    "minecraft:spawner_blocks_work",
    "minecraft:spawn_mobs",
    "minecraft:spawn_monsters",
    "minecraft:spawn_patrols",
    "minecraft:spawn_phantoms",
    "minecraft:spawn_wandering_traders",
    "minecraft:spawn_wardens",
    "minecraft:spectators_generate_chunks",
    "minecraft:spread_vines",
    "minecraft:tnt_explodes",
    "minecraft:tnt_explosion_drop_decay",
    "minecraft:universal_anger",
    "minecraft:water_source_conversion",
];

/// A game rule by its registry id; the id one past the registry is followed by the rule's identifier.
pub(crate) fn read_game_rule_id(r: &mut Reader) -> Result<String> {
    let id = r.varint()?;
    match usize::try_from(id) {
        Ok(i) if i < GAME_RULES.len() => Ok(GAME_RULES[i].to_owned()),
        Ok(i) if i == GAME_RULES.len() => r.identifier(),
        _ => Err(Error::new(format!("game rule id {id}"))),
    }
}

pub(crate) fn write_game_rule_id(w: &mut Writer, name: &str) {
    let full = if name.contains(':') { name.to_owned() } else { format!("minecraft:{name}") };
    match GAME_RULES.iter().position(|n| *n == full) {
        Some(i) => w.varint(i as i32),
        None => {
            w.varint(GAME_RULES.len() as i32);
            w.identifier(&full);
        }
    }
}

/// `ByteBufCodecs.map(STRING_UTF8, STRING_UTF8)`: a count, then each key and value.
pub(crate) fn read_properties(r: &mut Reader) -> Result<Vec<(String, String)>> {
    read_list(r, 1 << 16, |r| Ok((r.string(32767)?, r.string(32767)?)))
}

pub(crate) fn write_properties(w: &mut Writer, v: &[(String, String)]) {
    w.varint(v.len() as i32);
    for (k, val) in v {
        w.string(k);
        w.string(val);
    }
}
