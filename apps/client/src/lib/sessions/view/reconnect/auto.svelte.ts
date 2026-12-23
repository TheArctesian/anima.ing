import { untrack } from 'svelte';
import { readLink } from '$lib/desktop/link/shell';
import { NO_TRIES, ReconnectSeries, type SeenStage, type Tries } from './series';

interface Options {
  /** The pane of the session is on screen: its tab is selected. */
  visible(): boolean;
  /** The phone app: a try waits for the link of the phone, not for the `online` event (RA-060, MOB-058). */
  readonly phone: boolean;
  /** The view's own reconnect: a new connection, which asks for a new single-use ticket (K4 §1). */
  reconnect(): void;
}

/**
 * The link of a phone that joined a hub must be Up. MOB-058 is not built: `link_status` of the phone says only
 * whether its library runs, so "up" is read as the state Up. A phone with no link, or a status the shell cannot
 * give, does not wait.
 */
async function phoneLinkUp(): Promise<boolean> {
  const link = await readLink();
  return !link.ok || !link.value.joined || link.value.state === 'up';
}

/**
 * The automatic reconnect of one session tab (RA-054, RA-060). A try waits while the page or the pane is hidden and
 * while the system has no network; on a desktop the `online` event and the page or the pane coming back start it at
 * once, and on a phone the link coming Up does.
 */
export function autoReconnect(connection: { readonly stage: SeenStage }, options: Options): { readonly current: Tries } {
  let tries: Tries = $state(NO_TRIES);
  const shown = () => document.visibilityState === 'visible' && options.visible();
  const series = new ReconnectSeries({
    timer: {
      set: (callback, ms) => window.setTimeout(callback, ms),
      clear: (handle) => {
        window.clearTimeout(handle as number);
      },
    },
    now: () => Date.now(),
    random: () => Math.random(),
    gate: () => (shown() && navigator.onLine ? (options.phone ? phoneLinkUp() : true) : false),
    retry: () => {
      options.reconnect();
    },
    onchange: (next) => {
      tries = next;
    },
  });

  $effect(() => {
    const stage = connection.stage;
    untrack(() => {
      series.see(stage);
    });
  });

  $effect(() => {
    if (options.visible()) untrack(() => series.trigger());
  });

  $effect(() => {
    const online = () => {
      series.trigger();
    };
    const visibility = () => {
      if (document.visibilityState === 'visible') series.trigger();
    };
    if (!options.phone) window.addEventListener('online', online);
    document.addEventListener('visibilitychange', visibility);
    return () => {
      window.removeEventListener('online', online);
      document.removeEventListener('visibilitychange', visibility);
      series.stop();
    };
  });

  return {
    get current() {
      return tries;
    },
  };
}
