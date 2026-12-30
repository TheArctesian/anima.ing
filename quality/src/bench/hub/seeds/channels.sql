-- Ten ntfy channels at an address that is never reached (RFC 5737), for the seed `deliveries`, which goes first: five of them have its 100,000
-- deliveries, and five were never used. No check notifies them.
INSERT INTO notifications.channels (id, name, kind, settings)
SELECT md5('bench-channel-' || i)::uuid, 'channel-' || i, 'ntfy', '{"server": "https://192.0.2.20", "priority": 3, "tokenStored": false}'
FROM generate_series(0, 9) i;

ANALYZE notifications.channels;
