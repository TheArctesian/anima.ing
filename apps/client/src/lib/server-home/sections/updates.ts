import { updateStatus } from '$lib/os-updates/status';
import type { Updates } from '../home';

/** The same boot state that the daemon reports for each phase (`daemon_core::os_update_status`). */
const BOOT_OF_PHASE: Readonly<Partial<Record<string, Updates['boot']>>> = {
  idle: 'current',
  current: 'current',
  staged: 'current',
  withdrawn: 'current',
  'rolled-back': 'fallback',
  booting: 'unknown',
};

/** The part from the status of the updater, which is the machine's own text; null when it has no phase that is known. */
export function updates(value: unknown): Updates | null {
  const status = updateStatus(value);
  const boot = BOOT_OF_PHASE[status.phase];
  return boot === undefined ? null : { installed: status.installed, staged: status.phase === 'staged' ? status.version : null, checkedAt: null, boot };
}
