import { changeExit, supportsExit, type ExitOptions, type ExitStatus } from '$lib/desktop/link/exit';
import { readLink } from '$lib/desktop/link/shell';
import type { Hub } from '$lib/hub/hub';
import { requestExit } from '$lib/link/api';

export function interrupted(status: ExitStatus): boolean {
  return status.action === 'blocked' || status.action === 'lost';
}

export function settings(profiles: Record<string, string>) {
  return {
    killSwitch: profiles.killSwitch !== 'off',
    autoReconnect: profiles.autoReconnect !== 'off',
    publicIp: profiles.publicIp === 'on',
    bypass: (profiles.bypass ?? '').split(/[,\s]+/).filter(Boolean),
  };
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
  let closed = false;
  let timer: ReturnType<typeof setTimeout>;
  let delay = 3000;
  let session = '';
  async function check(): Promise<void> {
    try {
      const status = await changeExit('status');
      const options = status.options;
      if (!options?.autoReconnect || !interrupted(status) || options.hub !== hub.address.origin || closed) {
        delay = 3000;
        return;
      }
      if (session !== options.session) delay = 3000;
      session = options.session;
      delay = Math.min(60000, delay * 2);
      await retry(hub, options, () => closed);
    } catch {
      // The hub or exit may still be offline. Never fall back to a different node.
    } finally {
      if (!closed) timer = setTimeout(() => void check(), delay);
    }
  }
  timer = setTimeout(() => void check(), delay);
  return () => { closed = true; clearTimeout(timer); };
}
