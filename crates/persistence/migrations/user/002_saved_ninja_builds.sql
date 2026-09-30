-- Saved Ninja Builds (M6.1). Same rules as migration 001, which stays immutable: user data, its own
-- history, no foreign key to the catalogue and nothing copied from it. A saved build keeps the
-- Ninja id, the Nature and the awakening stage BY VALUE, and the selections of both loadouts as
-- normalized rows (`set_id`, `piece_id`, `stage`). There is deliberately no reference to
-- `saved_equipment_loadouts` or `saved_accessory_loadouts`: a Ninja Build is a copy, so editing or
-- deleting a Saved Loadout never changes it. Identities are opaque and never reused.
CREATE TABLE saved_ninja_builds (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL CHECK (length(name) > 0 AND name = trim(name)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    character_id TEXT NOT NULL CHECK (length(character_id) > 0),
    nature TEXT NOT NULL CHECK (nature IN ('NONE','FIRE','WATER','EARTH','WIND','THUNDER')),
    awakening_stage TEXT NOT NULL CHECK (length(awakening_stage) > 0)
);
CREATE INDEX saved_ninja_builds_updated ON saved_ninja_builds(updated_at, id);
CREATE TABLE saved_ninja_build_equipment_slots (
    build_id INTEGER NOT NULL REFERENCES saved_ninja_builds(id) ON DELETE CASCADE,
    slot TEXT NOT NULL CHECK (slot IN ('weapon','armor','headband','cloak','boots','belt')),
    set_id TEXT NOT NULL,
    piece_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    PRIMARY KEY (build_id, slot)
) WITHOUT ROWID;
CREATE TABLE saved_ninja_build_accessory_slots (
    build_id INTEGER NOT NULL REFERENCES saved_ninja_builds(id) ON DELETE CASCADE,
    slot TEXT NOT NULL CHECK (slot IN ('headband','necklace','pendant','amulet','bangle','bracelet','gloves','ring')),
    set_id TEXT NOT NULL,
    piece_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    PRIMARY KEY (build_id, slot)
) WITHOUT ROWID;
