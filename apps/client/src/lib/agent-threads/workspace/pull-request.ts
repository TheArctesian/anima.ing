export interface WorkspacePullRequestAction {
  readonly call: 'workspace_pull_request';
  readonly thread: string;
}

export type PullRequestOutcome =
  | { readonly outcome: 'git'; readonly result: 'pull_request'; readonly url: string }
  | { readonly outcome: 'git'; readonly result: 'refused'; readonly reason: string };

export function pullRequestFrom(frame: Readonly<Record<string, unknown>>): PullRequestOutcome | null {
  if (frame.outcome !== 'git') return null;
  const why = frame.why;
  if (frame.result === 'refused' && typeof why === 'object' && why !== null && 'refusal' in why && typeof why.refusal === 'string') {
    return { outcome: 'git', result: 'refused', reason: why.refusal };
  }
  if (frame.result !== 'pull_request' || typeof frame.url !== 'string') return null;
  let url: URL;
  try {
    url = new URL(frame.url);
  } catch {
    return null;
  }
  if (url.protocol !== 'https:' || url.username !== '' || url.password !== '') return null;
  if (url.host !== 'github.com' && url.host !== 'gitlab.com') return null;
  return { outcome: 'git', result: 'pull_request', url: url.href };
}
