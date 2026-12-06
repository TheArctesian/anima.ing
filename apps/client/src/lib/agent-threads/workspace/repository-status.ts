import { isRecord } from '../live/wire/fields';

export interface RepositoryStatus {
  readonly files: number;
  readonly hasRemote: boolean;
  readonly hasUpstream: boolean;
  readonly detached: boolean;
  readonly ahead: number;
  readonly behind: number;
}

export interface RepositoryStatusOutcome {
  readonly outcome: 'git_read';
  readonly status: RepositoryStatus | null;
}

function count(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
}

export function repositoryStatusFrom(raw: unknown): RepositoryStatusOutcome | null {
  if (!isRecord(raw)) return null;
  if (raw.result === 'refused') return { outcome: 'git_read', status: null };
  if (raw.result !== 'status' || !isRecord(raw.status)) return null;
  const { files, detached, ahead, behind, has_remote: hasRemote, has_upstream: hasUpstream } = raw.status;
  if (!count(files) || !count(ahead) || !count(behind) || typeof detached !== 'boolean' ||
    typeof hasRemote !== 'boolean' || typeof hasUpstream !== 'boolean') return null;
  return { outcome: 'git_read', status: { files, detached, ahead, behind, hasRemote, hasUpstream } };
}
