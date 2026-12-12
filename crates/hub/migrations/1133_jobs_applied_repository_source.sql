-- H87's immutable job inputs and latest exact installed settlement are private Jobs evidence.
CREATE TABLE jobs.application_repository_work (
    job_id uuid PRIMARY KEY REFERENCES jobs.application_history_work(job_id) ON DELETE CASCADE,
    device_id uuid NOT NULL,
    repository_id uuid NOT NULL,
    path text NOT NULL CHECK (octet_length(path) BETWEEN 1 AND 1024),
    commit_sha text NOT NULL CHECK (commit_sha ~ '^[0-9a-f]{40}$')
);
CREATE INDEX application_repository_work_device ON jobs.application_repository_work (device_id);

CREATE TABLE jobs.application_repository_source (
    application_id uuid PRIMARY KEY REFERENCES jobs.application_machines(application_id) ON DELETE CASCADE,
    device_id uuid NOT NULL,
    generation uuid NOT NULL,
    job_id uuid NOT NULL,
    attempt bigint NOT NULL CHECK (attempt > 0),
    repository_id uuid NOT NULL,
    path text NOT NULL CHECK (octet_length(path) BETWEEN 1 AND 1024),
    commit_sha text NOT NULL CHECK (commit_sha ~ '^[0-9a-f]{40}$'),
    settled_at timestamptz,
    evidence_until timestamptz,
    CHECK ((settled_at IS NULL AND evidence_until IS NULL)
        OR (settled_at IS NOT NULL AND evidence_until IS NOT NULL AND evidence_until > settled_at))
);
CREATE INDEX application_repository_source_device ON jobs.application_repository_source (device_id);
