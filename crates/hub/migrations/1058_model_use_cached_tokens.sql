-- MG-T6 (MGW-014): the cached parts of input_tokens, each with a price of its own. NULL is unknown.
ALTER TABLE compute.model_address_uses
    ADD COLUMN cache_read_tokens bigint CHECK (cache_read_tokens >= 0),
    ADD COLUMN cache_write_tokens bigint CHECK (cache_write_tokens >= 0);
