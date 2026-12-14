import type { ApiKeyInput } from '../api';

export const MAX_HISTORY_GRANTS = 8;

export interface ApplicationHistoryGrantDraft {
  readonly rowId: number;
  applicationId: string;
  deviceId: string;
  expiry: string;
}

export function emptyHistoryGrant(rowId: number): ApplicationHistoryGrantDraft {
  return { rowId, applicationId: '', deviceId: '', expiry: '' };
}

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const NIL = '00000000-0000-0000-0000-000000000000';

export function checkHistoryGrants(
  drafts: readonly ApplicationHistoryGrantDraft[],
  now: Date,
  keyExpiry: Date,
): NonNullable<ApiKeyInput['applicationHistory']> | string {
  if (drafts.length < 1 || drafts.length > MAX_HISTORY_GRANTS) return 'Add one to eight application and machine pairs.';
  const seen = new Set<string>();
  const grants: NonNullable<ApiKeyInput['applicationHistory']> = [];
  for (const [index, draft] of drafts.entries()) {
    const applicationId = draft.applicationId.trim();
    const deviceId = draft.deviceId.trim();
    const row = index + 1;
    if (![applicationId, deviceId].every((id) => UUID.test(id) && id !== NIL)) {
      return `Enter the application and machine UUIDs for pair ${String(row)}.`;
    }
    const pair = `${applicationId}/${deviceId}`;
    if (seen.has(pair)) return 'Grant each application and machine pair once.';
    seen.add(pair);
    const expiresAt = new Date(draft.expiry);
    if (!Number.isFinite(expiresAt.getTime()) || expiresAt <= now || expiresAt > keyExpiry) {
      return `Choose an expiry for pair ${String(row)} after now and within the key lifetime.`;
    }
    grants.push({ applicationId, deviceId, expiresAt: expiresAt.toISOString() });
  }
  return grants;
}
