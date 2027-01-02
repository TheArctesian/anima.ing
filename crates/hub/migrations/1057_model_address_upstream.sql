-- MG-T2 (MGW-012): a use of a cloud model names its provider. It has no copy and no node.
ALTER TABLE compute.model_address_uses
    ADD COLUMN upstream text CHECK (char_length(upstream) BETWEEN 1 AND 32),
    ADD CONSTRAINT model_address_uses_upstream_has_no_copy
        CHECK (upstream IS NULL OR (copy_id IS NULL AND node_id IS NULL));
