-- The library, switched on, of a person who reads and watches much: 2,000 finished books and 5,000 viewings over ten years, so that
-- the timeline has a second source beside the event log.
INSERT INTO extensions.switches (key, is_on, changed_at, changed_by) VALUES ('library', true, now(), 'bench')
ON CONFLICT (key) DO UPDATE SET is_on = true;

INSERT INTO library.work (id, title, author) SELECT md5('bench-work-' || i)::uuid, 'Book ' || i, 'Author ' || i % 300 FROM generate_series(1, 2000) i;
INSERT INTO library.edition (id, work_id, format) SELECT md5('bench-edition-' || i)::uuid, md5('bench-work-' || i)::uuid, 'ebook' FROM generate_series(1, 2000) i;
INSERT INTO library.copy (id, edition_id, format, ownership)
SELECT md5('bench-copy-' || i)::uuid, md5('bench-edition-' || i)::uuid, 'ebook', 'owned' FROM generate_series(1, 2000) i;
INSERT INTO library.journal (copy_id, status, finished, notes)
SELECT md5('bench-copy-' || i)::uuid, 'finished', current_date - (i * 1.8)::int, '' FROM generate_series(1, 2000) i;
INSERT INTO library.film (id, title, format) SELECT md5('bench-film-' || i)::uuid, 'Film ' || i, 'digital' FROM generate_series(1, 4000) i;
INSERT INTO library.viewing (id, film_id, watched)
SELECT md5('bench-viewing-' || i)::uuid, md5('bench-film-' || 1 + i % 4000)::uuid, current_date - (i * 0.7)::int FROM generate_series(1, 5000) i;

VACUUM (ANALYZE) library.work, library.edition, library.copy, library.journal, library.film, library.viewing;
