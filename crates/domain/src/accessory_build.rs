//! Temporary eight-slot Accessory selection, independent of any ninja or persistence model.
use crate::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessorySelection {
    pub set_id: ContentId,
    pub piece_id: PieceId,
    pub stage: Stage,
}

/// A missing slot is legal while editing. Each slot appears once by construction.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ManualAccessoryLoadout {
    pub headband: Option<AccessorySelection>,
    pub necklace: Option<AccessorySelection>,
    pub pendant: Option<AccessorySelection>,
    pub amulet: Option<AccessorySelection>,
    pub bangle: Option<AccessorySelection>,
    pub bracelet: Option<AccessorySelection>,
    pub gloves: Option<AccessorySelection>,
    pub ring: Option<AccessorySelection>,
}
impl ManualAccessoryLoadout {
    pub fn slots(&self) -> [(AccessorySlot, Option<&AccessorySelection>); 8] {
        [
            (AccessorySlot::Headband, self.headband.as_ref()),
            (AccessorySlot::Necklace, self.necklace.as_ref()),
            (AccessorySlot::Pendant, self.pendant.as_ref()),
            (AccessorySlot::Amulet, self.amulet.as_ref()),
            (AccessorySlot::Bangle, self.bangle.as_ref()),
            (AccessorySlot::Bracelet, self.bracelet.as_ref()),
            (AccessorySlot::Gloves, self.gloves.as_ref()),
            (AccessorySlot::Ring, self.ring.as_ref()),
        ]
    }
}

/// The four canonical pairs (ADR-007) in game order, with their attribute family.
pub const ACCESSORY_PAIRS: [(AttributeFamily, [AccessorySlot; 2]); 4] = [
    (
        AttributeFamily::Force,
        [AccessorySlot::Headband, AccessorySlot::Necklace],
    ),
    (
        AttributeFamily::Chakra,
        [AccessorySlot::Pendant, AccessorySlot::Amulet],
    ),
    (
        AttributeFamily::Agility,
        [AccessorySlot::Bangle, AccessorySlot::Bracelet],
    ),
    (
        AttributeFamily::Power,
        [AccessorySlot::Gloves, AccessorySlot::Ring],
    ),
];
/// Pieces required by the full-set bonus.
pub const ACCESSORY_FULL_SET_PIECES: usize = 8;
