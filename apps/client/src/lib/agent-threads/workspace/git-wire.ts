import { gitWriteFrom, type GitWriteAction, type GitWriteOutcome, type Pushed, type PushPreview } from './git-write';
import { remoteFrom, type RemoteOutcome } from './git-remote';
import { recordedFrom, type RecordedPullRequestAction, type RecordedPullRequestOutcome } from './recorded-pull-request';
import { pullRequestFrom, type PullRequestOutcome, type WorkspacePullRequestAction } from './pull-request';
import { restoreFrom, type RestoreAction, type RestoreOutcome } from './restore';

export type GitAction = GitWriteAction | RestoreAction | WorkspacePullRequestAction | RecordedPullRequestAction;
export type GitOutcome = GitWriteOutcome | PushPreview | Pushed | RestoreOutcome | PullRequestOutcome | RemoteOutcome | RecordedPullRequestOutcome;

export function gitFrom(value: Readonly<Record<string, unknown>>): GitOutcome | null {
  return pullRequestFrom(value) ?? restoreFrom(value) ?? remoteFrom(value) ?? recordedFrom(value) ?? gitWriteFrom(value);
}
