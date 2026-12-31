-- Operator consent for isolated tests. No publishing or signing rights.
CREATE TABLE jobs.test_builders (
    operator_id uuid PRIMARY KEY REFERENCES access.operators(id) ON DELETE CASCADE,
    enabled boolean NOT NULL DEFAULT false,
    excluded uuid[] NOT NULL DEFAULT '{}'
);
