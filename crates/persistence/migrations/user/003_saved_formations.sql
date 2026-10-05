-- Saved Formations (M11). Same rules as migrations 001 and 002, which stay immutable: user data,
-- its own history, no foreign key to the catalogue and nothing copied from it. A saved Formation
-- keeps each member's identity, display position, Ninja id, Nature and awakening stage BY VALUE,
-- and the selections of both loadouts as normalized rows (`set_id`, `piece_id`, `stage`). There is
-- deliberately no reference to `saved_ninja_builds`, `saved_equipment_loadouts` or
-- `saved_accessory_loadouts`: a Formation is a copy, so editing or deleting any of them never
-- changes it, and deleting a Formation never touches them. Roles, names, portraits and results are
-- never stored: the capacity per role is a catalogue fact that Rust validates on every read.
-- Identities are opaque and never reused. The Main is not stored: it is not a member.
CREATE TABLE saved_formations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL CHECK (length(name) > 0 AND name = trim(name)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX saved_formations_updated ON saved_formations(updated_at, id);
CREATE TABLE saved_formation_members (
    formation_id INTEGER NOT NULL REFERENCES saved_formations(id) ON DELETE CASCADE,
    -- Identity of the member inside THIS Formation, independent of the Ninja.
    member_id INTEGER NOT NULL CHECK (member_id > 0),
    -- MEMBER 1-4, as order and presentation (never a mechanical position).
    display_slot INTEGER NOT NULL CHECK (display_slot BETWEEN 0 AND 3),
    character_id TEXT NOT NULL CHECK (length(character_id) > 0),
    nature TEXT NOT NULL CHECK (nature IN ('NONE','FIRE','WATER','EARTH','WIND','THUNDER')),
    awakening_stage TEXT NOT NULL CHECK (length(awakening_stage) > 0),
    PRIMARY KEY (formation_id, member_id),
    UNIQUE (formation_id, display_slot),
    -- The same Ninja at most once, whatever its Nature, Awakening or gear.
    UNIQUE (formation_id, character_id)
) WITHOUT ROWID;
CREATE TABLE saved_formation_equipment_slots (
    formation_id INTEGER NOT NULL,
    member_id INTEGER NOT NULL,
    slot TEXT NOT NULL CHECK (slot IN ('weapon','armor','headband','cloak','boots','belt')),
    set_id TEXT NOT NULL,
    piece_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    PRIMARY KEY (formation_id, member_id, slot),
    FOREIGN KEY (formation_id, member_id)
        REFERENCES saved_formation_members(formation_id, member_id) ON DELETE CASCADE
) WITHOUT ROWID;
CREATE TABLE saved_formation_accessory_slots (
    formation_id INTEGER NOT NULL,
    member_id INTEGER NOT NULL,
    slot TEXT NOT NULL CHECK (slot IN ('headband','necklace','pendant','amulet','bangle','bracelet','gloves','ring')),
    set_id TEXT NOT NULL,
    piece_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    PRIMARY KEY (formation_id, member_id, slot),
    FOREIGN KEY (formation_id, member_id)
        REFERENCES saved_formation_members(formation_id, member_id) ON DELETE CASCADE
) WITHOUT ROWID;
