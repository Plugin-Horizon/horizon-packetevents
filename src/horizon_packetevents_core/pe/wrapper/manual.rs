//! Ported from packetevents (https://github.com/retrooper/packetevents), Copyright (C) 2026
//! retrooper and contributors, GPL-3.0-or-later. See NOTICE. The wrapper set and names follow
//! packetevents; the wire layouts are Minecraft 26.3's.
//!
//! The wrappers whose layout is too structured for the generator (`tools/gen_wrappers.py`):
//! the command tree, recipe displays, advancements, merchant offers, map patches, waypoints,
//! and the small value types the generated wrappers share with them.
#![allow(clippy::all)]

use super::support::*;
use super::{RawItem, Wrapper};
use crate::horizon_packetevents_core::pe::codec::{Error, Reader, Registry, Result, Writer};
use crate::horizon_packetevents_core::pe::nbt::Tag;
use crate::horizon_packetevents_core::pe::packet_type::*;

fn varint_len(v: i32) -> usize {
    let mut w = Writer::new();
    w.varint(v);
    w.data.len()
}

// ---------------------------------------------------------------- value types

/// `PositionPath` of an entity position sync: a straight line to the end point, or timed steps.
#[derive(Clone, Debug, PartialEq)]
pub enum PositionPath {
    Linear([f64; 3]),
    /// The steps and 26.4's `startImmediately` (true cancels the interpolation under way).
    Stepped(Vec<([f64; 3], i32)>, bool),
}

impl PositionPath {
    pub fn read(r: &mut Reader, _reg: &dyn Registry) -> Result<Self> {
        Ok(match r.varint()? {
            1 => {
                let n = r.count(r.remaining() / 25)?;
                let mut steps = Vec::with_capacity(n.min(256));
                for _ in 0..n {
                    steps.push(([r.f64()?, r.f64()?, r.f64()?], r.varint()?));
                }
                PositionPath::Stepped(steps, r.bool()?)
            }
            _ => PositionPath::Linear([r.f64()?, r.f64()?, r.f64()?]),
        })
    }

    pub fn write(&self, w: &mut Writer) {
        match self {
            PositionPath::Linear(p) => {
                w.varint(0);
                p.iter().for_each(|c| w.f64(*c));
            }
            PositionPath::Stepped(steps, start_immediately) => {
                w.varint(1);
                w.varint(steps.len() as i32);
                for (p, t) in steps {
                    p.iter().for_each(|c| w.f64(*c));
                    w.varint(*t);
                }
                w.bool(*start_immediately);
            }
        }
    }

    #[cfg(test)]
    pub fn sample() -> Self {
        PositionPath::Stepped(vec![([1.0, 2.0, 3.0], 4), ([5.0, 6.0, 7.0], 8)], true)
    }
}

/// A `Holder<Dialog>`: an entry of the dialog registry, or the dialog itself.
#[derive(Clone, Debug, PartialEq)]
pub enum DialogHolder {
    Registry(i32),
    Direct(Tag),
}

impl DialogHolder {
    pub fn read(r: &mut Reader, _reg: &dyn Registry) -> Result<Self> {
        Ok(match r.varint()? {
            0 => DialogHolder::Direct(r.nbt()?),
            id => DialogHolder::Registry(id.wrapping_sub(1)),
        })
    }

    pub fn write(&self, w: &mut Writer) {
        match self {
            DialogHolder::Registry(id) => w.varint(id + 1),
            DialogHolder::Direct(tag) => {
                w.varint(0);
                w.nbt(tag);
            }
        }
    }

    #[cfg(test)]
    pub fn sample() -> Self {
        DialogHolder::Direct(Tag::Compound(vec![("type".to_string(), Tag::String("minecraft:notice".to_string()))]))
    }
}

/// The label of a server link: a known link type id, or a custom component.
#[derive(Clone, Debug, PartialEq)]
pub enum ServerLinkKind {
    Known(i32),
    Custom(Tag),
}

/// One entry of the server links list.
#[derive(Clone, Debug, PartialEq)]
pub struct ServerLink {
    pub kind: ServerLinkKind,
    pub link: String,
}

impl ServerLink {
    pub fn read(r: &mut Reader, _reg: &dyn Registry) -> Result<Self> {
        let kind = if r.bool()? { ServerLinkKind::Known(r.varint()?) } else { ServerLinkKind::Custom(r.nbt()?) };
        Ok(ServerLink { kind, link: r.string(32767)? })
    }

    pub fn write(&self, w: &mut Writer) {
        match &self.kind {
            ServerLinkKind::Known(id) => {
                w.bool(true);
                w.varint(*id);
            }
            ServerLinkKind::Custom(tag) => {
                w.bool(false);
                w.nbt(tag);
            }
        }
        w.string(&self.link);
    }

    #[cfg(test)]
    pub fn sample() -> Self {
        ServerLink { kind: ServerLinkKind::Known(2), link: "https://example.invalid".to_string() }
    }
}

/// The part of a map that changed: a rectangle of colour indices.
#[derive(Clone, Debug, PartialEq)]
pub struct MapPatch {
    pub start_x: i32,
    pub start_y: i32,
    pub width: i32,
    pub height: i32,
    pub colors: Vec<u8>,
}

impl MapPatch {
    #[cfg(test)]
    pub fn sample() -> Self {
        MapPatch { start_x: 1, start_y: 2, width: 2, height: 2, colors: vec![1, 2, 3, 4] }
    }
}

pub(crate) fn read_map_patch(r: &mut Reader) -> Result<Option<MapPatch>> {
    let width = i32::from(r.u8()?);
    if width == 0 {
        return Ok(None);
    }
    let height = i32::from(r.u8()?);
    let start_x = i32::from(r.u8()?);
    let start_y = i32::from(r.u8()?);
    let colors = r.byte_array(r.remaining())?;
    Ok(Some(MapPatch { start_x, start_y, width, height, colors }))
}

