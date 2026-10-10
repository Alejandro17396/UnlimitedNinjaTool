-- Accepted file identities commit with the catalogue and its upstream baseline.
-- A previously accepted package must not revert a subsequent update.
CREATE TABLE catalogue_package_receipts (
    token TEXT PRIMARY KEY NOT NULL CHECK (length(token) = 64),
    package_id TEXT NOT NULL,
    package_version TEXT NOT NULL
);
