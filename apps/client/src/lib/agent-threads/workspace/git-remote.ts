export interface RemoteCheck {
  readonly branch: string;
  readonly remote: string;
  readonly url: string;
  readonly local: string;
  readonly commit: string | null;
  readonly askedAt: number;
  readonly failed: boolean;
  readonly fromAnima: boolean;
}

export interface RemoteOutcome { readonly outcome: 'git'; readonly result: 'remote_checked'; readonly check: RemoteCheck }

const oid = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/;

export function checkFrom(value: unknown): RemoteCheck | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const { branch, remote, url, local, commit, asked_at: askedAt, failed, from_anima: fromAnima } = value as Record<string, unknown>;
  if (typeof branch !== 'string' || typeof remote !== 'string' || typeof url !== 'string' || typeof local !== 'string' || !oid.test(local)) return undefined;
  if (commit !== null && (typeof commit !== 'string' || !oid.test(commit))) return undefined;
  if (typeof askedAt !== 'number' || !Number.isSafeInteger(askedAt) || askedAt < 0 || askedAt > 8.64e12) return undefined;
  if (typeof failed !== 'boolean' || typeof fromAnima !== 'boolean') return undefined;
  return { branch, remote, url, local, commit, askedAt, failed, fromAnima };
}

export function remoteFrom(raw: Readonly<Record<string, unknown>>): RemoteOutcome | null {
  if (raw.outcome !== 'git' || raw.result !== 'remote_checked') return null;
  const check = checkFrom(raw);
  return check === undefined ? null : { outcome: 'git', result: 'remote_checked', check };
}
