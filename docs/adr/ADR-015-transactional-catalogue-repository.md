# ADR-015 — Transactional catalogue persistence behind application interfaces

Status: Accepted for Milestone 2.

## Decision

Application owns `CatalogueRepository` (read) and `CatalogueWriter` (atomic replacement) interfaces and import validation. `persistence` implements them using rusqlite with bundled SQLite. Dependency direction: persistence -> application -> engine/domain; application never depends on the concrete SQLite adapter. A small persistence CLI is the composition root. An in-memory adapter allows application tests without SQLite.

Store validated original JSON documents alongside indexed content ID/type/name. JSON is deliberately retained as TEXT to preserve extension/scenario/source data; this is a first catalogue store, not a normalized table per effect. Assets use metadata columns and explicit foreign-key associations, never media BLOBs. Entity rows explicitly register ninjas and pieces with their owner definition. No relationship is inferred from names or paths.

An import is a complete catalogue snapshot with pack ID/version, content files, stats and optional asset manifest. It replaces only the owned `catalogue_*` tables in one IMMEDIATE transaction after all inputs validate. Missing entries are removed from the catalogue; this API is explicitly not a partial/merge import. Repeating an import leaves the same logical data and no duplicate rows. No version ordering/downgrade policy is invented; version is metadata. No user data tables or files are deleted. The eventual profile store remains a separate concern under ADR-012.

Migration versioning is separate from app/content/asset/pack versions. Migrations and their history are transactional; newer or inconsistent migration histories are rejected rather than downgraded. Enable SQLite foreign keys on every connection. Reads used for evaluation obtain content, stats and assets in a single read transaction to avoid mixed snapshots.

Validate content schemas/Serde, unique content/entity/stat IDs, stat references and relationship endpoints, asset metadata/IDs, entity existence and role compatibility before writing. Preserve unresolved status/group/scenario semantics from v0.4 rather than claiming their catalogues are complete. Validate original stored JSON when reading it back. Existing five content fixtures remain unchanged.

Media bytes remain external. SQLite contains only asset ID/path/media type and explicit associations. This milestone does not open/decode/copy media or check file existence. No SQLite system installation is needed.

## References

- [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/)
- [SQLite foreign keys](https://www.sqlite.org/foreignkeys.html)
- [SQLite transactions](https://www.sqlite.org/lang_transaction.html)