pub(crate) fn write_map_patch(w: &mut Writer, v: &Option<MapPatch>) {
    let Some(p) = v else {
        w.u8(0);
        return;
    };
    w.u8(p.width as u8);
    w.u8(p.height as u8);
    w.u8(p.start_x as u8);
    w.u8(p.start_y as u8);
    w.byte_array(&p.colors);
}

/// What a trade costs: an item, a count, and the data components the stack must carry
/// (their number, then the components as the wire has them).
#[derive(Clone, Debug, PartialEq)]
pub struct TradeCost {
    pub item: i32,
    pub count: i32,
    pub component_count: i32,
    pub components: Vec<u8>,
}

impl TradeCost {
    fn read(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {
        let item = r.varint()?;
        let count = r.varint()?;
        let component_count = r.varint()?;
        let components = if component_count == 0 {
            Vec::new()
        } else {
            let mut s = Writer::new();
            s.varint(1);
            s.varint(item);
            s.varint(component_count);
            s.varint(0);
            let head = s.data.len();
            s.raw(r.peek());
            let total = reg.item_len(&s.data)?;
            r.bytes(total - head)?.to_vec()
        };
        Ok(TradeCost { item, count, component_count, components })
    }

    fn write(&self, w: &mut Writer) {
        w.varint(self.item);
        w.varint(self.count);
        w.varint(self.component_count);
        w.raw(&self.components);
    }

    #[cfg(test)]
    fn sample() -> Self {
        TradeCost { item: 4, count: 2, component_count: 0, components: Vec::new() }
    }
}

/// One trade of a merchant.
#[derive(Clone, Debug, PartialEq)]
pub struct TradeOffer {
    pub cost_a: TradeCost,
    pub result: RawItem,
    pub cost_b: Option<TradeCost>,
    pub out_of_stock: bool,
    pub uses: i32,
    pub max_uses: i32,
    pub xp: i32,
    pub special_price: i32,
    pub price_multiplier: f32,
    pub demand: i32,
}

impl TradeOffer {
    #[cfg(test)]
    pub fn sample() -> Self {
        TradeOffer {
            cost_a: TradeCost::sample(),
            result: RawItem::simple(1, 9),
            cost_b: Some(TradeCost::sample()),
            out_of_stock: false,
            uses: 1,
            max_uses: 12,
            xp: 5,
            special_price: -1,
            price_multiplier: 0.5,
            demand: 2,
        }
    }
}

pub(crate) fn read_offers(r: &mut Reader, reg: &dyn Registry) -> Result<Vec<TradeOffer>> {
    read_list(r, 1 << 16, |r| {
        let cost_a = TradeCost::read(r, reg)?;
        let result = read_item(r, reg)?;
        let cost_b = read_opt(r, |r| TradeCost::read(r, reg))?;
        Ok(TradeOffer {
            cost_a,
            result,
            cost_b,
            out_of_stock: r.bool()?,
            uses: r.i32()?,
            max_uses: r.i32()?,
            xp: r.i32()?,
            special_price: r.i32()?,
            price_multiplier: r.f32()?,
            demand: r.i32()?,
        })
    })
}

pub(crate) fn write_offers(w: &mut Writer, v: &Vec<TradeOffer>) {
    w.varint(v.len() as i32);
    for o in v {
        o.cost_a.write(w);
        w.raw(&o.result.0);
        write_opt(w, &o.cost_b, |w, c| c.write(w));
        w.bool(o.out_of_stock);
        w.i32(o.uses);
        w.i32(o.max_uses);
        w.i32(o.xp);
        w.i32(o.special_price);
        w.f32(o.price_multiplier);
        w.i32(o.demand);
    }
}

/// An item stack template (`ItemStackTemplate`): the item, the count and the component patch,
/// kept as the wire has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateStack(pub Vec<u8>);

impl TemplateStack {
    pub fn read(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {
        let data = r.peek();
        let mut m = Reader::new(data);
        let item = m.varint()?;
        let count = m.varint()?;
        let head = m.position();
        let mut s = Writer::new();
        s.varint(count.max(1));
        s.varint(item);
        let synth_head = s.data.len();
        s.raw(&data[head..]);
        let total = reg.item_len(&s.data)?;
        Ok(TemplateStack(r.bytes(total - synth_head + head)?.to_vec()))
    }

    pub fn write(&self, w: &mut Writer) {
        w.raw(&self.0);
    }

    /// A template with no components.
    pub fn simple(item: i32, count: i32) -> TemplateStack {
        let mut w = Writer::new();
        w.varint(item);
        w.varint(count);
        w.varint(0);
        w.varint(0);
        TemplateStack(w.data)
    }
}

/// `HolderSet<Item>`: a tag by name, or a list of item ids.
#[derive(Clone, Debug, PartialEq)]
pub enum HolderSet {
    Tag(String),
    Items(Vec<i32>),
}

impl HolderSet {
    pub fn read(r: &mut Reader) -> Result<Self> {
        let n = r.varint()?;
        if n == 0 {
            return Ok(HolderSet::Tag(r.string(32767)?));
        }
        let n = usize::try_from(n - 1).map_err(|_| Error::new("negative holder set size"))?;
        if n > r.remaining() {
            return Err(Error::new("holder set larger than the packet"));
        }
        Ok(HolderSet::Items((0..n).map(|_| r.varint()).collect::<Result<_>>()?))
    }

