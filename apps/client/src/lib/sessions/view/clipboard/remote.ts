import { receiveClipboard, type KeyRoute } from '../../tunnel/guacamole/input';
import type { SessionTunnel } from '../../tunnel/guacamole/tunnel';
import { pasteText, sendPasteKeys } from '../guacamole/input';
import type { ClipboardRules } from './clipboard';
import type { NoticeAction, SessionNotice } from '../pane/notice.svelte';
import { isCopyShortcut } from './shortcuts';

type Client = SessionTunnel['client'];

/** Fixed texts of the clipboard notices; never the clipboard's content (LOG-007). */
const COPY_FAILED = 'Could not copy to your clipboard';
const COPY_AGAIN = 'Copy';
const PASTE_FAILED = { title: 'Could not read your clipboard', line: 'Allow access, or use Paste in the Keys menu.' };
const PASTE_REFUSED = { title: 'Paste to the device is off', line: 'Nothing sent.' };

export interface ClipboardParts {
  /** The client of the ready tunnel that takes input; none in a view-only tab. */
  readonly client: () => Client | undefined;
  readonly rules: () => ClipboardRules;
  /** The keys that are down now, and whether the device pastes with Command+V (a Mac over VNC). */
  readonly keys: () => { readonly held: ReadonlySet<number>; readonly macVnc: boolean };
  readonly notice: Pick<SessionNotice, 'show' | 'retract'>;
  /** Gives the keyboard back to the pane after the Keys menu or a notice. */
  readonly refocus: () => void;
}

/** The clipboard between the system and the device of one remote tab (RA-005, RA-033). */
export interface RemoteClipboard {
  /**
   * Writes the text that the device of `client` copies to the system clipboard while `accepts` says so. The function
   * that it returns stops, and forgets what that device copied.
   */
  follow(client: Client, accepts: () => boolean): () => void;
  /** The person's paste shortcut (Command+V, or Ctrl+V and the others the key filter leaves to the browser). */
  paste(event: ClipboardEvent): void;
  /** "Paste" in the Keys menu. */
  pasteFromSystem(): void;
  /** `route` to `client`; a copy or cut shortcut that it sends makes the device the owner of the clipboard (TRL-031). */
  watchKeys(client: Client, route: KeyRoute): KeyRoute;
  /** The pane lost the keyboard: the person can copy on this computer, so the system clipboard is the owner again. */
  left(): void;
}

/** A copy of the device; only in memory, never logged (LOG-007). */
interface DeviceCopy {
  readonly client: Client;
  readonly text: string;
}

/** The system clipboard of Windows can give back CR LF for each LF that it took. */
function sameText(left: string, right: string): boolean {
  return left.replaceAll('\r\n', '\n') === right.replaceAll('\r\n', '\n');
}

/** The copy that the system clipboard refused, which the Copy of its notice writes again in a click (TRL-039). */
function refusedCopy(parts: Pick<ClipboardParts, 'notice' | 'refocus'>, written: (made: DeviceCopy) => void) {
  let refused: { readonly copy: DeviceCopy; readonly action: NoticeAction } | undefined;
  const forget = () => {
    if (refused !== undefined) parts.notice.retract(refused.action);
    refused = undefined;
  };
  /** Runs in the click of Copy, which WebKit takes as a gesture that may write the clipboard. */
  const copyAgain = (made: DeviceCopy) => {
    if (refused?.copy !== made) return;
    navigator.clipboard.writeText(made.text).then(
      () => {
        if (refused?.copy !== made) return;
        forget();
        written(made);
        parts.refocus();
      },
      () => {
        if (refused?.copy === made) parts.notice.show({ title: COPY_FAILED, action: refused.action });
      },
    );
  };
  return {
    keep: (made: DeviceCopy) => {
      const action: NoticeAction = { label: COPY_AGAIN, run: () => { copyAgain(made); } };
      refused = { copy: made, action };
      parts.notice.show({ title: COPY_FAILED, action });
    },
    forget,
    /** Forgets the kept copy if the device of `client` made it. */
    forgetFrom: (client: Client) => {
      if (refused?.copy.client === client) forget();
    },
  };
}

/** The copies of the device for the system clipboard: the last one that it took (TRL-017), and one that it refused. */
function deviceCopies(parts: Pick<ClipboardParts, 'notice' | 'refocus'>) {
  let copy: DeviceCopy | undefined;
  const refused = refusedCopy(parts, (made) => {
    copy = made;
  });
  return {
    write: (client: Client, text: string) => {
      refused.forget();
      const made: DeviceCopy = { client, text };
      copy = made;
      // WebKit can refuse a write that no click or key started; a newer copy makes this one old.
      navigator.clipboard.writeText(text).catch(() => {
        if (copy !== made) return;
        copy = undefined;
        refused.keep(made);
      });
    },
    /** Whether the system clipboard holds the last copy of the device of `client`, and it is `text`. */
    holds: (client: Client, text: string) => copy?.client === client && sameText(copy.text, text),
    forget: (client: Client) => {
      if (copy?.client === client) copy = undefined;
      refused.forgetFrom(client);
    },
  };
}

/** `route`, which calls `copied` after it sends a copy or cut shortcut to the device (TRL-031). */
function watchedRoute(route: KeyRoute, keys: ClipboardParts['keys'], copied: () => void): KeyRoute {
  return {
    down: (keysym) => {
      const toBrowser = route.down(keysym);
      const { held, macVnc } = keys();
      if (!toBrowser && isCopyShortcut(keysym, held, macVnc)) copied();
      return toBrowser;
    },
    up: (keysym) => {
      route.up(keysym);
    },
  };
}

export function remoteClipboard(parts: ClipboardParts): RemoteClipboard {
  const copies = deviceCopies(parts);
  /** The client whose device took the clipboard with a copy or cut shortcut, until the pane loses the keyboard. */
  let owner: Client | undefined;
  /**
   * While the device owns the clipboard, or the text to paste is the device's last copy, only the paste keys go: the
   * device pastes its own clipboard, which can hold more than the text (formatting, a picture, files). Else the text
   * goes first.
   */
  const send = (client: Client, text: string) => {
    const { held, macVnc } = parts.keys();
    if (owner === client || copies.holds(client, text)) sendPasteKeys(client, held, macVnc);
    else pasteText(client, text, held, macVnc);
  };
  return {
    follow: (client, accepts) => {
      receiveClipboard(client, (text) => {
        if (accepts()) copies.write(client, text);
      });
      return () => {
        client.onclipboard = null;
        copies.forget(client);
        if (owner === client) owner = undefined;
      };
    },
    paste: (event) => {
      const client = parts.client();
      if (client === undefined) return;
      event.preventDefault();
      if (!parts.rules().paste) parts.notice.show(PASTE_REFUSED);
      else send(client, event.clipboardData?.getData('text/plain') ?? '');
    },
    pasteFromSystem: () => {
      const target = parts.client();
      if (target === undefined || !parts.rules().paste) return;
      navigator.clipboard.readText().then(
        (text) => {
          if (target === parts.client() && parts.rules().paste) send(target, text);
          parts.refocus();
        },
        () => {
          parts.notice.show(PASTE_FAILED);
        },
      );
    },
    watchKeys: (client, route) =>
      watchedRoute(route, parts.keys, () => {
        owner = client;
      }),
    left: () => {
      owner = undefined;
    },
  };
}
