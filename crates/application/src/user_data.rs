//! User data ports (M5E): everything the user creates lives behind these contracts, apart from the
//! reference catalogue. Nothing here can read or write catalogue tables and no catalogue type is
//! stored: a saved loadout keeps `set_id`, `piece_id` and `stage` by value.
use crate::AppResult;
use domain::*;
use std::{
    collections::BTreeMap,
    time::{SystemTime, UNIX_EPOCH},
};

/// Longest visible name, in characters.
pub const MAX_NAME_CHARS: usize = 80;

/// Failures a caller can act on. They travel inside `AppResult` and the desktop maps each to a code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserDataError {
    NotFound(SavedLoadoutId),
    InvalidName(String),
    /// A loadout with no equipped piece is never saved.
    EmptyLoadout,
    /// Saving refuses selections the current catalogue cannot reproduce.
    InvalidLoadout(Vec<String>),
    /// The saved loadout contains selections the current catalogue cannot reproduce; it is kept.
    NeedsAttention(Vec<String>),
    /// Saved Ninja Builds: no build has this identity.
    BuildNotFound(SavedNinjaBuildId),
    /// Saving refuses a Ninja Build the current catalogue cannot reproduce.
    InvalidBuild(Vec<String>),
    /// The saved Ninja Build refers to something the catalogue no longer has; it is kept.
    BuildNeedsAttention(Vec<String>),
    /// Saved Formations: no formation has this identity.
    FormationNotFound(SavedFormationId),
    /// Saving refuses a Formation that cannot be stored or that the current catalogue cannot
    /// reproduce.
    InvalidFormation(Vec<String>),
    /// The saved Formation refers to something the catalogue no longer has, or breaks the
    /// composition rules with the current roles; it is kept.
    FormationNeedsAttention(Vec<String>),
    /// Collections: no Collection has this identity.
    CollectionNotFound(CollectionId),
    /// Another Collection of the same domain already has this name (ignoring case and Unicode
    /// form). Carries the name as the user typed it.
    DuplicateCollectionName(String),
    /// A Collection or member the application refuses (wrong domain, unknown content, unknown
    /// stage, a policy where none belongs).
    InvalidCollection(Vec<String>),
    /// The Collection has no such member.
    CollectionMemberNotFound(CollectionId, ContentId),
}
impl std::fmt::Display for UserDataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "Saved loadout {id} does not exist"),
            Self::InvalidName(reason) => f.write_str(reason),
            Self::EmptyLoadout => f.write_str("Equip at least one piece before saving"),
            Self::InvalidLoadout(issues) => {
                write!(f, "The loadout cannot be saved: {}", issues.join("; "))
            }
            Self::NeedsAttention(issues) => write!(
                f,
                "This saved loadout needs attention and cannot be applied: {}",
                issues.join("; ")
            ),
            Self::BuildNotFound(id) => write!(f, "Saved Ninja Build {id} does not exist"),
            Self::InvalidBuild(issues) => {
                write!(f, "The Ninja Build cannot be saved: {}", issues.join("; "))
            }
            Self::BuildNeedsAttention(issues) => write!(
                f,
                "This saved Ninja Build needs attention and cannot be loaded: {}",
                issues.join("; ")
            ),
            Self::FormationNotFound(id) => write!(f, "Saved Formation {id} does not exist"),
            Self::InvalidFormation(issues) => {
                write!(f, "The Formation cannot be saved: {}", issues.join("; "))
            }
            Self::CollectionNotFound(id) => write!(f, "Collection {id} does not exist"),
            Self::DuplicateCollectionName(name) => write!(
                f,
                "A Collection named \u{201c}{name}\u{201d} already exists in this domain"
            ),
            Self::InvalidCollection(issues) => {
                write!(f, "The Collection cannot be changed: {}", issues.join("; "))
            }
            Self::CollectionMemberNotFound(id, member) => {
                write!(f, "Collection {id} has no member {member}")
            }
            Self::FormationNeedsAttention(issues) => write!(
                f,
                "This saved Formation needs attention and cannot be loaded: {}",
                issues.join("; ")
            ),
        }
    }
}
impl std::error::Error for UserDataError {}

