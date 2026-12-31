-- The library, switched on, of a person with 3,000 books: six in ten on a shelf, one in three a translation, each with a synopsis of
-- about 600 characters. Apart from library.sql, whose rows are the second source of the timeline.
INSERT INTO extensions.switches (key, is_on, changed_at, changed_by) VALUES ('library', true, now(), 'bench')
ON CONFLICT (key) DO UPDATE SET is_on = true;

INSERT INTO library.work (id, title, author, written, first_published, origin, synopsis)
SELECT md5('bench-book-' || i)::uuid, 'Volume ' || i || ' of the bench library', 'Author ' || i % 700, 1800 + i % 220, 1801 + i % 220,
       'Country ' || i % 60, repeat('A sentence of a synopsis, number ' || i || '. ', 16)
FROM generate_series(1, 3000) i;
INSERT INTO library.translation (id, work_id, translator, language, released)
SELECT md5('bench-book-translation-' || i)::uuid, md5('bench-book-' || i)::uuid, 'Translator ' || i % 90, 'en', 1950 + i % 70
FROM generate_series(3, 3000, 3) i;
INSERT INTO library.edition (id, work_id, translation_id, isbn, released, format)
SELECT md5('bench-book-edition-' || i)::uuid, md5('bench-book-' || i)::uuid, CASE WHEN i % 3 = 0 THEN md5('bench-book-translation-' || i)::uuid END,
       '978' || lpad(i::text, 10, '0'), 1950 + i % 70, CASE WHEN i % 10 < 6 THEN 'physical' WHEN i % 10 < 9 THEN 'ebook' ELSE 'audio' END
FROM generate_series(1, 3000) i;
INSERT INTO library.copy (id, edition_id, format, place_id, spot, ownership)
SELECT md5('bench-book-copy-' || i)::uuid, e.id, e.format, CASE WHEN e.format = 'physical' THEN md5('bench-place-' || i % 40)::uuid END,
       CASE WHEN e.format = 'physical' THEN 'Shelf ' || i % 12 ELSE '' END, 'owned'
FROM generate_series(1, 3000) i JOIN library.edition e ON e.id = md5('bench-book-edition-' || i)::uuid;
INSERT INTO library.journal (copy_id, status, finished, rating, page, pages, notes)
SELECT md5('bench-book-copy-' || i)::uuid, CASE WHEN i % 2 = 0 THEN 'finished' ELSE 'unread' END, CASE WHEN i % 2 = 0 THEN current_date - i END,
       CASE WHEN i % 2 = 0 THEN 1 + i % 5 END, CASE WHEN i % 2 = 0 THEN 300 ELSE 0 END, 300, CASE WHEN i % 4 = 0 THEN repeat('A note on the book. ', 10) ELSE '' END
FROM generate_series(1, 3000) i;

VACUUM (ANALYZE) library.work, library.translation, library.edition, library.copy, library.journal;