    pub fn write(&self, w: &mut Writer) {
        match self {
            HolderSet::Tag(name) => {
                w.varint(0);
                w.string(name);
            }
            HolderSet::Items(ids) => {
                w.varint(ids.len() as i32 + 1);
                ids.iter().for_each(|id| w.varint(*id));
            }
        }
    }
}

/// A trim pattern: a registry id, or the pattern itself.
#[derive(Clone, Debug, PartialEq)]
pub enum TrimPattern {
    Id(i32),
    Direct { asset: String, description: Tag, decal: bool },
}

/// `SlotDisplay`: what a recipe book slot shows.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotDisplay {
    Empty,
    AnyFuel,
    WithAnyPotion(Box<SlotDisplay>),
    OnlyWithComponent(Box<SlotDisplay>, i32),
    Item(i32),
    ItemStack(TemplateStack),
    Tag(HolderSet),
    Dyed { dye: Box<SlotDisplay>, target: Box<SlotDisplay> },
    SmithingTrim { base: Box<SlotDisplay>, material: Box<SlotDisplay>, pattern: TrimPattern },
    WithRemainder { input: Box<SlotDisplay>, remainder: Box<SlotDisplay> },
    Composite(Vec<SlotDisplay>),
}

const MAX_DISPLAY_DEPTH: u32 = 32;

impl SlotDisplay {
    pub fn read(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {
        Self::read_at(r, reg, 0)
    }

    fn read_at(r: &mut Reader, reg: &dyn Registry, depth: u32) -> Result<Self> {
        if depth > MAX_DISPLAY_DEPTH {
            return Err(Error::new("slot display nests too deep"));
        }
        let mut inner = |r: &mut Reader| -> Result<Box<SlotDisplay>> { Ok(Box::new(Self::read_at(r, reg, depth + 1)?)) };
        Ok(match r.varint()? {
            0 => SlotDisplay::Empty,
            1 => SlotDisplay::AnyFuel,
            2 => SlotDisplay::WithAnyPotion(inner(r)?),
            3 => SlotDisplay::OnlyWithComponent(inner(r)?, r.varint()?),
            4 => SlotDisplay::Item(r.varint()?),
            5 => SlotDisplay::ItemStack(TemplateStack::read(r, reg)?),
            6 => SlotDisplay::Tag(HolderSet::read(r)?),
            7 => SlotDisplay::Dyed { dye: inner(r)?, target: inner(r)? },
            8 => {
                let base = inner(r)?;
                let material = inner(r)?;
                let pattern = match r.varint()? {
                    0 => TrimPattern::Direct { asset: r.string(32767)?, description: r.nbt()?, decal: r.bool()? },
                    id if id > 0 => TrimPattern::Id(id - 1),
                    _ => return Err(Error::new("negative trim pattern holder")),
                };
                SlotDisplay::SmithingTrim { base, material, pattern }
            }
            9 => SlotDisplay::WithRemainder { input: inner(r)?, remainder: inner(r)? },
            10 => {
                let n = r.count(r.remaining())?;
                let mut out = Vec::with_capacity(n.min(256));
                for _ in 0..n {
                    out.push(Self::read_at(r, reg, depth + 1)?);
                }
                SlotDisplay::Composite(out)
            }
            id => return Err(Error::new(format!("unknown slot display {id}"))),
        })
    }

    pub fn write(&self, w: &mut Writer) {
        match self {
            SlotDisplay::Empty => w.varint(0),
            SlotDisplay::AnyFuel => w.varint(1),
            SlotDisplay::WithAnyPotion(d) => {
                w.varint(2);
                d.write(w);
            }
            SlotDisplay::OnlyWithComponent(d, component) => {
                w.varint(3);
                d.write(w);
                w.varint(*component);
            }
            SlotDisplay::Item(id) => {
                w.varint(4);
                w.varint(*id);
            }
            SlotDisplay::ItemStack(stack) => {
                w.varint(5);
                stack.write(w);
            }
            SlotDisplay::Tag(set) => {
                w.varint(6);
                set.write(w);
            }
            SlotDisplay::Dyed { dye, target } => {
                w.varint(7);
                dye.write(w);
                target.write(w);
            }
            SlotDisplay::SmithingTrim { base, material, pattern } => {
                w.varint(8);
                base.write(w);
                material.write(w);
                match pattern {
                    TrimPattern::Id(id) => w.varint(id.wrapping_add(1)),
                    TrimPattern::Direct { asset, description, decal } => {
                        w.varint(0);
                        w.string(asset);
                        w.nbt(description);
                        w.bool(*decal);
                    }
                }
            }
            SlotDisplay::WithRemainder { input, remainder } => {
                w.varint(9);
                input.write(w);
                remainder.write(w);
            }
            SlotDisplay::Composite(list) => {
                w.varint(10);
                w.varint(list.len() as i32);
                list.iter().for_each(|d| d.write(w));
            }
        }
    }

    #[cfg(test)]
    pub fn sample() -> Self {
        SlotDisplay::Composite(vec![
            SlotDisplay::Item(4),
            SlotDisplay::Tag(HolderSet::Tag("minecraft:planks".to_string())),
            SlotDisplay::ItemStack(TemplateStack::simple(7, 2)),
            SlotDisplay::WithRemainder { input: Box::new(SlotDisplay::AnyFuel), remainder: Box::new(SlotDisplay::Empty) },
            SlotDisplay::SmithingTrim {
                base: Box::new(SlotDisplay::Item(1)),
                material: Box::new(SlotDisplay::Item(2)),
                pattern: TrimPattern::Id(3),
            },
        ])
    }
}

fn read_displays(r: &mut Reader, reg: &dyn Registry) -> Result<Vec<SlotDisplay>> {
    read_list(r, 1 << 16, |r| SlotDisplay::read(r, reg))
}

fn write_displays(w: &mut Writer, list: &[SlotDisplay]) {
    w.varint(list.len() as i32);
    list.iter().for_each(|d| d.write(w));
}

/// `RecipeDisplay`: a recipe as the recipe book draws it.
#[derive(Clone, Debug, PartialEq)]
pub enum RecipeDisplay {
    Shapeless { ingredients: Vec<SlotDisplay>, result: SlotDisplay, station: SlotDisplay },
    Shaped { width: i32, height: i32, ingredients: Vec<SlotDisplay>, result: SlotDisplay, station: SlotDisplay },
    Furnace { ingredient: SlotDisplay, fuel: SlotDisplay, result: SlotDisplay, station: SlotDisplay, duration: i32, experience: f32 },
    Stonecutter { input: SlotDisplay, result: SlotDisplay, station: SlotDisplay },
    Smithing { template: SlotDisplay, base: SlotDisplay, addition: SlotDisplay, result: SlotDisplay, station: SlotDisplay },
}

impl RecipeDisplay {
    pub fn read(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {
        let slot = |r: &mut Reader| SlotDisplay::read(r, reg);
        Ok(match r.varint()? {
            0 => RecipeDisplay::Shapeless { ingredients: read_displays(r, reg)?, result: slot(r)?, station: slot(r)? },
            1 => {
                let (width, height) = (r.varint()?, r.varint()?);
                RecipeDisplay::Shaped { width, height, ingredients: read_displays(r, reg)?, result: slot(r)?, station: slot(r)? }
            }
            2 => RecipeDisplay::Furnace {
                ingredient: slot(r)?,
                fuel: slot(r)?,
                result: slot(r)?,
                station: slot(r)?,
                duration: r.varint()?,
                experience: r.f32()?,
            },
            3 => RecipeDisplay::Stonecutter { input: slot(r)?, result: slot(r)?, station: slot(r)? },
            4 => RecipeDisplay::Smithing { template: slot(r)?, base: slot(r)?, addition: slot(r)?, result: slot(r)?, station: slot(r)? },
            id => return Err(Error::new(format!("unknown recipe display {id}"))),
        })
    }

    pub fn write(&self, w: &mut Writer) {
        match self {
            RecipeDisplay::Shapeless { ingredients, result, station } => {
                w.varint(0);
                write_displays(w, ingredients);
                result.write(w);
                station.write(w);
            }
            RecipeDisplay::Shaped { width, height, ingredients, result, station } => {
                w.varint(1);
                w.varint(*width);
                w.varint(*height);
                write_displays(w, ingredients);
                result.write(w);
                station.write(w);
            }
            RecipeDisplay::Furnace { ingredient, fuel, result, station, duration, experience } => {
                w.varint(2);
                ingredient.write(w);
                fuel.write(w);
                result.write(w);
                station.write(w);
                w.varint(*duration);
                w.f32(*experience);
            }
            RecipeDisplay::Stonecutter { input, result, station } => {
                w.varint(3);
                input.write(w);
                result.write(w);
                station.write(w);
            }
            RecipeDisplay::Smithing { template, base, addition, result, station } => {
                w.varint(4);
                template.write(w);
                base.write(w);
                addition.write(w);
                result.write(w);
                station.write(w);
            }
        }
    }

    #[cfg(test)]
    pub fn sample() -> Self {
        RecipeDisplay::Shaped {
            width: 2,
            height: 1,
            ingredients: vec![SlotDisplay::Item(1), SlotDisplay::Empty],
            result: SlotDisplay::sample(),
            station: SlotDisplay::Item(5),
        }
    }
}

/// An entry of the recipe book add packet.
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeBookEntry {
    pub id: i32,
    pub display: RecipeDisplay,
    /// The recipe group (0 none, else the group index plus one).
    pub group: i32,
    /// `minecraft:recipe_book_category` id.
    pub category: i32,
    pub requirements: Option<Vec<HolderSet>>,
    /// 1 show a notification, 2 highlight as new.
    pub flags: i8,
}

// ---------------------------------------------------------------- command tree

/// The `minecraft:command_argument_type` registry of 26.4.1 in id order (`SerializableArgumentTypes.bootstrap`).
pub const ARGUMENT_TYPES: &[&str] = &[
    "minecraft:angle",
    "minecraft:block_pos",
    "minecraft:block_predicate",
    "minecraft:block_state",
    "minecraft:bool",
    "minecraft:column_pos",
    "minecraft:component",
    "minecraft:context_float_provider",
    "minecraft:context_int_provider",
    "minecraft:dialog",
    "minecraft:dimension",
    "minecraft:double",
    "minecraft:entity",
    "minecraft:entity_anchor",
    "minecraft:feature",
    "minecraft:float",
    "minecraft:float_range",
    "minecraft:function",
    "minecraft:game_profile",
    "minecraft:gamemode",
    "minecraft:greedy_string",
    "minecraft:heightmap",
    "minecraft:hex_color",
    "minecraft:int_range",
    "minecraft:integer",
    "minecraft:item_predicate",
    "minecraft:item_slot",
    "minecraft:item_slots",
    "minecraft:item_stack",
    "minecraft:long",
    "minecraft:loot_modifier",
    "minecraft:loot_predicate",
    "minecraft:loot_table",
    "minecraft:message",
    "minecraft:nbt_compound_tag",
    "minecraft:nbt_path",
    "minecraft:nbt_tag",
    "minecraft:objective",
    "minecraft:objective_criteria",
    "minecraft:operation",
    "minecraft:particle",
    "minecraft:pattern",
    "minecraft:quoted_string",
    "minecraft:resource",
    "minecraft:resource_location",
    "minecraft:resource_or_tag",
    "minecraft:resource_selector",
    "minecraft:rotation",
    "minecraft:score_holder",
    "minecraft:scoreboard_slot",
    "minecraft:slot_source",
    "minecraft:style",
    "minecraft:swing_animation",
    "minecraft:swizzle",
    "minecraft:team",
    "minecraft:team_color",
    "minecraft:template_mirror",
    "minecraft:template_rotation",
    "minecraft:time",
    "minecraft:uuid",
    "minecraft:vec2",
    "minecraft:vec3",
    "minecraft:word",
];

/// The `minecraft:command_suggestion_type` registry of 26.4.1 in id order.
pub const SUGGESTION_TYPES: &[&str] = &[
    "minecraft:ask_server",
    "minecraft:available_sounds",
    "minecraft:summonable_entities",
    "minecraft:post_effects",
    "minecraft:literal",
];

/// One node of the command tree: a root, a literal or an argument.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandNode {
    /// 0 root, 1 literal, 2 argument.
    pub kind: u8,
    pub executable: bool,
    pub restricted: bool,
    pub children: Vec<i32>,
    pub redirect: Option<i32>,
    pub name: String,
    /// Argument parser registry id and its property bytes (see `ARGUMENT_TYPES`).
    pub parser: Option<(i32, Vec<u8>)>,
    /// Custom suggestion provider: its type name (`minecraft:ask_server`); for `minecraft:literal` the strings follow, each after a NUL.
    pub suggestions: Option<String>,
}

/// Skips the parser properties of the argument type `id` (26.4.1: `SerializableArgument.Type.streamCodec`).
fn skip_argument_properties(r: &mut Reader, id: i32) -> Result<()> {
    let name = usize::try_from(id)
        .ok()
        .and_then(|i| ARGUMENT_TYPES.get(i))
        .ok_or_else(|| Error::new(format!("unknown argument type {id}")))?;
    let mut ranged = |r: &mut Reader, size: usize| -> Result<()> {
        let f = r.u8()?;
        if f & 1 != 0 {
            r.skip(size)?;
        }
        if f & 2 != 0 {
            r.skip(size)?;
        }
        Ok(())
    };
    match *name {
        "minecraft:integer" | "minecraft:float" | "minecraft:time" => ranged(r, 4)?,
        "minecraft:long" | "minecraft:double" => ranged(r, 8)?,
        "minecraft:entity" | "minecraft:score_holder" => {
            r.u8()?;
        }
        "minecraft:vec2" | "minecraft:vec3" => {
            r.bool()?;
        }
        // The registry the resource names.
        "minecraft:resource" | "minecraft:resource_or_tag" | "minecraft:resource_selector" => {
            r.string(32767)?;
        }
        // The pattern, then an optional trusted text component.
        "minecraft:pattern" => {
            r.string(32767)?;
            if r.bool()? {
                r.nbt_raw()?;
            }
        }
        // A `minecraft:context_key_set` registry id.
        "minecraft:context_float_provider"
        | "minecraft:context_int_provider"
        | "minecraft:loot_modifier"
        | "minecraft:loot_predicate"
        | "minecraft:loot_table"
        | "minecraft:slot_source" => {
            r.varint()?;
        }
        _ => {}
    }
    Ok(())
}

/// Separates `minecraft:literal`'s strings from its name in a node's `suggestions`.
const LITERAL_SEP: char = '\u{0}';

impl CommandNode {
    #[cfg(test)]
    fn samples() -> Vec<CommandNode> {
        vec![
            CommandNode { kind: 0, executable: false, restricted: false, children: vec![1], redirect: None, name: String::new(), parser: None, suggestions: None },
            CommandNode { kind: 1, executable: false, restricted: false, children: vec![2], redirect: None, name: "give".to_string(), parser: None, suggestions: None },
            CommandNode {
                kind: 2,
                executable: true,
                restricted: true,
                children: vec![],
                redirect: None,
                name: "count".to_string(),
                parser: Some((24, vec![1, 0, 0, 0, 1])), // minecraft:integer in 26.4.1
                suggestions: Some("minecraft:ask_server".to_string()),
            },
        ]
    }
}

// ---------------------------------------------------------------- wrappers

/// Stop a playing sound (`StopSound`): an optional source and an optional sound name.
#[derive(Clone, Debug, PartialEq)]
pub struct StopSound {
    pub source: Option<i32>,
    pub sound: Option<String>,
}

impl Wrapper for StopSound {
    const TYPE: PacketType = PacketType::PlayServer(PlayServer::STOP_SOUND);

