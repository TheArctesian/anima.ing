import { untrack } from 'svelte';
import type { GuacamoleState, SessionTunnel } from '../../../tunnel/guacamole/tunnel';
import type { SessionConnection } from '../../session.svelte';

/** A VNC session that opens a new tunnel selects again the monitor it showed, if the new layout of the server lists it. */
export function restoreDisplay(connection: SessionConnection<SessionTunnel, GuacamoleState>): void {
  let lastDisplay: string | undefined;
  let displayTunnel: SessionTunnel | undefined;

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
}
