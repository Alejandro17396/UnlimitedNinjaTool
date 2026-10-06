-- Local state of the definitions of the effective catalogue that cannot be derived from the
-- package baseline or the seed (Game Data Manager, Apply milestone). A definition without a row is
-- active and was never changed in the application. Archived content stays in catalogue_content and
-- keeps resolving by ID; only listings and candidate pools leave it out.
-- No foreign key: every catalogue write replaces the content rows; the same transaction keeps the
-- rows of the IDs that remain and deletes the others.
CREATE TABLE catalogue_content_state (
    content_id TEXT PRIMARY KEY NOT NULL,
    archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1)),
    archived_at TEXT,
    modified_at TEXT
);
