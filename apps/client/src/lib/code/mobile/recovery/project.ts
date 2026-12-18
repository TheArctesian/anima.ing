import { inventory } from '../../nodes/workspace/records';
import type { Destination } from '../../nodes/workspace/phone';
import type { NodeCodeApi } from '../../nodes/api';
import type { RecoveryScope } from '../remote/recovery';

export const interrupted = 'pending-phone-project';

export function readProject(value: string): Destination | null {
  if (!value) return null;
  try {
    const target = JSON.parse(value) as Destination;
    return typeof target.device === 'string' && typeof target.name === 'string'
      && (target.program === 'claude_code' || target.program === 'codex')
      && typeof target.project === 'string' && target.project.length > 0
      && (!target.source || typeof target.source === 'string') ? target : null;
  } catch { return null; }
}

// Reads can resume after app suspension. The phone never resubmits an
// attachment or a prompt when the result of the original write is unknown.
export function observeProject(
  scope: RecoveryScope, api: Pick<NodeCodeApi, 'workspaceInventory'>,
  target: Destination, report: (message: string) => void,
) {
  let busy = false;
  let closed = false;
  const active = () => !closed && scope.active;
  const eligible = () => active() && !busy && navigator.onLine;
  async function check() {
    if (!eligible()) return;
    busy = true;
    try {
      if (!(await scope.authorize()).ok || !active()) return;
      const response = await api.workspaceInventory(target.device);
      if (!active()) return;
      const view = response.ok && inventory(response.value.managedNodeWorkspaces, target.device);
      if (!view || !view.available) { report('Waiting for your computer.'); return; }
      const row = view.rows.find(({ phoneProject: label }) => label && label.name === target.project
        && label.program === target.program && label.source === target.source);
      if (!row || row.failure) report('Review setup before continuing.');
      else if (row.state === 'completed' && row.phase === 'running') report('Workspace is running. Check delivery before sending again.');
      else report('Setup has not finished.');
    } catch { if (active()) report('Waiting for a connection.'); }
    finally { busy = false; }
  }
  void check();
  const timer = setInterval(() => { void check(); }, 30000);
  window.addEventListener('online', check);
  document.addEventListener('visibilitychange', check);
  return () => {
    closed = true;
    clearInterval(timer);
    window.removeEventListener('online', check);
    document.removeEventListener('visibilitychange', check);
  };
}
