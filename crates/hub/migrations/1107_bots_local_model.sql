-- CH23. A local runtime belongs to a specific node. Existing bots keep their program defaults.
alter table bots.bots
    add column local_model text,
    add constraint bots_local_model check (local_model is null or (
        device_id is not null and not any_device and
        octet_length(local_model) <= 255 and
        local_model ~ '^@(ollama|lmstudio)/[A-Za-z0-9][A-Za-z0-9._:/-]*$'
    ));
