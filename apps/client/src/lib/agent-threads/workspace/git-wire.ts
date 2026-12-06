import { gitWriteFrom, type GitWriteAction, type GitWriteOutcome, type Pushed, type PushPreview } from './git-write';
import { pullRequestFrom, type PullRequestOutcome, type WorkspacePullRequestAction } from './pull-request';
import { restoreFrom, type RestoreAction, type RestoreOutcome } from './restore';

export type GitAction = GitWriteAction | RestoreAction | WorkspacePullRequestAction;
export type GitOutcome = GitWriteOutcome | PushPreview | Pushed | RestoreOutcome | PullRequestOutcome;

export function gitFrom(value: Readonly<Record<string, unknown>>): GitOutcome | null {
  return pullRequestFrom(value) ?? restoreFrom(value) ?? gitWriteFrom(value);
}
