import type { ScreenShell } from '$lib/desktop/remote-display/remote-display';
import type { SessionDisplay, SessionsApi } from '../../../api';
import type { GuacamoleState } from '../../../tunnel/guacamole/tunnel';
import { nativeScreen } from '../../../tunnel/native/screen';
import type { SocketConstructor } from '../../../tunnel/state';
import type { DeviceStarts, RemoteEvents, RemoteStart, RemoteStartResult } from '../../start';

/** The gateway cannot pass the picture of this device: it is not a Mac, or copying is off (RA-033). */
const NOT_PASSED = 0x0203;

export interface NativeParts {
  readonly shell: ScreenShell;
  readonly api: Pick<SessionsApi, 'endSession'>;
  /** The starts of a device, over `WebSocket` or the browser's own. */
  readonly starts: (deviceId: string, WebSocket?: SocketConstructor) => DeviceStarts;
}

/** A hub or gateway that does not pass the picture ends the session before the sign-in, or with `NOT_PASSED`. */
function refusedToPass(state: GuacamoleState): boolean {
  return !state.opened || state.gatewayError === NOT_PASSED;
}

/** `events`, kept back until the attempt is decided: what comes before is for nobody if the session starts again. */
function heldEvents(events: RemoteEvents, decide: (stays: boolean) => void) {
  let stays = false;
  let ended: GuacamoleState | undefined;
  const held: RemoteEvents = {
    onchange: (state) => {
      if (state.required !== undefined) decide(true);
      if (stays) events.onchange(state);
    },
    onend: (state) => {
      ended = state;
      decide(!refusedToPass(state));
      if (stays) events.onend(state);
    },
  };
  return {
    held,
    release: () => {
      stays = true;
      if (ended !== undefined) events.onend(ended);
    },
  };
}

/**
 * The starts of a device that show a Mac on the native screen (RA-084). When the hub or the gateway cannot pass the
 * picture, the session starts again as the drawn picture; the device keeps that way until the app starts again.
 */
export function nativeStarts({ shell, api, starts }: NativeParts): (deviceId: string) => DeviceStarts {
  const drawn = new Set<string>();

  async function onScreen(deviceId: string, display: SessionDisplay, events: RemoteEvents): Promise<RemoteStartResult | undefined> {
    let decide: (stays: boolean) => void = () => undefined;
    const decided = new Promise<boolean>((resolve) => { decide = resolve; });
    let pictured = false;
    const { screen, WebSocket } = nativeScreen(shell, {
      onpassed: () => { decide(true); },
      onpicture: () => { pictured = true; },
    });
    const { held, release } = heldEvents({
      onchange: events.onchange,
      onend: (state) => {
        // The Mac's stream came but no picture: the next try draws it.
        if (!pictured && state.gatewayError === undefined) drawn.add(deviceId);
        events.onend(state);
      },
    }, decide);
    const result = await starts(deviceId, WebSocket).remote('VNC')(display, held);
    if (!result.ok) return result;
    if (await decided) {
      release();
      return { ok: true, value: { ...result.value, tunnel: { ...result.value.tunnel, screen } } };
    }
    result.value.tunnel.close();
    await api.endSession(result.value.sessionId);
    return undefined;
  }

  return (deviceId) => {
    const usual = starts(deviceId);
    const remote = (protocol: Parameters<DeviceStarts['remote']>[0], viewOnly = false): RemoteStart => {
      const draw = usual.remote(protocol, viewOnly);
      if (protocol !== 'VNC' || viewOnly) return draw;
      return async (display, events, mac) => {
        if (mac !== true || drawn.has(deviceId)) return draw(display, events);
        const shown = await onScreen(deviceId, display, events);
        if (shown !== undefined) return shown;
        return draw(display, {
          ...events,
          onchange: (state) => {
            // Only a session that opens shows that the picture was the reason, not the device or the network.
            if (state.opened) drawn.add(deviceId);
            events.onchange(state);
          },
        });
      };
    };
    return { ...usual, remote };
  };
}
