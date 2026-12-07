export interface PullRequestHead {
  readonly repository: string;
  readonly branch: string;
  readonly commit: string;
}

export interface PullRequestLink {
  readonly project_repository: string;
  readonly number: number;
  readonly expected: PullRequestHead;
}

export interface PullRequestContext {
  readonly head: PullRequestHead;
  readonly linked: PullRequestLink | null;
}

export type PullRequestOperation =
  | { readonly pr: 'read'; readonly only_if_linked?: boolean }
  | { readonly pr: 'attach'; readonly link: PullRequestLink }
  | { readonly pr: 'detach'; readonly expected: PullRequestHead; readonly number: number };

export type RecordedPullRequestAction = { readonly call: 'git_v2'; readonly git: 'recorded_pull_request'; readonly thread: string; readonly repository: string } & PullRequestOperation;

export interface RecordedPullRequestOutcome {
  readonly outcome: 'git';
  readonly result: 'recorded_pull_request';
  readonly context: PullRequestContext | null;
}

function headFrom(raw: unknown): PullRequestHead | null {
  if (typeof raw !== 'object' || raw === null) return null;
  const { repository, branch, commit } = raw as Record<string, unknown>;
  const slug = /^[a-z0-9_-][a-z0-9_.-]*\/[a-z0-9_-][a-z0-9_.-]*$/;
  if (typeof repository !== 'string' || !slug.test(repository) || typeof branch !== 'string' || branch.length === 0 || typeof commit !== 'string' || !/^(?:[0-9a-f]{40}|[0-9a-f]{64})$/.test(commit)) return null;
  return { repository, branch, commit };
}

function linkFrom(raw: unknown): PullRequestLink | null {
  if (typeof raw !== 'object' || raw === null) return null;
  const { project_repository, number, expected } = raw as Record<string, unknown>;
  const head = headFrom(expected);
  if (head === null || typeof project_repository !== 'string' || !/^[!-~]{1,128}$/.test(project_repository) || typeof number !== 'number' || !Number.isInteger(number) || number < 1 || number > 2_147_483_647) return null;
  return { project_repository, number, expected: head };
}

export function recordedFrom(frame: Readonly<Record<string, unknown>>): RecordedPullRequestOutcome | null {
  if (frame.outcome !== 'git' || frame.result !== 'recorded_pull_request') return null;
  const raw = frame.context;
  if (raw === null) return { outcome: 'git', result: 'recorded_pull_request', context: null };
  if (typeof raw !== 'object') return null;
  const { head, linked } = raw as Record<string, unknown>;
  const scope = headFrom(head);
  const link = linkFrom(linked);
  if (scope === null || (linked !== null && link === null)) return null;
  if (link !== null && (link.expected.repository !== scope.repository || link.expected.branch !== scope.branch)) return null;
  return { outcome: 'git', result: 'recorded_pull_request', context: { head: scope, linked: link } };
}
