ALTER TABLE devices.map_fixes ADD COLUMN source text;
CREATE TABLE devices.map_placements (
    device_id uuid PRIMARY KEY REFERENCES devices.devices(id) ON DELETE CASCADE,
    pin_name text CHECK (char_length(pin_name) BETWEEN 1 AND 80),
    pin_latitude double precision CHECK (pin_latitude BETWEEN -85 AND 85),
    pin_longitude double precision CHECK (pin_longitude BETWEEN -180 AND 180),
    category text CHECK (category IN ('cloud','server','workstation','mobile')),
    CHECK (num_nonnulls(pin_name,pin_latitude,pin_longitude) IN (0,3)),
    CHECK (pin_name IS NOT NULL OR category IS NOT NULL)
);
