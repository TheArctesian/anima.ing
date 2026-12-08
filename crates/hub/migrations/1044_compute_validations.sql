-- The validation of a copy and the runtime of each model server (K2 range 1040-1059; compute plan
-- task L1-8; contract K11 Sections 8 and 11; CMP-006, RTC-007, PULL-011).
--
-- `server_runtimes` holds, for each machine, the servers of its last done `model_report`: the
-- runtime of each server and, when the machine has exactly one installed release of that runtime,
-- its version and backend. A new report replaces the rows of its machine.
--
-- `validations` holds the last `model_measure` that the hub asked for each copy: the server that
-- runs it, the runtime, the version and the backend of that server when it was asked, and the
-- job. `pull_job_id` is the pull of the copy at that time, so that a copy pulled again is not
-- validated by an earlier measure. The state of the validation is not stored: the hub derives
-- it from the job (K11 Section 11). Removing a copy or a device removes its rows.
--
-- Privileges: migration 0001's default privileges give `anima_runtime` SELECT, INSERT, UPDATE
-- and DELETE on the new tables. No row holds a secret, a path or text of a runtime.

create table compute.server_runtimes (
    device_id uuid not null,
    server_id uuid not null,
    runtime text not null,
    version text null,
    backend text null,
    read_at timestamptz not null,
    constraint server_runtimes_pkey primary key (device_id, server_id),
    constraint server_runtimes_device_id_fkey foreign key (device_id)
        references devices.devices (id) on delete cascade,
    constraint server_runtimes_runtime_check
        check (runtime in ('llama_server', 'mlx_lm', 'vllm')),
    constraint server_runtimes_version_check
        check (version is null or version ~ '^[0-9A-Za-z.+_-]{1,64}$'),
    constraint server_runtimes_backend_check
        check (backend is null or backend in ('metal', 'cuda', 'rocm', 'vulkan', 'cpu'))
);

create table compute.validations (
    copy_id uuid not null,
    pull_job_id uuid not null,
    job_id uuid not null,
    server_id uuid not null,
    runtime text null,
    version text null,
    backend text null,
    asked_at timestamptz not null,
    constraint validations_pkey primary key (copy_id),
    constraint validations_copy_id_fkey foreign key (copy_id)
        references compute.copies (id) on delete cascade,
    constraint validations_runtime_check
        check (runtime is null or runtime in ('llama_server', 'mlx_lm', 'vllm')),
    constraint validations_version_check
        check (version is null or version ~ '^[0-9A-Za-z.+_-]{1,64}$'),
    constraint validations_backend_check
        check (backend is null or backend in ('metal', 'cuda', 'rocm', 'vulkan', 'cpu'))
);
