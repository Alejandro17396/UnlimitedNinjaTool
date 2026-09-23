CREATE TABLE catalogue_content (
    id TEXT PRIMARY KEY NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('ninja_definition','equipment_set_definition','accessory_set_definition')),
    name TEXT NOT NULL,
    position INTEGER NOT NULL UNIQUE,
    document TEXT NOT NULL CHECK (json_valid(document)),
    CHECK (json_extract(document, '$.id') = id),
    CHECK (json_extract(document, '$.kind') = kind),
    CHECK (json_extract(document, '$.name') = name)
);
CREATE INDEX catalogue_content_kind ON catalogue_content(kind, id);
CREATE TABLE catalogue_entities (
    id TEXT PRIMARY KEY NOT NULL,
    owner_id TEXT NOT NULL REFERENCES catalogue_content(id),
    kind TEXT NOT NULL CHECK (kind IN ('ninja','equipment_piece','accessory_piece'))
);
CREATE INDEX catalogue_entities_owner ON catalogue_entities(owner_id);
CREATE TABLE catalogue_assets (
    id TEXT PRIMARY KEY NOT NULL,
    relative_path TEXT NOT NULL,
    media_type TEXT NOT NULL,
    position INTEGER NOT NULL UNIQUE
);
CREATE TABLE catalogue_entity_assets (
    position INTEGER PRIMARY KEY,
    entity_id TEXT NOT NULL REFERENCES catalogue_entities(id),
    role TEXT NOT NULL CHECK (role IN ('PORTRAIT','STATS_CARD','SKILL_PREVIEW','ITEM_IMAGE')),
    asset_id TEXT NOT NULL REFERENCES catalogue_assets(id),
    UNIQUE(entity_id, role, asset_id)
);
CREATE INDEX catalogue_entity_assets_asset ON catalogue_entity_assets(asset_id);
CREATE TABLE catalogue_info (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    pack_id TEXT NOT NULL,
    pack_version TEXT NOT NULL,
    asset_schema_version TEXT NOT NULL,
    stats_document TEXT NOT NULL CHECK (json_valid(stats_document))
);