/// Visible names are trimmed, never empty and may repeat.
pub fn normalize_name(raw: &str) -> Result<String, UserDataError> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(UserDataError::InvalidName("Name cannot be empty".into()));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(UserDataError::InvalidName(format!(
            "Name cannot exceed {MAX_NAME_CHARS} characters"
        )));
    }
    Ok(name.to_owned())
}
/// The identity of a name inside one Collection domain: Unicode-normalized (NFC), lowercased and
/// normalized again, so `Owned`, `owned` and `OWNED` are one name and a precomposed `\u{e1}` equals
/// `a` + combining acute, while accents stay significant (`Da\u{f1}o` is not `Dano`). Only identity
/// uses it: the user's own capitalization is kept for presentation.
pub fn collection_name_key(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let composed: String = name.trim().nfc().collect();
    composed.to_lowercase().nfc().collect()
}
pub fn ensure_not_empty<L: SavedLoadoutKind>(loadout: &L) -> Result<(), UserDataError> {
    if loadout.occupied() == 0 {
        Err(UserDataError::EmptyLoadout)
    } else {
        Ok(())
    }
}

/// `2026-09-30T12:34:56Z`: RFC 3339, UTC, second resolution, sortable as text.
pub fn format_rfc3339(unix_seconds: i64) -> String {
    let days = unix_seconds.div_euclid(86_400);
    let seconds = unix_seconds.rem_euclid(86_400);
    // Civil-from-days (proleptic Gregorian calendar).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds / 3_600,
        seconds % 3_600 / 60,
        seconds % 60
    )
}
pub fn now_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    format_rfc3339(seconds)
}

/// Storage of one kind of Saved Loadout. Timestamps are supplied by the caller (`at`) so that the
/// rules are deterministic: create sets both, rename and replace change only `updated_at`,
/// duplicate stamps a new loadout, and reads never change anything. Implementations validate the
/// name and refuse an empty loadout, and every write is atomic.
pub trait SavedLoadoutRepository<L: SavedLoadoutKind> {
    fn create(&mut self, name: &str, loadout: &L, at: &str) -> AppResult<SavedLoadout<L>>;
    /// Most recently updated first, then newest identity first.
    fn list(&self) -> AppResult<Vec<SavedLoadout<L>>>;
    fn get(&self, id: SavedLoadoutId) -> AppResult<Option<SavedLoadout<L>>>;
    fn rename(&mut self, id: SavedLoadoutId, name: &str, at: &str) -> AppResult<SavedLoadout<L>>;
    /// Replaces the stored selections ("Update from current"); the name and `created_at` stay.
    fn replace_selections(
        &mut self,
        id: SavedLoadoutId,
        loadout: &L,
        at: &str,
    ) -> AppResult<SavedLoadout<L>>;
    /// A new identity with the same selections; no link to the original remains.
    fn duplicate(&mut self, id: SavedLoadoutId, name: &str, at: &str)
    -> AppResult<SavedLoadout<L>>;
    fn delete(&mut self, id: SavedLoadoutId) -> AppResult<()>;
}

