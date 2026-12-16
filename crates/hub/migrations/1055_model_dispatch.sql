-- Capture the placement at dispatch even if the remote lease ends before the receipt.
ALTER TABLE compute.model_address_uses ADD COLUMN dispatch jsonb
    CHECK (jsonb_typeof(dispatch) = 'object' AND octet_length(dispatch::text) <= 1024);
