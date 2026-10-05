-- Collections / Generation Pools. Same rules as the earlier user migrations, which stay
-- immutable: user data, its own history, no foreign key to the catalogue and nothing copied from
-- it. A Collection is NOT a Saved Loadout: it does not hold a build, only which Ninjas, Equipment
-- sets or Accessory sets the user allows into future Generator searches. A member keeps the
-- identity of its Ninja or set and, for sets, a stage policy BY VALUE (never a definition, a
-- statistic or a piece), so a member the current catalogue cannot resolve stays stored and is
-- simply reported as unusable; it is never dropped or replaced by name.
-- Identities are opaque and never reused (AUTOINCREMENT). The name is unique inside a domain by
-- its `name_key` (Unicode-normalized and lowercased by the application), while `name` keeps the
-- capitalization the user typed.
CREATE TABLE collections (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    domain TEXT NOT NULL CHECK (domain IN ('NINJA','EQUIPMENT','ACCESSORY')),
    name TEXT NOT NULL CHECK (length(name) > 0 AND name = trim(name)),
    name_key TEXT NOT NULL CHECK (length(name_key) > 0),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (domain, name_key)
);
CREATE INDEX collections_updated ON collections(updated_at, id);
CREATE TABLE collection_members (
    collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    -- A Ninja id, or the id of an Equipment/Accessory SET; never a piece.
    content_id TEXT NOT NULL CHECK (length(content_id) > 0),
    -- Ninja members have no policy; a set member has `ALL_REGISTERED_STAGES` or `EXACT_STAGE`.
    stage_policy TEXT NOT NULL CHECK (stage_policy IN ('NONE','ALL_REGISTERED_STAGES','EXACT_STAGE')),
    -- Present exactly for `EXACT_STAGE`: that stage and no other (never "up to" it).
    stage TEXT,
    -- Order in which the members were added.
    position INTEGER NOT NULL,
    PRIMARY KEY (collection_id, content_id),
    CHECK ((stage_policy = 'EXACT_STAGE') = (stage IS NOT NULL AND length(stage) > 0))
) WITHOUT ROWID;
