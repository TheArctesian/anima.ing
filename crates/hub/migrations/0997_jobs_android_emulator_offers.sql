-- CON-001. Only an accepted daemon device claim may replace its disposable emulator offer.
CREATE TABLE jobs.android_emulator_offers (
    account_id uuid NOT NULL REFERENCES access.operators (id) ON DELETE CASCADE,
    device_id uuid NOT NULL REFERENCES devices.devices (id) ON DELETE CASCADE,
    expires_at timestamptz NOT NULL,
    pairs jsonb NOT NULL CHECK (
        jsonb_typeof(pairs) = 'array' AND jsonb_array_length(pairs) BETWEEN 1 AND 16
    ),
    PRIMARY KEY (account_id, device_id)
);
