import { changesFrom, type Changes } from './changes';
import { checkFrom, type RemoteCheck } from './git-remote';

export type GitWriteRequest =
  | { readonly git: 'status' | 'review_commit' | 'preview_push' | 'ask_remote' }
  | { readonly git: 'confirm_push'; readonly review: string }
  | { readonly git: 'trust'; readonly shown: string }
  | { readonly git: 'commit'; readonly reviewed: string; readonly message: string; readonly files?: readonly string[]; readonly new_branch?: string };

export type GitWriteAction = { readonly call: 'git_v2'; readonly thread: string; readonly repository: string } & GitWriteRequest;

export interface CommitStatus {
  readonly branch: string | undefined;
  readonly isDefault: boolean;
  readonly settings: readonly string[];
  readonly digest: string | undefined;
  readonly remote: RemoteCheck | undefined;
}

export type GitWriteOutcome =
  | { readonly outcome: 'git'; readonly result: 'status'; readonly status: CommitStatus }
  | { readonly outcome: 'git'; readonly result: 'changes'; readonly patch: Changes }
  | { readonly outcome: 'git'; readonly result: 'committed'; readonly commit: string }
  | { readonly outcome: 'git'; readonly result: 'trusted' };

export type PushPreview = PushDestination & { readonly outcome: 'git'; readonly result: 'push_preview'; readonly review: string; readonly commit: string };
export type Pushed = PushDestination & { readonly outcome: 'git'; readonly result: 'pushed'; readonly previouslyPushed: boolean; readonly prePush: 'passed' | 'no_hook' | 'skipped' | undefined };
interface PushDestination { readonly remote: string; readonly url: string; readonly branch: string }

const oid = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/;

function statusFrom(raw: Readonly<Record<string, unknown>>): GitWriteOutcome | null {
  if (typeof raw.is_default_branch !== 'boolean' || (raw.branch !== undefined && typeof raw.branch !== 'string')) return null;
  const settings = raw.changed ?? [];
  if (!Array.isArray(settings) || !(settings as unknown[]).every((line): line is string => typeof line === 'string')) return null;
  const digest = typeof raw.accept === 'string' && oid.test(raw.accept) ? raw.accept : undefined;
  return { outcome: 'git', result: 'status', status: { branch: raw.branch, isDefault: raw.is_default_branch, settings: settings as string[], digest, remote: checkFrom(raw.remote_check) } };
}

function pushFrom(raw: Readonly<Record<string, unknown>>): PushPreview | Pushed | null {
  const { remote, url, branch } = raw;
  if (typeof remote !== 'string' || typeof url !== 'string' || typeof branch !== 'string') return null;
  if (raw.result === 'push_preview') {
    const { review, commit } = raw;
    if (typeof review !== 'string' || !/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/.test(review) || typeof commit !== 'string' || !oid.test(commit)) return null;
    return { outcome: 'git', result: 'push_preview', review, remote, url, branch, commit };
  }
  if (typeof raw.up_to_date !== 'boolean') return null;
  const hook = raw.pre_push;
  const prePush = hook === 'passed' || hook === 'no_hook' || hook === 'skipped' ? hook : undefined;
  return { outcome: 'git', result: 'pushed', remote, url, branch, previouslyPushed: raw.up_to_date, prePush };
}

export function gitWriteFrom(raw: Readonly<Record<string, unknown>>): GitWriteOutcome | PushPreview | Pushed | null {
  if (raw.outcome !== 'git') return null;
  switch (raw.result) {
    case 'status':
      return statusFrom(raw);
    case 'changes': {
      const patch = changesFrom(raw);
      return patch === null ? null : { outcome: 'git', result: 'changes', patch };
    }
    case 'committed':
      return typeof raw.commit === 'string' && oid.test(raw.commit) ? { outcome: 'git', result: 'committed', commit: raw.commit } : null;
    case 'trusted':
      return { outcome: 'git', result: 'trusted' };
    case 'push_preview':
    case 'pushed':
      return pushFrom(raw);
    default:
      return null;
  }
}