    fn read_fields(r: &mut Reader, _reg: &dyn Registry) -> Result<Self> {
        let flags = r.u8()?;
        let source = if flags & 1 != 0 { Some(r.varint()?) } else { None };
        let sound = if flags & 2 != 0 { Some(r.string(32767)?) } else { None };
        Ok(StopSound { source, sound })
    }

    fn write_fields(&self, w: &mut Writer) {
        w.u8(u8::from(self.source.is_some()) | (u8::from(self.sound.is_some()) << 1));
        if let Some(s) = self.source {
            w.varint(s);
        }
        if let Some(s) = &self.sound {
            w.string(s);
        }
    }
}

/// The command tree (`Commands`): the nodes and the index of the root.
#[derive(Clone, Debug, PartialEq)]
pub struct DeclareCommands {
    pub nodes: Vec<CommandNode>,
    pub root: i32,
}

impl Wrapper for DeclareCommands {
    const TYPE: PacketType = PacketType::PlayServer(PlayServer::DECLARE_COMMANDS);

    fn read_fields(r: &mut Reader, _reg: &dyn Registry) -> Result<Self> {
        let n = r.count(r.remaining().min(262_144))?;
        let mut nodes = Vec::with_capacity(n.min(4096));
        for _ in 0..n {
            let flags = r.u8()?;
            let count = r.count(r.remaining())?;
            let children = (0..count).map(|_| r.varint()).collect::<Result<_>>()?;
            let redirect = if flags & 8 != 0 { Some(r.varint()?) } else { None };
            let kind = flags & 3;
            let (mut name, mut parser, mut suggestions) = (String::new(), None, None);
            if kind >= 1 {
                name = r.string(32767)?;
            }
            if kind == 2 {
                let id = r.varint()?;
                let start = r.position();
                skip_argument_properties(r, id)?;
                let end = r.position();
                // the properties are the bytes just walked over
                let props = r.peek_back(end - start);
                parser = Some((id, props.to_vec()));
                if flags & 16 != 0 {
                    // 26.4: a `command_suggestion_type` id, and for `literal` its strings.
                    let kind = r.varint()?;
                    let name = usize::try_from(kind)
                        .ok()
                        .and_then(|i| SUGGESTION_TYPES.get(i))
                        .ok_or_else(|| Error::new(format!("unknown command suggestion type {kind}")))?;
                    let mut text = (*name).to_owned();
                    if *name == "minecraft:literal" {
                        let n = r.count(r.remaining())?;
                        for _ in 0..n {
                            text.push(LITERAL_SEP);
                            text.push_str(&r.string(32767)?);
                        }
                    }
                    suggestions = Some(text);
                }
            }
            nodes.push(CommandNode { kind, executable: flags & 4 != 0, restricted: flags & 32 != 0, children, redirect, name, parser, suggestions });
        }
        Ok(DeclareCommands { nodes, root: r.varint()? })
    }