/// Storage of Saved Ninja Builds (M6.1), the same contract as `SavedLoadoutRepository` for a
/// different kind of configuration: one build is the Ninja profile plus both loadouts. A build is
/// always saveable with its Ninja alone (a partial build is valid); the name rules and the
/// timestamps follow Saved Loadouts. The methods carry a `_build` suffix so that a repository can
/// implement both contracts without ambiguity.
pub trait SavedNinjaBuildRepository {
    fn create_build(
        &mut self,
        name: &str,
        build: &ManualNinjaBuild,
        at: &str,
    ) -> AppResult<SavedNinjaBuild>;
    /// Most recently updated first, then newest identity first.
    fn list_builds(&self) -> AppResult<Vec<SavedNinjaBuild>>;
    fn get_build(&self, id: SavedNinjaBuildId) -> AppResult<Option<SavedNinjaBuild>>;
    fn rename_build(
        &mut self,
        id: SavedNinjaBuildId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedNinjaBuild>;
    /// Replaces the stored build ("Update from current"); the name and `created_at` stay.
    fn replace_build(
        &mut self,
        id: SavedNinjaBuildId,
        build: &ManualNinjaBuild,
        at: &str,
    ) -> AppResult<SavedNinjaBuild>;
    /// A new identity with the same build; no link to the original remains.
    fn duplicate_build(
        &mut self,
        id: SavedNinjaBuildId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedNinjaBuild>;
    fn delete_build(&mut self, id: SavedNinjaBuildId) -> AppResult<()>;
}

/// Storage of Saved Formations (M11): the same contract as the other kinds for a different
/// configuration, the whole editable Formation. Members are stored by value with their identities
/// and positions; roles, names, results and catalogue data are never stored. Every write is one
/// transaction. Names, timestamps and identities follow Saved Ninja Builds.
pub trait SavedFormationRepository {
    fn create_formation(
        &mut self,
        name: &str,
        formation: &ManualFormation,
        at: &str,
    ) -> AppResult<SavedFormation>;
    /// Most recently updated first, then newest identity first.
    fn list_formations(&self) -> AppResult<Vec<SavedFormation>>;
    fn get_formation(&self, id: SavedFormationId) -> AppResult<Option<SavedFormation>>;
    fn rename_formation(
        &mut self,
        id: SavedFormationId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedFormation>;
    /// Replaces the stored Formation ("Save" of a loaded document); name and `created_at` stay.
    fn replace_formation(
        &mut self,
        id: SavedFormationId,
        formation: &ManualFormation,
        at: &str,
    ) -> AppResult<SavedFormation>;
    /// A new identity with the same members; no link to the original remains.
    fn duplicate_formation(
        &mut self,
        id: SavedFormationId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedFormation>;
    fn delete_formation(&mut self, id: SavedFormationId) -> AppResult<()>;
}
/// What every adapter requires of a Formation before it writes it, independently of any
/// catalogue: identities unique and issued, and each `character_id` at most once. (Roles are a
/// catalogue fact and are validated by the use case, never stored.)
pub fn ensure_storable(formation: &ManualFormation) -> Result<(), UserDataError> {
    let mut problems = vec![];
    let mut ids = std::collections::BTreeSet::new();
    let mut characters = std::collections::BTreeSet::new();
    for (position, member) in formation.members_in_order() {
        if member.member_id.0 == 0 || member.member_id.0 >= formation.next_member_id {
            problems.push(format!(
                "Member {} has an identity that was never issued",
                position + 1
            ));
        }
        if !ids.insert(member.member_id) {
            problems.push(format!(
                "Member identity {} appears more than once",
                member.member_id
            ));
        }
        if !characters.insert(&member.build.profile.character_id) {
            problems.push(format!(
                "Ninja {} appears more than once",
                member.build.profile.character_id
            ));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(UserDataError::InvalidFormation(problems))
    }
}

/// Storage of Collections (Generation Pools). A different concept from Saved Loadouts, with the
/// same technical rules: its own identities, timestamps supplied by the caller, atomic writes and
/// no reference to the catalogue. Adapters enforce what needs no catalogue: the name rules, the
/// uniqueness of the name key inside a domain, and that a member has the shape its domain asks
/// for (no stage policy for a Ninja, one for a set). Whether a member EXISTS in the catalogue is
/// the use case's concern: storage keeps whatever it is given and never drops a member.
pub trait CollectionRepository {
    fn create_collection(
        &mut self,
        domain: CollectionDomain,
        name: &str,
        at: &str,
    ) -> AppResult<Collection>;
    /// One domain, or all of them; most recently updated first, then newest identity first.
    fn list_collections(&self, domain: Option<CollectionDomain>) -> AppResult<Vec<Collection>>;
    fn get_collection(&self, id: CollectionId) -> AppResult<Option<Collection>>;
    fn rename_collection(
        &mut self,
        id: CollectionId,
        name: &str,
        at: &str,
    ) -> AppResult<Collection>;
    fn delete_collection(&mut self, id: CollectionId) -> AppResult<()>;
    /// Adds the member or replaces its stage policy when it is already there. Writing exactly what
    /// is stored changes nothing (not even `updated_at`): adding is idempotent.
    fn put_member(
        &mut self,
        id: CollectionId,
        member: &CollectionMember,
        at: &str,
    ) -> AppResult<Collection>;
    fn remove_member(
        &mut self,
        id: CollectionId,
        content_id: &ContentId,
        at: &str,
    ) -> AppResult<Collection>;
}
/// The shape a member must have in its domain, independent of any catalogue.
pub fn ensure_member_shape(
    domain: CollectionDomain,
    member: &CollectionMember,
) -> Result<(), UserDataError> {
    let mut problems = vec![];
    if member.content_id.0.trim().is_empty() {
        problems.push("A member needs a content identity".to_owned());
    }
    match (&member.stage_policy, domain.has_stages()) {
        (None, true) => problems.push("A set member needs a stage policy".to_owned()),
        (Some(_), false) => problems.push("A Ninja member has no stage policy".to_owned()),
        (Some(StagePolicy::ExactStage { stage }), true) if stage.0.trim().is_empty() => {
            problems.push("An exact stage policy needs a stage".to_owned())
        }
        _ => {}
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(UserDataError::InvalidCollection(problems))
    }
}

#[derive(Debug, Clone)]
struct Row {
    name: String,
    created_at: String,
    updated_at: String,
    loadout: serde_json::Value,
}
/// Storage-independent implementation for application tests; the SQLite adapter follows the same
/// contract. Each kind numbers its own loadouts and identities are never reused.
#[derive(Debug, Default)]
pub struct InMemoryUserData {
    rows: BTreeMap<(&'static str, i64), Row>,
    last_id: BTreeMap<&'static str, i64>,
    builds: BTreeMap<i64, SavedNinjaBuild>,
    last_build_id: i64,
    formations: BTreeMap<i64, SavedFormation>,
    last_formation_id: i64,
    collections: BTreeMap<i64, Collection>,
    last_collection_id: i64,
}
impl InMemoryUserData {
    fn saved<L: SavedLoadoutKind>(id: i64, row: &Row) -> AppResult<SavedLoadout<L>> {
        Ok(SavedLoadout {
            id: SavedLoadoutId(id),
            name: row.name.clone(),
            created_at: row.created_at.clone(),
            updated_at: row.updated_at.clone(),
            loadout: serde_json::from_value(row.loadout.clone())?,
        })
    }
    fn insert<L: SavedLoadoutKind>(
        &mut self,
        name: String,
        loadout: &L,
        at: &str,
    ) -> AppResult<SavedLoadout<L>> {
        let id = self.last_id.entry(L::KIND).or_insert(0);
        *id += 1;
        let id = *id;
        let row = Row {
            name,
            created_at: at.into(),
            updated_at: at.into(),
            loadout: serde_json::to_value(loadout)?,
        };
        let saved = Self::saved(id, &row)?;
        self.rows.insert((L::KIND, id), row);
        Ok(saved)
    }
    fn row<L: SavedLoadoutKind>(&mut self, id: SavedLoadoutId) -> AppResult<&mut Row> {
        Ok(self
            .rows
            .get_mut(&(L::KIND, id.0))
            .ok_or(UserDataError::NotFound(id))?)
    }
}
impl<L: SavedLoadoutKind> SavedLoadoutRepository<L> for InMemoryUserData {
    fn create(&mut self, name: &str, loadout: &L, at: &str) -> AppResult<SavedLoadout<L>> {
        let name = normalize_name(name)?;
        ensure_not_empty(loadout)?;
        self.insert(name, loadout, at)
    }
    fn list(&self) -> AppResult<Vec<SavedLoadout<L>>> {
        let mut all = self
            .rows
            .iter()
            .filter(|((kind, _), _)| *kind == L::KIND)
            .map(|((_, id), row)| Self::saved::<L>(*id, row))
            .collect::<AppResult<Vec<_>>>()?;
        all.sort_by(|a, b| (&b.updated_at, b.id).cmp(&(&a.updated_at, a.id)));
        Ok(all)
    }
    fn get(&self, id: SavedLoadoutId) -> AppResult<Option<SavedLoadout<L>>> {
        self.rows
            .get(&(L::KIND, id.0))
            .map(|row| Self::saved(id.0, row))
            .transpose()
    }
    fn rename(&mut self, id: SavedLoadoutId, name: &str, at: &str) -> AppResult<SavedLoadout<L>> {
        let name = normalize_name(name)?;
        let row = self.row::<L>(id)?;
        row.name = name;
        row.updated_at = at.into();
        Self::saved(id.0, row)
    }
    fn replace_selections(
        &mut self,
        id: SavedLoadoutId,
        loadout: &L,
        at: &str,
    ) -> AppResult<SavedLoadout<L>> {
        ensure_not_empty(loadout)?;
        let value = serde_json::to_value(loadout)?;
        let row = self.row::<L>(id)?;
        row.loadout = value;
        row.updated_at = at.into();
        Self::saved(id.0, row)
    }
    fn duplicate(
        &mut self,
        id: SavedLoadoutId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedLoadout<L>> {
        let name = normalize_name(name)?;
        let source: SavedLoadout<L> = self.get(id)?.ok_or(UserDataError::NotFound(id))?;
        self.insert(name, &source.loadout, at)
    }
    fn delete(&mut self, id: SavedLoadoutId) -> AppResult<()> {
        self.rows
            .remove(&(L::KIND, id.0))
            .map(|_| ())
            .ok_or_else(|| UserDataError::NotFound(id).into())
    }
}

impl InMemoryUserData {
    fn build_mut(&mut self, id: SavedNinjaBuildId) -> AppResult<&mut SavedNinjaBuild> {
        Ok(self
            .builds
            .get_mut(&id.0)
            .ok_or(UserDataError::BuildNotFound(id))?)
    }
    fn insert_build(
        &mut self,
        name: String,
        build: &ManualNinjaBuild,
        at: &str,
    ) -> SavedNinjaBuild {
        self.last_build_id += 1;
        let saved = SavedNinjaBuild {
            id: SavedNinjaBuildId(self.last_build_id),
            name,
            created_at: at.into(),
            updated_at: at.into(),
            build: build.clone(),
        };
        self.builds.insert(self.last_build_id, saved.clone());
        saved
    }
}
impl SavedNinjaBuildRepository for InMemoryUserData {
    fn create_build(
        &mut self,
        name: &str,
        build: &ManualNinjaBuild,
        at: &str,
    ) -> AppResult<SavedNinjaBuild> {
        Ok(self.insert_build(normalize_name(name)?, build, at))
    }
    fn list_builds(&self) -> AppResult<Vec<SavedNinjaBuild>> {
        let mut all: Vec<_> = self.builds.values().cloned().collect();
        all.sort_by(|a, b| (&b.updated_at, b.id).cmp(&(&a.updated_at, a.id)));
        Ok(all)
    }
    fn get_build(&self, id: SavedNinjaBuildId) -> AppResult<Option<SavedNinjaBuild>> {
        Ok(self.builds.get(&id.0).cloned())
    }
    fn rename_build(
        &mut self,
        id: SavedNinjaBuildId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedNinjaBuild> {
        let name = normalize_name(name)?;
        let saved = self.build_mut(id)?;
        saved.name = name;
        saved.updated_at = at.into();
        Ok(saved.clone())
    }
    fn replace_build(
        &mut self,
        id: SavedNinjaBuildId,
        build: &ManualNinjaBuild,
        at: &str,
    ) -> AppResult<SavedNinjaBuild> {
        let saved = self.build_mut(id)?;
        saved.build = build.clone();
        saved.updated_at = at.into();
        Ok(saved.clone())
    }
    fn duplicate_build(
        &mut self,
        id: SavedNinjaBuildId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedNinjaBuild> {
        let name = normalize_name(name)?;
        let source = self
            .builds
            .get(&id.0)
            .cloned()
            .ok_or(UserDataError::BuildNotFound(id))?;
        Ok(self.insert_build(name, &source.build, at))
    }
    fn delete_build(&mut self, id: SavedNinjaBuildId) -> AppResult<()> {
        self.builds
            .remove(&id.0)
            .map(|_| ())
            .ok_or_else(|| UserDataError::BuildNotFound(id).into())
    }
}

impl InMemoryUserData {
    fn formation_mut(&mut self, id: SavedFormationId) -> AppResult<&mut SavedFormation> {
        Ok(self
            .formations
            .get_mut(&id.0)
            .ok_or(UserDataError::FormationNotFound(id))?)
    }
    fn insert_formation(
        &mut self,
        name: String,
        formation: &ManualFormation,
        at: &str,
    ) -> AppResult<SavedFormation> {
        ensure_storable(formation)?;
        self.last_formation_id += 1;
        let saved = SavedFormation {
            id: SavedFormationId(self.last_formation_id),
            name,
            created_at: at.into(),
            updated_at: at.into(),
            formation: formation.clone(),
        };
        self.formations
            .insert(self.last_formation_id, saved.clone());
        Ok(saved)
    }
}
impl SavedFormationRepository for InMemoryUserData {
    fn create_formation(
        &mut self,
        name: &str,
        formation: &ManualFormation,
        at: &str,
    ) -> AppResult<SavedFormation> {
        self.insert_formation(normalize_name(name)?, formation, at)
    }
    fn list_formations(&self) -> AppResult<Vec<SavedFormation>> {
        let mut all: Vec<_> = self.formations.values().cloned().collect();
        all.sort_by(|a, b| (&b.updated_at, b.id).cmp(&(&a.updated_at, a.id)));
        Ok(all)
    }
    fn get_formation(&self, id: SavedFormationId) -> AppResult<Option<SavedFormation>> {
        Ok(self.formations.get(&id.0).cloned())
    }
    fn rename_formation(
        &mut self,
        id: SavedFormationId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedFormation> {
        let name = normalize_name(name)?;
        let saved = self.formation_mut(id)?;
        saved.name = name;
        saved.updated_at = at.into();
        Ok(saved.clone())
    }
    fn replace_formation(
        &mut self,
        id: SavedFormationId,
        formation: &ManualFormation,
        at: &str,
    ) -> AppResult<SavedFormation> {
        ensure_storable(formation)?;
        let saved = self.formation_mut(id)?;
        // The counter never goes down: an identity once issued stays retired.
        let counter = saved.formation.next_member_id.max(formation.next_member_id);
        saved.formation = formation.clone();
        saved.formation.next_member_id = counter;
        saved.updated_at = at.into();
        Ok(saved.clone())
    }
    fn duplicate_formation(
        &mut self,
        id: SavedFormationId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedFormation> {
        let name = normalize_name(name)?;
        let source = self
            .formations
            .get(&id.0)
            .cloned()
            .ok_or(UserDataError::FormationNotFound(id))?;
        self.insert_formation(name, &source.formation, at)
    }
    fn delete_formation(&mut self, id: SavedFormationId) -> AppResult<()> {
        self.formations
            .remove(&id.0)
            .map(|_| ())
            .ok_or_else(|| UserDataError::FormationNotFound(id).into())
    }
}

impl InMemoryUserData {
    fn collection_mut(&mut self, id: CollectionId) -> AppResult<&mut Collection> {
        Ok(self
            .collections
            .get_mut(&id.0)
            .ok_or(UserDataError::CollectionNotFound(id))?)
    }
    fn ensure_name_free(
        &self,
        domain: CollectionDomain,
        name: &str,
        except: Option<CollectionId>,
    ) -> Result<(), UserDataError> {
        let key = collection_name_key(name);
        if self.collections.values().any(|c| {
            c.domain == domain && Some(c.id) != except && collection_name_key(&c.name) == key
        }) {
            return Err(UserDataError::DuplicateCollectionName(name.to_owned()));
        }
        Ok(())
    }
}
impl CollectionRepository for InMemoryUserData {
    fn create_collection(
        &mut self,
        domain: CollectionDomain,
        name: &str,
        at: &str,
    ) -> AppResult<Collection> {
        let name = normalize_name(name)?;
        self.ensure_name_free(domain, &name, None)?;
        self.last_collection_id += 1;
        let collection = Collection {
            id: CollectionId(self.last_collection_id),
            domain,
            name,
            created_at: at.into(),
            updated_at: at.into(),
            members: vec![],
        };
        self.collections
            .insert(self.last_collection_id, collection.clone());
        Ok(collection)
    }
    fn list_collections(&self, domain: Option<CollectionDomain>) -> AppResult<Vec<Collection>> {
        let mut all: Vec<_> = self
            .collections
            .values()
            .filter(|c| domain.is_none_or(|d| c.domain == d))
            .cloned()
            .collect();
        all.sort_by(|a, b| (&b.updated_at, b.id).cmp(&(&a.updated_at, a.id)));
        Ok(all)
    }
    fn get_collection(&self, id: CollectionId) -> AppResult<Option<Collection>> {
        Ok(self.collections.get(&id.0).cloned())
    }
    fn rename_collection(
        &mut self,
        id: CollectionId,
        name: &str,
        at: &str,
    ) -> AppResult<Collection> {
        let name = normalize_name(name)?;
        let domain = self.collection_mut(id)?.domain;
        self.ensure_name_free(domain, &name, Some(id))?;
        let collection = self.collection_mut(id)?;
        collection.name = name;
        collection.updated_at = at.into();
        Ok(collection.clone())
    }
    fn delete_collection(&mut self, id: CollectionId) -> AppResult<()> {
        self.collections
            .remove(&id.0)
            .map(|_| ())
            .ok_or_else(|| UserDataError::CollectionNotFound(id).into())
    }
    fn put_member(
        &mut self,
        id: CollectionId,
        member: &CollectionMember,
        at: &str,
    ) -> AppResult<Collection> {
        let collection = self.collection_mut(id)?;
        ensure_member_shape(collection.domain, member)?;
        match collection
            .members
            .iter_mut()
            .find(|m| m.content_id == member.content_id)
        {
            Some(existing) if existing == member => {}
            Some(existing) => {
                *existing = member.clone();
                collection.updated_at = at.into();
            }
            None => {
                collection.members.push(member.clone());
                collection.updated_at = at.into();
            }
        }
        Ok(collection.clone())
    }
    fn remove_member(
        &mut self,
        id: CollectionId,
        content_id: &ContentId,
        at: &str,
    ) -> AppResult<Collection> {
        let collection = self.collection_mut(id)?;
        let before = collection.members.len();
        collection.members.retain(|m| m.content_id != *content_id);
        if collection.members.len() == before {
            return Err(UserDataError::CollectionMemberNotFound(id, content_id.clone()).into());
        }
        collection.updated_at = at.into();
        Ok(collection.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collection_names_compare_case_insensitively_and_keep_accents_significant() {
        assert_eq!(collection_name_key("Owned"), collection_name_key(" owned "));
        assert_eq!(collection_name_key("Owned"), collection_name_key("OWNED"));
        assert_ne!(
            collection_name_key("Da\u{f1}o"),
            collection_name_key("Dano")
        );
        // Precomposed and decomposed forms are one name.
        assert_eq!(
            collection_name_key("Caf\u{e9}"),
            collection_name_key("Cafe\u{301}")
        );
        assert_eq!(
            collection_name_key("\u{c1}rbol"),
            collection_name_key("\u{e1}RBOL")
        );
    }
    #[test]
    fn timestamps_are_rfc3339_utc() {
        assert_eq!(format_rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_rfc3339(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(format_rfc3339(1_000_000_000), "2001-09-09T01:46:40Z");
        assert_eq!(format_rfc3339(1_798_761_599), "2026-12-31T23:59:59Z");
        assert_eq!(format_rfc3339(-1), "1969-12-31T23:59:59Z");
        let now = now_utc();
        assert_eq!(now.len(), 20);
        assert!(now.ends_with('Z') && now.as_bytes()[10] == b'T');
    }
    #[test]
    fn names_are_trimmed_nonempty_and_bounded() {
        assert_eq!(
            normalize_name("  Iron Will 4+2 \t").unwrap(),
            "Iron Will 4+2"
        );
        assert!(normalize_name("   ").is_err());
        assert!(normalize_name("").is_err());
        assert!(normalize_name(&"x".repeat(MAX_NAME_CHARS)).is_ok());
        assert!(normalize_name(&"x".repeat(MAX_NAME_CHARS + 1)).is_err());
    }
}
