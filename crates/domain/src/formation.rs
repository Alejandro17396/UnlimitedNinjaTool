//! Manual Formation draft (M11): a mandatory Main and up to four additional Ninja builds.
use crate::*;

/// Editable positions of a Formation (`MEMBER 1`-`MEMBER 4`). The mandatory Main has a separate build.
pub const FORMATION_MEMBER_SLOTS: usize = 4;
/// Most Support Ninjas the four editable positions may hold.
pub const FORMATION_SUPPORT_CAPACITY: usize = 3;
/// Most Assaulter Ninjas the four editable positions may hold (the Main reserves its own place).
pub const FORMATION_ASSAULTER_CAPACITY: usize = 2;
/// Most Vanguard Ninjas the four editable positions may hold.
pub const FORMATION_VANGUARD_CAPACITY: usize = 1;

/// The capacity of the editable positions for one role.
pub fn formation_role_capacity(role: NinjaRole) -> usize {
    match role {
        NinjaRole::Support => FORMATION_SUPPORT_CAPACITY,
        NinjaRole::Assaulter => FORMATION_ASSAULTER_CAPACITY,
        NinjaRole::Vanguard => FORMATION_VANGUARD_CAPACITY,
    }
}

/// Opaque identity of one member instance inside a Formation document. It is independent of the
/// Ninja's `character_id` and of the graphic position: it travels with the member when the order
/// changes, survives editing Nature, Awakening and gear, and is never reused by a later member of
/// the same document (a replacement is a new instance with a new identity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FormationMemberId(pub u64);
impl std::fmt::Display for FormationMemberId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// One editable Ninja of a Formation: its instance identity and a complete `ManualNinjaBuild` held
/// by value (the same structure the Ninja Builder edits; there is no second representation).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormationMember {
    pub member_id: FormationMemberId,
    pub build: ManualNinjaBuild,
}

/// Unspecified elemental levels default to 1, including on older saved formations.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "BTreeMap<Nature, u8>")]
pub struct ChakraLevels(pub BTreeMap<Nature, u8>);

impl TryFrom<BTreeMap<Nature, u8>> for ChakraLevels {
    type Error = &'static str;
    fn try_from(levels: BTreeMap<Nature, u8>) -> Result<Self, Self::Error> {
        if levels.iter().any(|(nature, level)| *nature == Nature::None || !(1..=15).contains(level)) {
            return Err("Chakra levels must be elemental and between 1 and 15");
        }
        Ok(Self(levels))
    }
}

/// The editable part of a Formation. Positions keep gaps and order; `MEMBER 1`-`MEMBER 4` is
/// presentation and persistence order, never a mechanical position. The empty workspace (no member
/// at all) is a valid initial state, and so is any partial one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualFormation {
    #[serde(default)]
    pub chakra_levels: ChakraLevels,
    #[serde(default)]
    pub main: MainBuild,
    pub members: [Option<FormationMember>; FORMATION_MEMBER_SLOTS],
    /// The identity the next member will receive. Every issued identity is below it, which is what
    /// makes identities of retired members unrepeatable inside the document.
    pub next_member_id: u64,
}
impl Default for ManualFormation {
    fn default() -> Self {
        Self {
            chakra_levels: ChakraLevels::default(),
            main: MainBuild::default(),
            members: [None, None, None, None],
            next_member_id: 1,
        }
    }
}
impl ManualFormation {
    pub fn occupied(&self) -> usize {
        self.members.iter().flatten().count()
    }
    /// Members in position order, with their position.
    pub fn members_in_order(&self) -> impl Iterator<Item = (usize, &FormationMember)> {
        self.members
            .iter()
            .enumerate()
            .filter_map(|(slot, m)| m.as_ref().map(|m| (slot, m)))
    }
    pub fn position_of(&self, id: FormationMemberId) -> Option<usize> {
        self.members_in_order()
            .find(|(_, m)| m.member_id == id)
            .map(|(slot, _)| slot)
    }
    pub fn member(&self, id: FormationMemberId) -> Option<&FormationMember> {
        self.position_of(id)
            .and_then(|slot| self.members[slot].as_ref())
    }
    /// The identity the next member receives, advancing the counter.
    pub fn issue_member_id(&mut self) -> FormationMemberId {
        let id = FormationMemberId(self.next_member_id);
        self.next_member_id += 1;
        id
    }
    /// Makes the counter consistent with the identities present (after loading a stored document,
    /// which keeps the identities but not the counter).
    pub fn with_counter_after_members(mut self) -> Self {
        let highest = self
            .members
            .iter()
            .flatten()
            .map(|m| m.member_id.0)
            .max()
            .unwrap_or(0);
        self.next_member_id = self.next_member_id.max(highest + 1);
        self
    }
}

/// Opaque local identity of a Saved Formation, generated by persistence and independent of its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SavedFormationId(pub i64);
impl std::fmt::Display for SavedFormationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// A persisted copy of a `ManualFormation` (user data, never catalogue content). Every member is
/// stored BY VALUE: no link to a Saved Ninja Build, a Saved Loadout or any catalogue row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFormation {
    pub id: SavedFormationId,
    /// Trimmed and never empty; names may repeat, the identity is `id`.
    pub name: String,
    /// RFC 3339, UTC.
    pub created_at: String,
    pub updated_at: String,
    pub formation: ManualFormation,
}
