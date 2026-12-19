import { HELD_BY_INPUT_METHOD, physicalKeysym } from '../input-method/keys';
import Guacamole from '../vendor/guacamole.js';
import type { SessionTunnel } from './tunnel';

type Client = SessionTunnel['client'];

/** `down` returns true to let the browser handle the key. */
export interface KeyRoute {
  down(keysym: number): boolean;
  up(keysym: number): void;
}

/** Guacamole 1.5.5 cannot remove its listeners, so one keyboard on `pane`, never the document, serves its whole life (D-8). */
export interface PaneKeyboard {
  bind(route: KeyRoute): void;
  /** Release every key still held (through the bound route, so the remote has no stuck key), then stop listening. */
  unbind(): void;
}

/**
 * With an input method on (Japanese, Chinese, Korean), each key-down has `keyCode` 229 and Guacamole drops it, so no
 * key would reach the device. The pane sends the physical key of such a key-down itself, and its release.
 */
function heldByInputMethod(pane: HTMLElement, route: () => KeyRoute | undefined) {
  const held = new Map<string, number>();
  pane.addEventListener('keydown', (event) => {
    const target = route();
    if (target === undefined || event.keyCode !== HELD_BY_INPUT_METHOD) return;
    const keysym = held.get(event.code) ?? physicalKeysym(event);
    if (keysym === undefined) return;
    held.set(event.code, keysym);
    if (!target.down(keysym)) event.preventDefault();
  });
  pane.addEventListener('keyup', (event) => {
    const keysym = held.get(event.code);
    if (keysym === undefined) return;
    held.delete(event.code);
    route()?.up(keysym);
  });
  return {
    releaseAll: () => {
      for (const keysym of held.values()) route()?.up(keysym);
      held.clear();
    },
  };
}

export function paneKeyboard(pane: HTMLElement): PaneKeyboard {
  const keyboard = new Guacamole.Keyboard(pane);
  let bound: KeyRoute | undefined;
  const inputMethod = heldByInputMethod(pane, () => bound);
  return {
    bind: (route) => {
      bound = route;
      keyboard.onkeydown = (keysym) => route.down(keysym);
      keyboard.onkeyup = (keysym) => {
        route.up(keysym);
      };
    },
    unbind: () => {
      inputMethod.releaseAll();
      bound = undefined;
      // `reset` also stops the key-repeat timer, which would otherwise call the handlers after they are null.
      if (keyboard.onkeyup !== null) keyboard.reset();
      // `reset` releases the keys but keeps its record of the modifiers, so the next key would not press again a modifier
      // that is still down. A new record makes the next key send the state of the modifiers again (RA-061).
      keyboard.modifiers = new Guacamole.Keyboard.ModifierState();
      keyboard.onkeydown = null;
      keyboard.onkeyup = null;
    },
  };
}

const MOUSE_EVENTS: readonly Guacamole.Mouse.EventType[] = ['mousedown', 'mouseup', 'mousemove'];

/** The wheel arrives as presses of the `up` and `down` buttons, which scroll guacd's scroll-back (RA-003). */
export function forwardPointer(client: Client, directTouch = true): () => void {
  const element = client.getDisplay().getElement();
  const pointers: (Guacamole.Mouse | Guacamole.Mouse.Touchscreen)[] = [new Guacamole.Mouse(element)];
  if (directTouch) pointers.push(new Guacamole.Mouse.Touchscreen(element));
  const send = (event: Guacamole.Mouse.Event) => {
    client.sendMouseState(event.state, true);
  };
  for (const pointer of pointers) pointer.onEach(MOUSE_EVENTS, send);
  return () => {
    for (const pointer of pointers) pointer.offEach(MOUSE_EVENTS, send);
  };
}

/** `MouseEvent.button` of the Back and the Forward button of a mouse; Guacamole.Mouse 1.5.5 knows buttons 0 to 2 only. */
const SIDE_BUTTONS: ReadonlySet<number> = new Set([3, 4]);
const SIDE_BUTTON_EVENTS = ['mousedown', 'mouseup', 'auxclick'] as const;

/**
 * The Back and the Forward button do nothing over `pane`: the browser or the web view would go back a page and end the
 * session. Sending them to the device is RA-071, not built.
 */
export function keepSideButtons(pane: HTMLElement): () => void {
  const block = (event: MouseEvent) => {
    if (SIDE_BUTTONS.has(event.button)) event.preventDefault();
  };
  for (const type of SIDE_BUTTON_EVENTS) pane.addEventListener(type, block);
  return () => {
    for (const type of SIDE_BUTTON_EVENTS) pane.removeEventListener(type, block);
  };
}

/** Clipboard text longer than this (UTF-16 units) from the gateway is dropped whole, not cut. */
export const CLIPBOARD_LIMIT = 1_048_576;

const PLAIN_TEXT = 'text/plain';

/** One stream is read at a time, so a gateway cannot make the client hold many buffers; nothing here logs or keeps the text (D-9). */
export function receiveClipboard(client: Client, deliver: (text: string) => void): void {
  let dropOpen: (() => void) | undefined;
  client.onclipboard = (stream, mimetype) => {
    if (mimetype.split(';')[0]?.trim().toLowerCase() !== PLAIN_TEXT) return;
    dropOpen?.();
    const reader = new Guacamole.StringReader(stream);
    let text: string | undefined = '';
    dropOpen = () => {
      text = undefined;
    };
    reader.ontext = (part) => {
      if (text === undefined) return;
      text = text.length + part.length > CLIPBOARD_LIMIT ? undefined : text + part;
    };
    reader.onend = () => {
      if (text !== undefined) deliver(text);
      text = undefined;
    };
  };
}

export function sendClipboard(client: Client, text: string): void {
  const writer = new Guacamole.StringWriter(client.createClipboardStream(PLAIN_TEXT));
  writer.sendText(text);
  writer.sendEnd();
}
