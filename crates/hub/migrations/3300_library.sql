-- XP-13. Cross-domain identifiers are values. Places registers a Holder.
create schema library;

create domain library.year as integer check (value <> 0 and value between -99999 and 99999);
create table library.work (
    id uuid primary key,
    title text not null check (length(trim(title)) between 1 and 500),
    author text not null check (length(author) <= 500),
    written library.year,
    written_until library.year,
    approximate boolean not null default false,
    first_published library.year,
    origin text not null default '',
    synopsis text not null default '',
    check (written_until is null or (written is not null and written_until >= written))
);
create table library.translation (
    id uuid primary key,
    work_id uuid not null references library.work,
    translator text not null,
    language text not null,
    released library.year,
    unique (id, work_id)
);
create table library.edition (
    id uuid primary key,
    work_id uuid not null references library.work,
    translation_id uuid,
    foreign key (translation_id,work_id) references library.translation(id,work_id),
    isbn text unique check (isbn ~ '^97[89][0-9]{10}$'),
    released library.year,
    format text not null check (format in ('physical','ebook','audio')),
    unique (id, format)
);
create index edition_work on library.edition(work_id);
create table library.copy (
    id uuid primary key,
    edition_id uuid not null,
    format text not null,
    foreign key (edition_id,format) references library.edition(id,format),
    place_id uuid,
    spot text not null default '',
    ownership text not null check (ownership in ('owned','borrowed','lent','wanted')),
    person_id uuid,
    lent_on date,
    revision integer not null default 1 check (revision > 0),
    added timestamptz not null default now(),
    check ((format = 'physical') = (place_id is not null)),
    check (format = 'physical' or spot = ''),
    check ((ownership = 'lent') = (person_id is not null)),
    check ((ownership = 'lent') = (lent_on is not null))
);
create index copy_place on library.copy(place_id);
create index copy_edition on library.copy(edition_id);
create table library.journal (
    copy_id uuid primary key references library.copy on delete cascade,
    status text not null check (status in ('unread','reading','finished','stopped')),
    finished date check (finished is null or status='finished'),
    rating real check (rating between 0 and 5),
    page integer check (page >= 0),
    pages integer check (pages > 0),
    notes text not null,
    check (page <= pages)
);
create index journal_finished on library.journal(finished) where finished is not null;
create table library.annotation (
    id uuid primary key,
    copy_id uuid not null references library.copy on delete cascade,
    locator text not null,
    passage text not null,
    handwriting text not null,
    proposal_id uuid unique,
    check (length(trim(passage)) + length(trim(handwriting)) > 0)
);
create table library.capture (
    proposal_id uuid primary key,
    batch_id uuid not null,
    ordinal integer not null check (ordinal between 0 and 63),
    kind text not null check (kind in ('cover','shelf','margin')),
    bounds integer[] not null,
    place_id uuid,
    copy_id uuid references library.copy,
    unique(batch_id, ordinal),
    check (cardinality(bounds)=4 and array_position(bounds,null) is null and
           bounds[1]>=0 and bounds[2]>=0 and bounds[3]<=1000 and bounds[4]<=1000 and
           bounds[1]<bounds[3] and bounds[2]<bounds[4])
);
create table library.source_record (
    provider text not null,
    account_name text not null check(length(trim(account_name)) between 1 and 100),
    external_id text not null check(length(external_id) between 1 and 500),
    copy_id uuid references library.copy,
    payload jsonb not null check(jsonb_typeof(payload)='object'),
    local_overrides jsonb not null default '{}' check(jsonb_typeof(local_overrides)='object'),
    primary key (provider,account_name,external_id)
);
create index source_copy on library.source_record(copy_id);
create view library.books as
select c.id,c.revision,c.added,c.edition_id,c.format,c.place_id,c.spot,c.ownership,c.person_id,c.lent_on,
       e.work_id,e.isbn,e.released::integer as edition_year,e.translation_id,
       t.translator,t.language,t.released::integer as translation_year,
       w.title,w.author,w.written::integer,w.written_until::integer,w.approximate,
       w.first_published::integer,w.origin,w.synopsis,
       j.status,j.finished,j.rating,j.page,j.pages,j.notes
from library.copy c join library.journal j on j.copy_id=c.id
join library.edition e on e.id=c.edition_id join library.work w on w.id=e.work_id
left join library.translation t on t.id=e.translation_id;
