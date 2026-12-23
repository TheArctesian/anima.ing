-- After `map`: two devices in five stand in one city that the client carries street data for, up to some kilometres apart, so that a zoom has a place to go to.
UPDATE devices.map_placements
SET pin_name = 'Berkeley ' || abs(hashtext(device_id::text)) % 40,
    pin_latitude = 37.845 + abs(hashtext(device_id::text)) % 40 / 1000.0,
    pin_longitude = -122.295 + abs(hashtext(device_id::text)) % 40 * 7 % 40 / 700.0
WHERE abs(hashtext(device_id::text || 'city')) % 5 < 2;
ANALYZE devices.map_placements;
