-- Saved Formations (M11): the identity the next member of the document will receive. Member
-- identities are never reused inside a document, and that must also hold across saving and loading:
-- deriving the counter from the members present would hand out again the identity of a member that
-- had already left. Existing rows (written before this column) keep `1`, and the reader then falls
-- back to "above every identity present", which is all that can be known about them.
ALTER TABLE saved_formations
    ADD COLUMN next_member_id INTEGER NOT NULL DEFAULT 1 CHECK (next_member_id >= 1);
