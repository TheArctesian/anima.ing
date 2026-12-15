-- K2, FIT-005. Old receipts have no timing or placement evidence.
ALTER TABLE compute.model_address_uses ADD COLUMN local_decode_ms bigint
    CHECK (local_decode_ms BETWEEN 1 AND duration_ms);
CREATE INDEX model_address_local_decode
    ON compute.model_address_uses (computer_id, started_at DESC)
    WHERE local_decode_ms IS NOT NULL;
