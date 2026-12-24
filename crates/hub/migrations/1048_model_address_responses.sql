ALTER TABLE compute.model_address_uses
    DROP CONSTRAINT model_address_uses_endpoint_check,
    ADD CONSTRAINT model_address_uses_endpoint_check
        CHECK (endpoint IN ('chat_completions', 'messages', 'responses'));
