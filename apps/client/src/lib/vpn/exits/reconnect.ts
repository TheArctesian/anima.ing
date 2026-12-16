import { changeExit, supportsExit, type ExitOptions, type ExitStatus } from '$lib/desktop/link/exit';
import { readLink } from '$lib/desktop/link/shell';
import type { Hub } from '$lib/hub/hub';
import { requestExit } from '$lib/link/api';

import { controls, start } from '../runtime/control';
import { preferences } from '../runtime/preferences';
export { settings } from '../runtime/settings';

export function interrupted(status: ExitStatus): boolean {
  return status.action === 'blocked' || status.action === 'lost';
}

export async function retry(hub: Hub, options: ExitOptions, cancelled: () => boolean): Promise<void> {
  if (hub.address.origin !== options.hub) return;
  const local = await readLink();
  if (!local.ok || local.value.publicKey !== options.caller || cancelled()) return;
  const secret = await requestExit(hub, options.target, options.caller);
  // The native session ID also guards the gap between this check and delivery.
  if (!cancelled()) await changeExit('retry', secret, options);
}

export function watchExit(hub: Hub): (() => void) | undefined {
  if (!supportsExit()) return;
  const runtime = typeof window === 'undefined' ? undefined : controls(hub);
  let closed = false;
  let timer: ReturnType<typeof setTimeout>;
  let checking = false;
  function wake(): void {
    if (closed || checking || document.hidden) return;
    clearTimeout(timer);
    delay = 3000;
    void check();
  }
  let delay = 3000;
  let session = '';
  async function check(): Promise<void> {
    checking = true;
    try {
      const status = await changeExit('status');
      if (closed) return;
      await runtime?.tick(status);
      const options = status.options;
      if (!options?.autoReconnect || !interrupted(status) || options.hub !== hub.address.origin || closed) {
        delay = 3000;
        return;
      }
      if (session !== options.session) delay = 3000;
      session = options.session;
      delay = Math.min(60000, delay * 2);
      try {
        await retry(hub, options, () => closed);
      } catch {
        if (!closed && delay >= 12000 && preferences(options.hub).failover === 'on') await start(hub, status, () => closed, 'backup');
      }
    } catch {
      // Offline or suspended. The next check revalidates the current session.
    } finally {
      checking = false;
      if (!closed) timer = setTimeout(() => void check(), delay);
    }
  }
  timer = setTimeout(() => void check(), delay);
  if (runtime) {
    window.addEventListener('online', wake);
    document.addEventListener('visibilitychange', wake);
  }
  return () => {
    closed = true;
    runtime?.stop();
    clearTimeout(timer);
    if (runtime) {
      window.removeEventListener('online', wake);
      document.removeEventListener('visibilitychange', wake);
    }
  };
}