    fn write_fields(&self, w: &mut Writer) {
        w.varint(self.nodes.len() as i32);
        for n in &self.nodes {
            let mut flags = n.kind & 3;
            if n.executable {
                flags |= 4;
            }
            if n.redirect.is_some() {
                flags |= 8;
            }
            if n.suggestions.is_some() {
                flags |= 16;
            }
            if n.restricted {
                flags |= 32;
            }
            w.u8(flags);
            w.varint(n.children.len() as i32);
            n.children.iter().for_each(|c| w.varint(*c));
            if let Some(r) = n.redirect {
                w.varint(r);
            }
            if n.kind >= 1 {
                w.string(&n.name);
            }
            if n.kind == 2 {
                let (id, props) = n.parser.clone().unwrap_or((ARGUMENT_TYPES.iter().position(|t| *t == "minecraft:word").unwrap_or(0) as i32, Vec::new()));
                w.varint(id);
                w.raw(&props);
                if let Some(s) = &n.suggestions {
                    let mut parts = s.split(LITERAL_SEP);
                    let name = parts.next().unwrap_or_default();
                    w.varint(SUGGESTION_TYPES.iter().position(|t| *t == name).unwrap_or(0) as i32);
                    if name == "minecraft:literal" {
                        let values: Vec<&str> = parts.collect();
                        w.varint(values.len() as i32);
                        values.iter().for_each(|v| w.string(v));
                    }
                }
            }
        }
        w.varint(self.root);
    }
}

/// The recipe property sets and the stonecutter choices (`UpdateRecipes`).
#[derive(Clone, Debug, PartialEq)]
pub struct DeclareRecipes {
    /// Property set key and its item registry ids.
    pub properties: Vec<(String, Vec<i32>)>,
    /// Stonecutter choices: the input set and what the choice shows.
    pub stonecutter: Vec<(HolderSet, SlotDisplay)>,
}

impl Wrapper for DeclareRecipes {
    const TYPE: PacketType = PacketType::PlayServer(PlayServer::DECLARE_RECIPES);

