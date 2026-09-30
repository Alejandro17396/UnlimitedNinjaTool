-- User data (M5E). This database is never the reference catalogue: it holds what the user creates
-- and is versioned by its own history table (`user_migrations`), independent of the pack version.
-- Selections keep `set_id`, `piece_id` and `stage` BY VALUE; there are deliberately no foreign keys
-- to the catalogue (a catalogue replacement or repair cannot reach these tables) and no copy of any
-- catalogue data. Identities are opaque and never reused (AUTOINCREMENT); names may repeat.
CREATE TABLE saved_equipment_loadouts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL CHECK (length(name) > 0 AND name = trim(name)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX saved_equipment_loadouts_updated ON saved_equipment_loadouts(updated_at, id);
CREATE TABLE saved_equipment_loadout_slots (
    loadout_id INTEGER NOT NULL REFERENCES saved_equipment_loadouts(id) ON DELETE CASCADE,
    slot TEXT NOT NULL CHECK (slot IN ('weapon','armor','headband','cloak','boots','belt')),
    set_id TEXT NOT NULL,
    piece_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    PRIMARY KEY (loadout_id, slot)
) WITHOUT ROWID;

CREATE TABLE saved_accessory_loadouts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL CHECK (length(name) > 0 AND name = trim(name)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX saved_accessory_loadouts_updated ON saved_accessory_loadouts(updated_at, id);
CREATE TABLE saved_accessory_loadout_slots (
    loadout_id INTEGER NOT NULL REFERENCES saved_accessory_loadouts(id) ON DELETE CASCADE,
    slot TEXT NOT NULL CHECK (slot IN ('headband','necklace','pendant','amulet','bangle','bracelet','gloves','ring')),
    set_id TEXT NOT NULL,
    piece_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    PRIMARY KEY (loadout_id, slot)
) WITHOUT ROWID;
