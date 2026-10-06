-- The effective catalogue's revision: a monotonic count of distinct stored catalogue states.
-- 0 = no catalogue stored yet; a catalogue already present when this migration runs is revision 1.
-- Every committed write that changes the stored catalogue increments it by one. It never goes
-- back and is never removed. It is not pack_version, which keeps naming the package/base.
CREATE TABLE catalogue_revision (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    revision INTEGER NOT NULL CHECK (revision >= 0)
);
INSERT INTO catalogue_revision(singleton, revision)
    SELECT 1, CASE WHEN EXISTS (SELECT 1 FROM catalogue_info) THEN 1 ELSE 0 END;
CREATE TRIGGER catalogue_revision_increases BEFORE UPDATE OF revision ON catalogue_revision
    WHEN NEW.revision <= OLD.revision
    BEGIN SELECT RAISE(ABORT, 'catalogue revision must increase'); END;
CREATE TRIGGER catalogue_revision_is_permanent BEFORE DELETE ON catalogue_revision
    BEGIN SELECT RAISE(ABORT, 'catalogue revision cannot be removed'); END;
