CREATE TABLE devices.map_opt_out (
    device_id uuid PRIMARY KEY REFERENCES devices.devices(id) ON DELETE CASCADE
);
