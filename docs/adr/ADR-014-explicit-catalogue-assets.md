# ADR-014 — Generic assets and explicit entity references

Status: Accepted for Milestone 2A (user-requested scope).

## Decision before implementation

Keep catalogue media files outside SQLite. Model media independently of its purpose:

- `AssetDefinition { id: AssetId, relative_path: AssetRelativePath, media_type: String }`.
- `AssetRole`: `PORTRAIT`, `STATS_CARD`, `SKILL_PREVIEW`, `ITEM_IMAGE`.
- `EntityAssetRef { entity_id: EntityId, role: AssetRole, asset_id: AssetId }`.
- `AssetManifest { schema_version: "0.1", assets: Vec<AssetDefinition>, entity_assets: Vec<EntityAssetRef> }`.

The manifest is a separate JSON document, not a property of one image or one ninja. Existing content v0.3 fixtures remain unchanged. A ninja can have multiple references, including multiple assets with the same role. EquipmentPiece and AccessoryPiece can each have ITEM_IMAGE references. Relationships always use explicit IDs; neither filenames nor directory names create relationships. The role belongs to the reference, so an asset can be reused.

Asset IDs use a nonempty `asset:` namespace. Entity IDs refer to explicit ninja/piece records, resolved by their actual catalogue type, never by splitting a filename. Duplicate asset IDs and duplicate (entity, role, asset) triples are errors. Unknown asset/entity references fail catalogue validation. Ninja roles are PORTRAIT/STATS_CARD/SKILL_PREVIEW; piece roles are ITEM_IMAGE. Sets themselves are not asset targets in this first version.

Media type is a MIME type string, not an image-only enum. GIF and future video formats are valid for SKILL_PREVIEW without changing the model. This phase does not constrain MIME by role, decode media, check file existence, or claim that a format can be displayed.

Paths are relative to an externally configured asset root, use `/`, and contain portable ASCII filename segments. Absolute paths, drive/URI paths, backslashes, empty segments, traversal (`.`/`..`), Windows reserved device names and trailing dots are rejected. IDs remain stable when paths change. This is lexical validation, not a filesystem/symlink sandbox or asset manager.

## Consequences

No changes to calculation semantics, profile nature, equipment/accessory separation or existing schema versions. Asset schema is versioned separately. The engine ignores assets. Thumbnails, downloads, file relocation, checksums, media decoding, Tauri and UI remain deferred. New roles require an explicit future schema/model extension; new media types do not.
