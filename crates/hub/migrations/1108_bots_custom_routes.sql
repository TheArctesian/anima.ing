-- CH24. Custom runtimes require a specific device with a trusted port.
ALTER TABLE bots.bots
    DROP CONSTRAINT bots_local_model,
    ADD CONSTRAINT bots_local_model CHECK (local_model IS NULL OR (
        device_id IS NOT NULL AND NOT any_device AND agent_threads.valid_local_model(local_model)
    ));
