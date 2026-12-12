// The rows survive in the disposable source until backup takes its snapshot.
import { owner } from "../backup-fixture.ts";

export const thresholdTables = [
  "access.device_threshold_grants",
  "checks.threshold_fixture_requests",
  "checks.threshold_fixture_rule_destinations",
  "metrics.threshold_fixture_profiles",
  "metrics.threshold_sources",
  "metrics.threshold_slots",
  "notifications.threshold_fixture_destinations",
  "notifications.threshold_fixture_intents",
] as const;

const SAMPLE = `
    INSERT INTO access.operators (id, username, password_hash, created_at)
    VALUES ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'fixture', 'unusable-fixture', now());

    INSERT INTO access.api_tokens
        (id, operator_id, token_hash, scope, expires_at, created_at, kind, name,
         display_prefix, made_for, permissions)
    SELECT 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', id, decode(repeat('ab', 32), 'hex'),
           'write', now() + interval '1 day', now(), 'api_key', 'fixture threshold',
           'anima_test01', 'agent', ARRAY['DEVICE_THRESHOLD_REQUEST']
    FROM access.operators;

    UPDATE devices.devices SET metrics_source = 'daemon'
    WHERE id = '00000000-0000-0000-0000-0000000000a1';

    INSERT INTO metrics.daemons (device_id, token_sha256, expires_at)
    VALUES ('00000000-0000-0000-0000-0000000000a1', decode(repeat('cd', 32), 'hex'), now() + interval '1 day');

    INSERT INTO metrics.threshold_fixture_profiles
        (device_id, generation, device_generation, enrollment_generation, admitted_at)
    SELECT d.id, gen_random_uuid(), d.threshold_source_generation, a.threshold_enrollment_generation, now()
    FROM devices.devices AS d JOIN metrics.daemons AS a ON a.device_id = d.id;

    INSERT INTO access.device_threshold_grants
        (credential_id, operator_id, device_id, profile_generation, expires_at)
    SELECT t.id, t.operator_id, p.device_id, p.generation, now() + interval '1 hour'
    FROM access.api_tokens AS t CROSS JOIN metrics.threshold_fixture_profiles AS p
    WHERE t.name = 'fixture threshold';

    INSERT INTO metrics.threshold_sources
        (device_id, kind, generation, device_generation, enrollment_generation, profile,
         fixture_profile_generation, enabled_at, clock_floor)
    SELECT device_id, 'cpu_percent', gen_random_uuid(), device_generation, enrollment_generation,
           'disposable', generation, now() - interval '1 minute', now()
    FROM metrics.threshold_fixture_profiles;

    INSERT INTO metrics.threshold_slots(generation, endpoint, received_at, value)
    SELECT generation, date_bin('10 seconds', now(), '2000-01-01T00:00:00Z'), now(), 800000
    FROM metrics.threshold_sources;

    INSERT INTO checks.threshold_rules
        (id, device_id, kind, threshold_basis_points, source_generation, revision, evaluation_epoch,
         destination_ids)
    SELECT gen_random_uuid(), device_id, kind, 7500, generation, gen_random_uuid(), gen_random_uuid(),
           ARRAY['cccccccc-cccc-cccc-cccc-cccccccccccc']::uuid[]
    FROM metrics.threshold_sources;

    INSERT INTO checks.threshold_incidents(id, rule_id, evaluation_epoch, opened_window_end)
    SELECT gen_random_uuid(), id, evaluation_epoch, date_trunc('minute', now())
    FROM checks.threshold_rules;

    INSERT INTO notifications.channels(id, name, kind)
    VALUES ('cccccccc-cccc-cccc-cccc-cccccccccccc', 'disposable fixture', 'webhook');

    INSERT INTO notifications.threshold_fixture_destinations(channel_id, grant_id)
    VALUES ('cccccccc-cccc-cccc-cccc-cccccccccccc', gen_random_uuid());

    INSERT INTO checks.threshold_fixture_rule_destinations(rule_id, channel_id, grant_id)
    SELECT rule.id, dest.channel_id, dest.grant_id
    FROM checks.threshold_rules AS rule
    JOIN notifications.threshold_fixture_destinations AS dest ON dest.channel_id = ANY(rule.destination_ids);

    INSERT INTO notifications.threshold_fixture_intents
        (id, channel_id, destination_grant, rule_id, evaluation_epoch, rule_revision,
         source_generation, incident_id, kind, window_end, decided_at)
    SELECT gen_random_uuid(), dest.channel_id, dest.grant_id, rule.id, rule.evaluation_epoch,
           rule.revision, rule.source_generation, active.id, 'opened', active.opened_window_end, now()
    FROM checks.threshold_rules AS rule
    JOIN checks.threshold_incidents AS active ON active.rule_id = rule.id
    JOIN notifications.threshold_fixture_destinations AS dest ON dest.channel_id = ANY(rule.destination_ids);

    INSERT INTO checks.threshold_fixture_requests
        (id, credential_id, operator_id, device_id, caller_request_id, revision, source_profile,
         preparation_boot, preparation_until_tick, proposal, proposal_digest, created_at, expires_at)
    SELECT gen_random_uuid(), g.credential_id, g.operator_id, g.device_id, gen_random_uuid(),
           gen_random_uuid(), p.generation, decode(repeat('01', 32), 'hex'), 300000,
           '{"kind":"fixture"}', decode(repeat('ef', 32), 'hex'),
           now(), now() + interval '5 minutes'
    FROM access.device_threshold_grants AS g
    JOIN metrics.threshold_fixture_profiles AS p ON p.device_id = g.device_id
`;

export async function seedThresholdRows(): Promise<void> {
  await owner(SAMPLE);
}
