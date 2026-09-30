//! Temporary six-slot selection, independent of any ninja or persistence model.
use crate::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentSelection {
    pub set_id: ContentId,
    pub piece_id: PieceId,
    pub stage: Stage,
}

/// A missing slot is legal while editing. Piece identity preserves the weapon kind.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ManualEquipmentLoadout {
    pub weapon: Option<EquipmentSelection>,
    pub armor: Option<EquipmentSelection>,
    pub headband: Option<EquipmentSelection>,
    pub cloak: Option<EquipmentSelection>,
    pub boots: Option<EquipmentSelection>,
    pub belt: Option<EquipmentSelection>,
}
impl ManualEquipmentLoadout {
    pub fn slots(&self) -> [(EquipmentSlot, Option<&EquipmentSelection>); 6] {
        [
            (EquipmentSlot::Weapon, self.weapon.as_ref()),
            (EquipmentSlot::Armor, self.armor.as_ref()),
            (EquipmentSlot::Headband, self.headband.as_ref()),
            (EquipmentSlot::Cloak, self.cloak.as_ref()),
            (EquipmentSlot::Boots, self.boots.as_ref()),
            (EquipmentSlot::Belt, self.belt.as_ref()),
        ]
    }
}
