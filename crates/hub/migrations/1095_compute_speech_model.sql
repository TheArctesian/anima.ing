-- The speech model of voice control in the library and on a machine (VOC-022; contracts/compute/voice-models.md,
-- Sections 7 and 8).

alter table compute.variants
    drop constraint variants_format_check,
    add constraint variants_format_check check (format in ('gguf', 'mlx', 'safetensors', 'onnx_transducer'));

alter table compute.copies
    drop constraint copies_format_check,
    add constraint copies_format_check check (format in ('gguf', 'mlx', 'safetensors', 'onnx_transducer'));

-- What the last model claim of the machine said (contracts/compute/model-work.md, Section 3). Empty for a daemon that
-- does not say it: such a machine gets only the formats of the first version.
alter table jobs.machines add column model_formats text[] not null default '{}';
