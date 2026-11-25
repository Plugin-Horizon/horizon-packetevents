//! packetevents' typed entity metadata: `EntityDataType` / `EntityDataTypes`, `EntityData` (index,
//! type, value) and `EntityMetadataProvider`. The ids are the serializer ids this engine's codec
//! measures (`fixed_entity_value_len`); values of a serializer that needs the registry stay raw bytes.

use super::codec::{Reader, Result, Writer};
use super::event::ClientVersion;
use super::wrapper::clientbound::EntityMetadata;
use super::wrapper::EntityDataEntry;

/// One kind of synched entity value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityDataType {
    pub id: i32,
    pub name: &'static str,
}

impl EntityDataType {
    /// The serializer id on the wire (packetevents: `getId(ClientVersion)`).
    pub fn id(self) -> i32 {
        self.id
    }
    pub fn name(self) -> &'static str {
        self.name
    }
}

/// packetevents' `EntityDataTypes` constants.
pub struct EntityDataTypes;

macro_rules! types {
    ($($name:ident = $id:expr),* $(,)?) => {
        impl EntityDataTypes {
            $(pub const $name: EntityDataType = EntityDataType { id: $id, name: stringify!($name) };)*
            /// Every named type.
            pub const ALL: &'static [EntityDataType] = &[$(EntityDataTypes::$name),*];
        }
    };
}

types! {
    BYTE = 0,
    INT = 1,
    LONG = 2,
    FLOAT = 3,
    STRING = 4,
    ADV_COMPONENT = 5,
    OPTIONAL_ADV_COMPONENT = 6,
    ITEMSTACK = 7,
    BOOLEAN = 8,
    ROTATION = 9,
    BLOCK_POSITION = 10,
    OPTIONAL_BLOCK_POSITION = 11,
    DIRECTION = 12,
    BLOCK_STATE = 14,
    OPTIONAL_INT = 15,
    VILLAGER_DATA = 18,
    ENTITY_POSE = 20,
    VECTOR3F = 39,
    QUATERNION = 40,
}

impl EntityDataTypes {
    /// The type of a serializer id, when it is named here.
    pub fn by_id(id: i32) -> Option<EntityDataType> {
        Self::ALL.iter().copied().find(|t| t.id == id)
    }
}

/// A decoded value. Anything this module cannot decode without the registry stays `Raw` (the wire bytes).
#[derive(Clone, Debug, PartialEq)]
pub enum EntityDataValue {
    Byte(i8),
    Int(i32),
    Long(i64),
    Float(f32),
    Bool(bool),
    Str(String),
    /// A rotation or vector3: three floats.
    Vec3([f32; 3]),
    Quaternion([f32; 4]),
    BlockPos([i32; 3]),
    OptionalBlockPos(Option<[i32; 3]>),
    Raw(Vec<u8>),
}

/// `EntityData<T>`: a value with its index and type.
#[derive(Clone, Debug, PartialEq)]
pub struct EntityData {
    pub index: u8,
    pub data_type: EntityDataType,
    pub value: EntityDataValue,
}

impl EntityData {
    pub fn new(index: u8, data_type: EntityDataType, value: EntityDataValue) -> EntityData {
        EntityData { index, data_type, value }
    }

    /// The wire entry (index, serializer, value bytes).
    pub fn to_entry(&self) -> EntityDataEntry {
        let mut w = Writer::new();
        match &self.value {
            EntityDataValue::Byte(v) => w.i8(*v),
            EntityDataValue::Int(v) => w.varint(*v),
            EntityDataValue::Long(v) => w.varlong(*v),
            EntityDataValue::Float(v) => w.f32(*v),
            EntityDataValue::Bool(v) => w.bool(*v),
            EntityDataValue::Str(v) => w.string(v),
            EntityDataValue::Vec3(v) => v.iter().for_each(|f| w.f32(*f)),
            EntityDataValue::Quaternion(v) => v.iter().for_each(|f| w.f32(*f)),
            EntityDataValue::BlockPos(p) => w.position(*p),
            EntityDataValue::OptionalBlockPos(p) => {
                w.bool(p.is_some());
                if let Some(p) = p {
                    w.position(*p);
                }
            }
            EntityDataValue::Raw(b) => w.raw(b),
        }
        EntityDataEntry { index: self.index, serializer: self.data_type.id, value: w.data }
    }

    /// Decodes a wire entry; an unnamed serializer or a value that does not decode stays `Raw`.
    pub fn from_entry(entry: &EntityDataEntry) -> EntityData {
        let data_type = EntityDataTypes::by_id(entry.serializer).unwrap_or(EntityDataType { id: entry.serializer, name: "UNKNOWN" });
        let value = decode(entry.serializer, &entry.value).unwrap_or_else(|_| EntityDataValue::Raw(entry.value.clone()));
        EntityData { index: entry.index, data_type, value }
    }
}

fn decode(serializer: i32, bytes: &[u8]) -> Result<EntityDataValue> {
    let mut r = Reader::new(bytes);
    let v = match serializer {
        0 => EntityDataValue::Byte(r.i8()?),
        1 | 12 | 14 | 15 | 20 => EntityDataValue::Int(r.varint()?),
        2 => EntityDataValue::Long(r.varlong()?),
        3 => EntityDataValue::Float(r.f32()?),
        4 => EntityDataValue::Str(r.string(32767)?),
        8 => EntityDataValue::Bool(r.bool()?),
        9 | 39 => EntityDataValue::Vec3([r.f32()?, r.f32()?, r.f32()?]),
        40 => EntityDataValue::Quaternion([r.f32()?, r.f32()?, r.f32()?, r.f32()?]),
        10 => EntityDataValue::BlockPos(r.block_pos()?),
        11 => EntityDataValue::OptionalBlockPos(if r.bool()? { Some(r.block_pos()?) } else { None }),
        _ => return Ok(EntityDataValue::Raw(bytes.to_vec())),
    };
    r.finish()?;
    Ok(v)
}

/// packetevents' `EntityMetadataProvider`: something that knows an entity's metadata for a client version.
pub trait EntityMetadataProvider {
    fn entity_data(&self, version: ClientVersion) -> Vec<EntityData>;
}

impl EntityMetadata {
    /// The packet for `entity_id` with the provider's values for `version`.
    pub fn from_provider(entity_id: i32, provider: &dyn EntityMetadataProvider, version: ClientVersion) -> EntityMetadata {
        EntityMetadata { entity_id, values: provider.entity_data(version).iter().map(EntityData::to_entry).collect() }
    }

    /// The values decoded.
    pub fn typed(&self) -> Vec<EntityData> {
        self.values.iter().map(EntityData::from_entry).collect()
    }
}
