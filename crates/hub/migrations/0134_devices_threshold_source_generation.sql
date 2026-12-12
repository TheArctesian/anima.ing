-- A switch away and back never restores threshold evidence of a former collection source.
ALTER TABLE devices.devices ADD COLUMN threshold_source_generation uuid NOT NULL DEFAULT gen_random_uuid();

CREATE FUNCTION devices.advance_threshold_source_generation() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.metrics_source IS DISTINCT FROM OLD.metrics_source THEN
        NEW.threshold_source_generation := gen_random_uuid();
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER threshold_source_generation
BEFORE UPDATE OF metrics_source ON devices.devices
FOR EACH ROW EXECUTE FUNCTION devices.advance_threshold_source_generation();