    fn read_fields(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {
        let properties = read_list(r, 1 << 16, |r| {
            Ok((r.string(32767)?, read_list(r, 1 << 20, |r| r.varint())?))
        })?;
        let stonecutter = read_list(r, 1 << 16, |r| Ok((HolderSet::read(r)?, SlotDisplay::read(r, reg)?)))?;
        Ok(DeclareRecipes { properties, stonecutter })
    }

    fn write_fields(&self, w: &mut Writer) {
        w.varint(self.properties.len() as i32);
        for (key, items) in &self.properties {
            w.string(key);
            w.varint(items.len() as i32);
            items.iter().for_each(|i| w.varint(*i));
        }
        w.varint(self.stonecutter.len() as i32);
        for (set, display) in &self.stonecutter {
            set.write(w);
            display.write(w);
        }
    }
}

/// Recipes added to the recipe book (`RecipeBookAdd`).
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeBookAdd {
    pub entries: Vec<RecipeBookEntry>,
    /// Replaces the client's whole book.
    pub replace: bool,
}

impl Wrapper for RecipeBookAdd {
    const TYPE: PacketType = PacketType::PlayServer(PlayServer::RECIPE_BOOK_ADD);

    fn read_fields(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {
        let entries = read_list(r, 1 << 20, |r| {
            Ok(RecipeBookEntry {
                id: r.varint()?,
                display: RecipeDisplay::read(r, reg)?,
                group: r.varint()?,
                category: r.varint()?,
                requirements: read_opt(r, |r| read_list(r, 1 << 16, |r| HolderSet::read(r)))?,
                flags: r.i8()?,
            })
        })?;
        Ok(RecipeBookAdd { entries, replace: r.bool()? })
    }

    fn write_fields(&self, w: &mut Writer) {
        w.varint(self.entries.len() as i32);
        for e in &self.entries {
            w.varint(e.id);
            e.display.write(w);
            w.varint(e.group);
            w.varint(e.category);
            write_opt(w, &e.requirements, |w, list| {
                w.varint(list.len() as i32);
                list.iter().for_each(|s| s.write(w));
            });
            w.i8(e.flags);
        }
        w.bool(self.replace);
    }
}

/// The ghost recipe shown in a menu (`PlaceGhostRecipe`).
#[derive(Clone, Debug, PartialEq)]
pub struct CraftRecipeResponse {
    pub container: i32,
    pub display: RecipeDisplay,
}

impl Wrapper for CraftRecipeResponse {
    const TYPE: PacketType = PacketType::PlayServer(PlayServer::CRAFT_RECIPE_RESPONSE);

