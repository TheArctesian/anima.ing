-- A5e (PRO-021, OD-W63). Proposed K2 storage, loaded only in disposable
-- databases pending review. Apply as owner in one transaction. Migration
-- 0001 grants access by default. No Hub role may read or change this store.
CREATE SCHEMA private_builds;
REVOKE ALL ON SCHEMA private_builds FROM PUBLIC, anima_runtime;

-- Missing continuity evidence and incompatible readers both withhold access.
-- Fencing older processes and confirming an independent recovery epoch are
-- administrative prerequisites. These fields cannot establish either fact.
CREATE TABLE private_builds.continuity (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    tenant uuid NOT NULL,
    epoch uuid NOT NULL,
    reader_version integer NOT NULL,
    older_readers_fenced boolean NOT NULL DEFAULT false,
    held boolean NOT NULL DEFAULT true
);

-- Separate from mutable source rows and the lifetime of a job or receipt.
-- Retain the consumed key and owner binding even when the summary is gone.
-- The public source pilot is limited to the canonical GitHub instance.
CREATE TABLE private_builds.consumed (
    tenant uuid NOT NULL,
    project uuid NOT NULL,
    forge_instance text NOT NULL CHECK (forge_instance='github.com'),
    repository text NOT NULL CHECK (repository ~ '^[1-9][0-9]{0,15}$' AND repository::numeric<=9007199254740992),
    commit_sha text NOT NULL CHECK (commit_sha ~ '^[0-9a-f]{40}$' AND commit_sha<>repeat('0',40)),
    recipe_revision uuid NOT NULL,
    target text NOT NULL CHECK (target IN ('linux-x86_64','linux-aarch64')),
    PRIMARY KEY (tenant,project,forge_instance,repository,commit_sha,recipe_revision,target),
    decision uuid NOT NULL UNIQUE,
    handle uuid NOT NULL UNIQUE,
    reviewer uuid NOT NULL,
    authority uuid NOT NULL,
    epoch uuid NOT NULL,
    fk_lock boolean GENERATED ALWAYS AS (true) STORED,
    CHECK (NOT ('00000000-0000-0000-0000-000000000000'::uuid = ANY
        (ARRAY[tenant,project,recipe_revision,decision,handle,reviewer,authority,epoch]))),
    CHECK (decision<>handle)
);

-- Independent current observation from the authority owner. No insertion
-- from a consumed decision and no implicit fallback on expiry or replacement.
CREATE TABLE private_builds.standing (
    decision uuid PRIMARY KEY REFERENCES private_builds.consumed(decision),
    reviewer uuid NOT NULL,
    authority uuid NOT NULL,
    epoch uuid NOT NULL,
    attempt integer NOT NULL CHECK (attempt>0),
    valid_until timestamptz NOT NULL CHECK (isfinite(valid_until)),
    eligible boolean NOT NULL DEFAULT false
);

-- One terminal checkpoint independent of the mutable projection and standing.
-- Replacing those two records together cannot change the accepted attempt.
CREATE TABLE private_builds.settled (
    decision uuid PRIMARY KEY REFERENCES private_builds.consumed(decision),
    state text NOT NULL CHECK (state IN ('done','failed','stopped')),
    attempt integer NOT NULL CHECK (attempt>0)
);

-- This records terminal evidence only. No runnable payload or dispatch state.
CREATE TABLE private_builds.results (
    decision uuid PRIMARY KEY REFERENCES private_builds.consumed(decision),
    state text NOT NULL CHECK (state IN ('done','failed','stopped')),
    attempt integer NOT NULL CHECK (attempt>0)
);

-- A retired decision can never be reissued from a new review. Retire before
-- dropping the result. No role is granted permission to reverse retirement.
CREATE TABLE private_builds.retired (
    decision uuid PRIMARY KEY REFERENCES private_builds.consumed(decision)
);

-- A schema-only restore can inherit 0001 grants despite the archive ACLs.
-- No policies. Deny rows to all non-owner roles subject to row security.
-- Still require a fenced, complete restore with ownership and ACL checks.
ALTER TABLE private_builds.continuity ENABLE ROW LEVEL SECURITY;
ALTER TABLE private_builds.consumed ENABLE ROW LEVEL SECURITY;
ALTER TABLE private_builds.standing ENABLE ROW LEVEL SECURITY;
ALTER TABLE private_builds.settled ENABLE ROW LEVEL SECURITY;
ALTER TABLE private_builds.results ENABLE ROW LEVEL SECURITY;
ALTER TABLE private_builds.retired ENABLE ROW LEVEL SECURITY;

REVOKE ALL ON ALL TABLES IN SCHEMA private_builds FROM PUBLIC, anima_runtime;
-- Append only, including for an ordinary non-superuser object owner. A database
-- administrator can restore privileges or roll back the store. Still require
-- the external fence and independent continuity checks before reopening.
REVOKE UPDATE, DELETE, TRUNCATE ON private_builds.consumed,
    private_builds.settled, private_builds.retired FROM CURRENT_USER;

-- PostgreSQL checks referencing inserts with FOR KEY SHARE as the parent
-- owner. It needs UPDATE on at least one column. Only this constant can be
-- assigned DEFAULT. Keep every identity column immutable and runtime denied.
GRANT UPDATE (fk_lock) ON private_builds.consumed TO CURRENT_USER;

-- Future trusted callers must establish the current human session themselves.
-- An opaque selector alone is never authority. No access to raw job records.
CREATE FUNCTION private_builds.summary(actor uuid, request_handle uuid)
RETURNS TABLE(state text, attempt integer)
LANGUAGE sql SECURITY INVOKER SET search_path=pg_catalog,pg_temp AS $$
    SELECT r.state,r.attempt
    FROM private_builds.consumed d
    JOIN private_builds.continuity c ON c.tenant=d.tenant AND c.epoch=d.epoch
    JOIN private_builds.standing s ON s.decision=d.decision AND s.reviewer=d.reviewer
        AND s.authority=d.authority AND s.epoch=d.epoch
    JOIN private_builds.results r ON r.decision=d.decision AND r.attempt=s.attempt
    JOIN private_builds.settled t ON (t.decision,t.attempt,t.state)=(r.decision,r.attempt,r.state)
    WHERE d.reviewer=actor AND d.handle=request_handle
        AND c.reader_version=1 AND c.older_readers_fenced AND NOT c.held
        AND s.eligible AND s.valid_until>clock_timestamp()
        AND NOT EXISTS (SELECT FROM private_builds.retired t WHERE t.decision=d.decision)
$$;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA private_builds FROM PUBLIC, anima_runtime;
