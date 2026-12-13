import type { Configuration } from './api';

export type RecordVersion = NonNullable<Configuration['recorded']>;
export type Policy = NonNullable<RecordVersion['services'][number]['restartPolicy']>;
export const modes: Record<Policy['mode'], string> = {
  NO: 'Never',
  ALWAYS: 'Always',
  UNLESS_STOPPED: 'Unless stopped',
  ON_FAILURE: 'On failure',
};

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const MAX = '18446744073709551615';

export function validId(value: string): boolean {
  return typeof value === 'string' && UUID.test(value) && value !== '00000000-0000-0000-0000-000000000000';
}

export function validPolicy(policy: Policy): boolean {
  if (!policy || typeof policy.mode !== 'string' || !Object.hasOwn(modes, policy.mode)) return false;
  const limit = policy.failureLimit;
  return limit === null || (policy.mode === 'ON_FAILURE' && typeof limit === 'string' &&
    /^(0|[1-9][0-9]{0,19})$/.test(limit) && (limit.length < MAX.length || limit <= MAX));
}

export function verified(row: Configuration, app: string, device: string): boolean {
  if (!row || row.applicationId !== app || row.deviceId !== device || !validId(app) || !validId(device)) return false;
  if (row.state !== 'RECORDED') return (row.state === 'RECONCILING' || row.state === 'UNAVAILABLE') && row.recorded === null;
  const record = row.recorded;
  if (!record || !validId(record.version) || typeof record.recordedAt !== 'string' ||
    !/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?(?:Z|[+-]\d\d:\d\d)$/.test(record.recordedAt) ||
    !Number.isFinite(Date.parse(record.recordedAt))) return false;
  return validServices(record.services);
}

function validServices(services: RecordVersion['services']): boolean {
  return Array.isArray(services) && services.length >= 1 && services.length <= 32 &&
    services.every((entry, index) => entry && typeof entry.service === 'string' &&
      /^[a-z0-9][a-z0-9_-]{0,62}$/.test(entry.service) &&
      (index === 0 || (services[index - 1]?.service ?? '') < entry.service) &&
      (entry.restartPolicy === null || validPolicy(entry.restartPolicy)));
}

// A version names a single immutable receipt. Reject drift anywhere in its projection.
export function sameRecord(previous: RecordVersion | null | undefined, next: RecordVersion): boolean {
  return previous?.version === next.version && previous.recordedAt === next.recordedAt &&
    previous.services.length === next.services.length && previous.services.every((entry, index) => {
      const current = next.services[index];
      return current?.service === entry.service && current.restartPolicy?.mode === entry.restartPolicy?.mode &&
        current.restartPolicy?.failureLimit === entry.restartPolicy?.failureLimit;
    });
}

export function restart(policy: Policy | null): string {
  if (policy === null) return 'No declaration';
  if (policy.failureLimit === null) return modes[policy.mode];
  if (policy.failureLimit === '0') return 'On failure (no retry limit)';
  return `On failure (${policy.failureLimit} retries)`;
}