    fn read_fields(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {
        Ok(CraftRecipeResponse { container: r.varint()?, display: RecipeDisplay::read(r, reg)? })
    }

    fn write_fields(&self, w: &mut Writer) {
        w.varint(self.container);
        self.display.write(w);
    }
}

/// How an advancement is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct AdvancementDisplay {
    pub title: Tag,
    pub description: Tag,
    pub icon: TemplateStack,
    pub frame: i32,
    pub show_toast: bool,
    pub hidden: bool,
    pub background: Option<String>,
}

/// One advancement of the update packet.
#[derive(Clone, Debug, PartialEq)]
pub struct Advancement {
    pub id: String,
    pub parent: Option<String>,
    pub display: Option<AdvancementDisplay>,
    pub requirements: Vec<Vec<String>>,
    pub telemetry: bool,
    pub x: f32,
    pub y: f32,
}

/// The advancement update (`UpdateAdvancements`).
#[derive(Clone, Debug, PartialEq)]
pub struct UpdateAdvancements {
    pub reset: bool,
    pub added: Vec<Advancement>,
    pub removed: Vec<String>,
    /// Per advancement, its criteria and when each was obtained.
    pub progress: Vec<(String, Vec<(String, Option<i64>)>)>,
    pub show: bool,
}

impl Wrapper for UpdateAdvancements {
    const TYPE: PacketType = PacketType::PlayServer(PlayServer::UPDATE_ADVANCEMENTS);

    fn read_fields(r: &mut Reader, reg: &dyn Registry) -> Result<Self> {
        let reset = r.bool()?;
        let added = read_list(r, 1 << 16, |r| {
            let id = r.string(32767)?;
            let parent = read_opt(r, |r| r.string(32767))?;
            let display = read_opt(r, |r| {
                let title = r.nbt()?;
                let description = r.nbt()?;
                let icon = TemplateStack::read(r, reg)?;
                let frame = r.varint()?;
                let flags = r.i32()?;
                let background = if flags & 1 != 0 { Some(r.string(32767)?) } else { None };
                Ok(AdvancementDisplay { title, description, icon, frame, show_toast: flags & 2 != 0, hidden: flags & 4 != 0, background })
            })?;
            let requirements = read_list(r, 1 << 16, |r| read_list(r, 1 << 16, |r| r.string(32767)))?;
            let telemetry = r.bool()?;
            Ok(Advancement { id, parent, display, requirements, telemetry, x: r.f32()?, y: r.f32()? })
        })?;
        let removed = read_list(r, 1 << 16, |r| r.string(32767))?;
        let progress = read_list(r, 1 << 16, |r| {
            Ok((r.string(32767)?, read_list(r, 1 << 16, |r| Ok((r.string(32767)?, read_opt(r, |r| r.i64())?)))?))
        })?;
        Ok(UpdateAdvancements { reset, added, removed, progress, show: r.bool()? })
    }

    fn write_fields(&self, w: &mut Writer) {
        w.bool(self.reset);
        w.varint(self.added.len() as i32);
        for a in &self.added {
            w.string(&a.id);
            write_opt(w, &a.parent, |w, p| w.string(p));
            write_opt(w, &a.display, |w, d| {
                w.nbt(&d.title);
                w.nbt(&d.description);
                d.icon.write(w);
                w.varint(d.frame);
                w.i32(i32::from(d.background.is_some()) | i32::from(d.show_toast) << 1 | i32::from(d.hidden) << 2);
                if let Some(b) = &d.background {
                    w.string(b);
                }
            });
            w.varint(a.requirements.len() as i32);
            for g in &a.requirements {
                w.varint(g.len() as i32);
                g.iter().for_each(|c| w.string(c));
            }
            w.bool(a.telemetry);
            w.f32(a.x);
            w.f32(a.y);
        }
        w.varint(self.removed.len() as i32);
        self.removed.iter().for_each(|id| w.string(id));
        w.varint(self.progress.len() as i32);
        for (id, criteria) in &self.progress {
            w.string(id);
            w.varint(criteria.len() as i32);
            for (name, at) in criteria {
                w.string(name);
                write_opt(w, at, |w, t| w.i64(*t));
            }
        }
        w.bool(self.show);
    }
}

/// The client opened or closed an advancement tab (`SeenAdvancements`): action 0 is opened (with
/// the tab), 1 is closed.
#[derive(Clone, Debug, PartialEq)]
pub struct AdvancementTab {
    pub action: i32,
    pub tab: Option<String>,
}

impl Wrapper for AdvancementTab {
    const TYPE: PacketType = PacketType::PlayClient(PlayClient::ADVANCEMENT_TAB);

    fn read_fields(r: &mut Reader, _reg: &dyn Registry) -> Result<Self> {
        let action = r.varint()?;
        let tab = if action == 0 { Some(r.string(32767)?) } else { None };
        Ok(AdvancementTab { action, tab })
    }

