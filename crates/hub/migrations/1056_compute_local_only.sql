-- A local-only device can still run models on its own (C3-EXPLAIN).
ALTER TABLE compute.device_policies ADD COLUMN local_only boolean NOT NULL DEFAULT false;
