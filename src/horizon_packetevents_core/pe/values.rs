//! The small value types the rec plugins' PacketEvents code uses (Citizens, CoreSMPEssentials):
//! `EquipmentSlot`, `GameMode`, `Location`, `UserProfile`/`TextureProperty`. The ids are the
//! protocol's: equipment slots as in `EntityEquipment`, game modes as vanilla numbers them.

use crate::horizon_packetevents_core::pe::wrapper::clientbound::Property;

/// packetevents' `EquipmentSlot` (names as packetevents has them) with the protocol slot id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EquipmentSlot {
    MainHand,
    OffHand,
    Boots,
    Leggings,
    ChestPlate,
    Helmet,
    Body,
    Saddle,
}

impl EquipmentSlot {
    pub fn id(self) -> u8 {
        self as u8
    }

    pub fn from_id(id: u8) -> Option<EquipmentSlot> {
        use EquipmentSlot::*;
        [MainHand, OffHand, Boots, Leggings, ChestPlate, Helmet, Body, Saddle]
            .get(id as usize)
            .copied()
    }
}

/// packetevents' `GameMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

impl GameMode {
    pub fn id(self) -> i32 {
        self as i32
    }

    pub fn from_id(id: i32) -> Option<GameMode> {
        use GameMode::*;
        [Survival, Creative, Adventure, Spectator].get(usize::try_from(id).ok()?).copied()
    }
}

/// packetevents' `Location`: position and rotation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Location {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
}

/// packetevents' `TextureProperty`: the `textures` profile property.
pub type TextureProperty = Property;

/// packetevents' `UserProfile`: uuid, name and profile properties.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserProfile {
    pub uuid: u128,
    pub name: String,
    pub properties: Vec<Property>,
}

impl UserProfile {
    /// The `textures` property, if the profile has one.
    pub fn textures(&self) -> Option<&Property> {
        self.properties.iter().find(|p| p.name == "textures")
    }
}