    fn write_fields(&self, w: &mut Writer) {
        w.varint(self.action);
        if self.action == 0 {
            w.string(self.tab.as_deref().unwrap_or_default());
        }
    }
}

/// Who a waypoint is.
#[derive(Clone, Debug, PartialEq)]
pub enum WaypointId {
    Uuid(u128),
    Name(String),
}

/// Where a waypoint is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WaypointTarget {
    Empty,
    Block([i32; 3]),
    Chunk([i32; 2]),
    Azimuth(f32),
}

/// A locator bar waypoint (`TrackedWaypoint`): 0 track, 1 untrack, 2 update.
#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint {
    pub operation: i32,
    pub id: WaypointId,
    pub style: String,
    /// RGB colour as an opaque ARGB value.
    pub color: Option<i32>,
    pub target: WaypointTarget,
}

impl Wrapper for Waypoint {
    const TYPE: PacketType = PacketType::PlayServer(PlayServer::WAYPOINT);

    fn read_fields(r: &mut Reader, _reg: &dyn Registry) -> Result<Self> {
        let operation = r.varint()?;
        if !(0..=2).contains(&operation) {
            return Err(Error::new(format!("waypoint operation {operation}")));
        }
        let id = if r.bool()? { WaypointId::Uuid(r.uuid()?) } else { WaypointId::Name(r.string(32767)?) };
        let style = r.identifier()?;
        let color = read_opt(r, |r| {
            let [red, green, blue] = [r.u8()?, r.u8()?, r.u8()?].map(i32::from);
            Ok(-16_777_216 | red << 16 | green << 8 | blue)
        })?;
        let target = match r.varint()? {
            0 => WaypointTarget::Empty,
            1 => WaypointTarget::Block([r.varint()?, r.varint()?, r.varint()?]),
            2 => WaypointTarget::Chunk([r.varint()?, r.varint()?]),
            3 => WaypointTarget::Azimuth(r.f32()?),
            other => return Err(Error::new(format!("waypoint type {other}"))),
        };
        Ok(Waypoint { operation, id, style, color, target })
    }

    fn write_fields(&self, w: &mut Writer) {
        w.varint(self.operation);
        match &self.id {
            WaypointId::Uuid(u) => {
                w.bool(true);
                w.uuid(*u);
            }
            WaypointId::Name(n) => {
                w.bool(false);
                w.string(n);
            }
        }
        w.identifier(&self.style);
        write_opt(w, &self.color, |w, c| {
            for shift in [16, 8, 0] {
                w.u8((*c >> shift) as u8);
            }
        });
        match self.target {
            WaypointTarget::Empty => w.varint(0),
            WaypointTarget::Block([x, y, z]) => {
                w.varint(1);
                w.varint(x);
                w.varint(y);
                w.varint(z);
            }
            WaypointTarget::Chunk([x, z]) => {
                w.varint(2);
                w.varint(x);
                w.varint(z);
            }
            WaypointTarget::Azimuth(a) => {
                w.varint(3);
                w.f32(a);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::horizon_packetevents_core::pe::codec::BasicRegistry;

    fn round_trip<W: Wrapper + Clone + PartialEq + std::fmt::Debug>(sample: W) {
        let body = sample.to_body();
        let back = W::from_body(&body, &BasicRegistry).unwrap_or_else(|e| panic!("{:?}: {e}", W::TYPE));
        assert_eq!(back, sample, "{:?}", W::TYPE);
        assert_eq!(back.to_body(), body, "{:?}", W::TYPE);
    }

    #[test]
    fn manual_wrappers_round_trip() {
        round_trip(StopSound { source: Some(2), sound: Some("minecraft:a".to_string()) });
        round_trip(StopSound { source: None, sound: None });
        round_trip(DeclareCommands { nodes: CommandNode::samples(), root: 0 });
        round_trip(DeclareRecipes {
            properties: vec![("minecraft:smelting".to_string(), vec![1, 2])],
            stonecutter: vec![(HolderSet::Items(vec![3]), SlotDisplay::sample())],
        });
        round_trip(RecipeBookAdd {
            entries: vec![RecipeBookEntry {
                id: 1,
                display: RecipeDisplay::sample(),
                group: 0,
                category: 2,
                requirements: Some(vec![HolderSet::Tag("minecraft:logs".to_string()), HolderSet::Items(vec![5])]),
                flags: 3,
            }],
            replace: true,
        });
        round_trip(CraftRecipeResponse { container: 2, display: RecipeDisplay::sample() });
        round_trip(UpdateAdvancements {
            reset: false,
            added: vec![Advancement {
                id: "minecraft:story/root".to_string(),
                parent: None,
                display: Some(AdvancementDisplay {
                    title: Tag::String("t".to_string()),
                    description: Tag::String("d".to_string()),
                    icon: TemplateStack::simple(3, 1),
                    frame: 0,
                    show_toast: true,
                    hidden: false,
                    background: Some("minecraft:textures/bg.png".to_string()),
                }),
                requirements: vec![vec!["a".to_string(), "b".to_string()]],
                telemetry: true,
                x: 1.0,
                y: 2.0,
            }],
            removed: vec!["x:y".to_string()],
            progress: vec![("x:z".to_string(), vec![("c".to_string(), Some(5)), ("d".to_string(), None)])],
            show: true,
        });
        round_trip(AdvancementTab { action: 0, tab: Some("minecraft:story/root".to_string()) });
        round_trip(AdvancementTab { action: 1, tab: None });
        for target in [WaypointTarget::Empty, WaypointTarget::Block([1, 2, 3]), WaypointTarget::Chunk([4, 5]), WaypointTarget::Azimuth(0.5)] {
            round_trip(Waypoint { operation: 2, id: WaypointId::Name("a".to_string()), style: "minecraft:default".to_string(), color: Some(-16_777_216 | 0x123456), target });
        }
    }
}
