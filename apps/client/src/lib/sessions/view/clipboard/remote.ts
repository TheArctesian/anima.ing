import type { SessionTunnel } from '../../tunnel/guacamole/tunnel';
import { pasteText } from '../guacamole/input';
import type { ClipboardRules } from './clipboard';

type Client = SessionTunnel['client'];

/** Fixed texts of the clipboard notices; never the clipboard's content (LOG-007). */
const COPY_FAILED = 'Could not copy to your clipboard.';
const PASTE_FAILED = 'Could not read your clipboard. Allow access, or use Paste in the Keys menu.';
const PASTE_REFUSED = 'Paste to the device is off. Nothing sent.';

export interface ClipboardParts {
  /** The client of the ready tunnel that takes input; none in a view-only tab. */
  readonly client: () => Client | undefined;
  readonly rules: () => ClipboardRules;
  /** The keys that are down now, and whether the device pastes with Command+V (a Mac over VNC). */
  readonly keys: () => { readonly held: ReadonlySet<number>; readonly macVnc: boolean };
  readonly notify: (text: string) => void;
  /** Gives the keyboard back to the pane after the Keys menu. */
  readonly refocus: () => void;
}

/** The clipboard between the system and the device of one remote tab (RA-005, RA-033). */
export interface RemoteClipboard {
  /** Text the device copied, which the rules let the system clipboard take. */
  copied(text: string): void;
  /** The person's paste shortcut (Command+V, or Ctrl+V and the others the key filter leaves to the browser). */
  paste(event: ClipboardEvent): void;
  /** "Paste" in the Keys menu. */
  pasteFromSystem(): void;
}

export function remoteClipboard(parts: ClipboardParts): RemoteClipboard {
  const send = (client: Client, text: string) => {
    const { held, macVnc } = parts.keys();
    pasteText(client, text, held, macVnc);
  };
  return {
    copied: (text) => {
      navigator.clipboard.writeText(text).catch(() => {
        parts.notify(COPY_FAILED);
      });
    },
    paste: (event) => {
      const client = parts.client();
      if (client === undefined) return;
      event.preventDefault();
      if (!parts.rules().paste) parts.notify(PASTE_REFUSED);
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
          parts.notify(PASTE_FAILED);
        },
      );
    },
  };
}
