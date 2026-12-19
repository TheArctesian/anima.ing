import type { SessionDisplay } from '../../api';
import type { GuacamoleState, SessionTunnel } from '../../tunnel/guacamole/tunnel';
import { restoreDisplay } from '../remote/reconnect/state.svelte';
import type { SessionConnection } from '../session.svelte';
import type { WindowClaims } from '../windows/claims';
import { autoReconnect } from './auto.svelte';
import type { Tries } from './series';

/** The end of an opening that showed no picture, which a new opening replaces (TRL-006). */
const NO_PICTURE_STOPPED = 'No picture came. Reconnecting.';
/** The end of a session that a newer window or tab of the client opened; Reconnect takes it back (RA-060). */
const ELSEWHERE = 'Open in another window.';

export interface StartParts {
  /** The display of the next start, from the size of the pane now. */
  readonly display: () => SessionDisplay;
  readonly visible: () => boolean;
  readonly phone: boolean;
  /** A VNC tab selects again the monitor it showed after each new tunnel. */
  readonly vnc: boolean;
  /** Whether the device is this computer (TRL-008); absent where the shell cannot tell. */
  readonly ownScreen?: (() => Promise<boolean>) | undefined;
  /** The session as each window names it, for one window for each session (RA-060); none for a view-only tab. */
  readonly claim?: { readonly claims: WindowClaims; readonly session: string } | undefined;
}

/** When the connection of one remote tab starts: first, after an end, by itself after a drop, and again with no picture. */
export interface RemoteStarts {
  readonly tries: Tries;
  /** The device is this computer: nothing connects until `agree` (TRL-008). */
  readonly asking: boolean;
  /** The first start, when the pane is measured. */
  begin(): void;
  /** "Connect anyway" on this computer's own screen. */
  agree(): void;
  /** A new attempt with a new ticket after an end (RA-007), also each try of RA-054. */
  connect(): void;
  /** Ends an opening that showed no picture and starts a new one (TRL-006). */
  restart(): void;
}

export function remoteStarts(connection: SessionConnection<SessionTunnel, GuacamoleState>, parts: StartParts): RemoteStarts {
  const held = parts.claim?.claims.hold(parts.claim.session, () => {
    connection.release(ELSEWHERE);
  });
  $effect(() => () => held?.release());
  const connect = () => {
    held?.claim();
    void connection.connect(parts.display());
  };
  const tries = autoReconnect(connection, { phone: parts.phone, visible: parts.visible, reconnect: connect });
  if (parts.vnc) restoreDisplay(connection);
  let asking = $state(false);
  return {
    get tries() {
      return tries.current;
    },
    get asking() {
      return asking;
    },
    begin: () => {
      if (parts.ownScreen === undefined) connect();
      else
        void parts.ownScreen().then((own) => {
          if (own) asking = true;
          else connect();
        });
    },
    agree: () => {
      asking = false;
      connect();
    },
    connect,
    restart: () => {
      connection.restart(NO_PICTURE_STOPPED, parts.display());
    },
  };
}
