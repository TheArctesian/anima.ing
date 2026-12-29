-- The runtime `anima_speech` of the models of voice control (VOC-044; contracts/compute/voice-models.md, Section 8).
-- A model report can hold a server of it beside the others; without this word the hub would refuse the whole report.

alter table compute.server_runtimes
    drop constraint server_runtimes_runtime_check,
    add constraint server_runtimes_runtime_check
        check (runtime in ('llama_server', 'mlx_lm', 'vllm', 'anima_speech'));

alter table compute.validations
    drop constraint validations_runtime_check,
    add constraint validations_runtime_check
        check (runtime is null or runtime in ('llama_server', 'mlx_lm', 'vllm', 'anima_speech'));
