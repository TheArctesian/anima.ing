CREATE TABLE devices.storage_folders (
    device_id uuid PRIMARY KEY REFERENCES devices.devices(id) ON DELETE CASCADE,
    selected text[] NOT NULL CHECK (cardinality(selected) <= 10)
);
