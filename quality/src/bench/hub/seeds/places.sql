-- 500 places, four in five of them inside another one, a place for each site, and a year of older positions of the phone: 1,000 a day.
-- The hub opens no position out of the span that a read asks for, so the sealed bytes of the old ones are not real; the day that the
-- bench reads is recorded through the hub (`location-day.ts`). `rows` sets another number of positions, 86 seconds apart.
\if :{?rows} \else \set rows 365000 \endif
INSERT INTO places.place (id, parent_id, name, latitude, longitude, radius_m, category, icon, aliases, geocoder_name, created_at, updated_at)
SELECT md5('bench-place-' || i)::uuid, CASE WHEN i > 100 THEN md5('bench-place-' || 1 + i % 100)::uuid END, 'Place ' || i,
       CASE WHEN i <= 100 THEN i % 120 - 60.5 END, CASE WHEN i <= 100 THEN i * 3 - 170.5 END, CASE WHEN i <= 100 THEN 150 END,
       (ARRAY['home', 'work', 'site', 'shop', 'leisure', 'travel', 'storage', 'other'])[1 + i % 8], 'map-pin',
       ARRAY['Alias ' || i, 'Other name ' || i], CASE WHEN i <= 100 THEN 'Street ' || i || ', Town ' || i % 20 END, now(), now()
FROM generate_series(1, 500) i;
INSERT INTO places.site_place (site_id, place_id)
SELECT id, md5('bench-place-' || 1 + row_number() OVER (ORDER BY id) % 500)::uuid FROM devices.sites ON CONFLICT DO NOTHING;

INSERT INTO locations.sample (id, provider, account, sample_key, observed_at, received_at, sealed)
SELECT md5('bench-old-fix-' || i)::uuid, 'owntracks', 'phone', 'old-fix-' || i, now() - interval '2 days' - i * interval '86 seconds',
       now() - interval '2 days' - i * interval '86 seconds', decode(repeat(md5(i::text), 5), 'hex')
FROM generate_series(1, :rows) i;

VACUUM (ANALYZE) places.place, places.site_place, locations.sample;
