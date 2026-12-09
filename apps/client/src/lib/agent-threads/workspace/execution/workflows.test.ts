import { expect, it } from 'vitest';
import { outcomeFrom } from '../../live/run';

const WORKFLOW = '0190f000-0000-7000-8000-000000000010';
const SCRIPT = '0190f000-0000-7000-8000-000000000011';
const REVISION = '0190f000-0000-7000-8000-000000000012';
const STEP = '0190f000-0000-7000-8000-000000000013';
const SESSION = '0190f000-0000-7000-8000-000000000014';

function saved(states: unknown[]) {
  return {
    outcome: 'local_workflow',
    workflow: {
      kind: 'saved',
      state: {
        id: WORKFLOW,
        name: 'Check branch',
        steps: states.map((state) => ({ id: STEP, draft: { name: 'Build', script: SCRIPT, revision: REVISION }, state })),
      },
    },
  };
}

it('exposes workflow dispatch only when the runner explicitly reports the capability', () => {
  const oldRunner = { outcome: 'version', version: 'same', workspace_changes: true };
  expect(outcomeFrom(oldRunner)).toEqual({ outcome: 'version', workspaceChanges: true });
  expect(outcomeFrom({ ...oldRunner, workflow_runs: 'true' })).toEqual(outcomeFrom(oldRunner));
  expect(outcomeFrom({ ...oldRunner, workflow_runs: true })).toEqual({ outcome: 'version', workspaceChanges: true, workflowRuns: true });
});

it('retains the exact terminal exit, rejects a contradictory result and refuses duplicate step IDs', () => {
  const failed = { state: 'reported', attempt: SESSION, result: 'failed', exit_code: 7 };
  expect(outcomeFrom(saved([failed]))).toEqual(saved([failed]));
  expect(outcomeFrom(saved([{ ...failed, exit_code: 0 }]))).toBeNull();
  expect(outcomeFrom(saved([failed, { state: 'pending' }]))).toBeNull();
});
