import { untrack } from 'svelte';
import { readLink } from '$lib/desktop/link/shell';
import type { SessionEnding } from '../../../ending';
import type { GuacamoleState, SessionTunnel } from '../../../tunnel/guacamole/tunnel';
import type { SessionConnection } from '../../session.svelte';

const RETRY_DELAYS = [1, 2, 4, 8, 15, 30, 30, 30, 30, 30];
const RETRYABLE = new Set(['TIMEOUT', 'HUB_SHUTDOWN', 'GATEWAY_ERROR']);

function retryDelay(ending: SessionEnding, retries: number, jitter: number): number | undefined {
  const delay = RETRY_DELAYS[retries];
  if (delay === undefined) return undefined;
  const canRetry = ending.reason === undefined ? ending.opened : RETRYABLE.has(ending.reason);
  return canRetry ? delay * (800 + jitter * 400) : undefined;
}

function waitForReconnect(delay: number, mobile: boolean, reconnect: () => void): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let stopped = false;
  let checking = false;
  function stop() {
    stopped = true;
    window.clearTimeout(timer);
    window.removeEventListener('online', attempt);
    document.removeEventListener('visibilitychange', visible);
  }
  async function check() {
    if (checking) return;
    checking = true;
    const link = mobile ? await readLink() : undefined;
    checking = false;
    if (stopped) return;
    if (!navigator.onLine || (link !== undefined && (!link.ok || link.value.state !== 'up'))) {
      timer = setTimeout(attempt, 1000);
      return;
    }
    stop();
    reconnect();
  }
  function attempt() {
    window.clearTimeout(timer);
    void check();
  }
  function visible() {
    if (document.visibilityState === 'visible') attempt();
  }
  timer = setTimeout(attempt, delay);
  window.addEventListener('online', attempt);
  document.addEventListener('visibilitychange', visible);
  return stop;
}

interface Options {
  visible(): boolean;
  readonly mobile: boolean;
  reconnect(): void;
}

/** A remote session opens a fresh tunnel after a drop. It reselects only a monitor the new server layout lists. */
export function vncReconnect(connection: SessionConnection<SessionTunnel, GuacamoleState>, options: Options): () => boolean {
  let retries = $state(0);
  let lastDisplay: string | undefined;
  let displayTunnel: SessionTunnel | undefined;
  const delay = $derived.by(() => {
    const stage = connection.stage;
    if (stage.kind !== 'ended' || !options.visible()) return undefined;
    return retryDelay(stage.ending, retries, Math.random());
  });

  $effect(() => {
    if (connection.ready) retries = 0;
    if (delay === undefined) return;
    return waitForReconnect(delay, options.mobile, () => {
      retries += 1;
      options.reconnect();
    });
  });

  $effect(() => {
    const stage = connection.stage;
    if (stage.kind !== 'open') return;
    const { tunnel, state } = stage;
    const layout = state.displays;
    if (layout === undefined || layout.monitors.length === 0) return;
    if (displayTunnel !== tunnel) {
      displayTunnel = tunnel;
      const restore = lastDisplay;
      if (layout.monitors.length > 1 && restore !== undefined && restore !== layout.active && layout.monitors.includes(restore)) {
        untrack(() => tunnel.selectDisplay?.(restore));
        return;
      }
    }
    if (state.displayPending !== true) lastDisplay = layout.active;
  });
  return () => delay !== undefined;
}
