-- Preserve the existing optional ProfileNinja context by value. Older rows have no context.
ALTER TABLE saved_formation_members ADD COLUMN opponent_json TEXT;
