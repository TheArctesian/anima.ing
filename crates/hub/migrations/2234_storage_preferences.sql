ALTER TABLE devices.storage_folders
  ADD COLUMN paused boolean NOT NULL DEFAULT false,
  ADD COLUMN paths text[] NOT NULL DEFAULT '{}' CHECK (cardinality(paths) <= 10);
UPDATE devices.storage_folders SET paused = true WHERE cardinality(selected) = 0;
