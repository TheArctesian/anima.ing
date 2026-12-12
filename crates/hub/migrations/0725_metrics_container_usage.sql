-- HOST-018, R-820 and R-NEW-h10latestcontainersample. One newest observation per device.
create table metrics.container_usage (
    device_id uuid primary key references devices.devices (id) on delete cascade,
    sample_at timestamptz not null,
    received_at timestamptz not null,
    items jsonb not null
        check (case
            when jsonb_typeof(items) = 'array' then jsonb_array_length(items) <= 256
            else false
        end)
);
