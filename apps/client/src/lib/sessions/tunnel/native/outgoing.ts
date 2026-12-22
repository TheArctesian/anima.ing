import type { ScreenMessage } from '$lib/desktop/remote-display/remote-display';
import Guacamole from '../vendor/guacamole.js';

/** Answers to pictures and streams that the page made itself, and the pointer, which the native screen sends. */
const KEPT: ReadonlySet<string> = new Set(['sync', 'ack', 'mouse']);

function decoded(parts: readonly string[]): string {
  const bytes = parts.flatMap((part) => Array.from(atob(part), (char) => char.charCodeAt(0)));
  return new TextDecoder().decode(new Uint8Array(bytes));
}

/**
 * Turns what the Guacamole client sends into messages of the native screen: a key and a paste go into the device's own
 * stream, and the rest is for the hub as it is.
 */
export function outgoing(deliver: (message: ScreenMessage) => void): (text: string) => void {
  /** The clipboard streams that are open, by their index. */
  const pastes = new Map<string, string[]>();
  const parser = new Guacamole.Parser();
  let current = '';
  parser.oninstruction = (opcode: string, args: string[]) => {
    const [first = '', second = ''] = args;
    const paste = pastes.get(first);
    if (KEPT.has(opcode)) return;
    if (opcode === 'key') deliver({ kind: 'key', keysym: Number(first), pressed: second === '1' });
    else if (opcode === 'clipboard') pastes.set(first, []);
    else if (opcode === 'blob' && paste !== undefined) paste.push(second);
    else if (opcode === 'end' && paste !== undefined) {
      pastes.delete(first);
      deliver({ kind: 'paste', text: decoded(paste) });
    } else deliver({ kind: 'text', text: current });
  };
  // The tunnel sends one instruction in each message.
  return (text) => {
    current = text;
    parser.receive(text);
  };
}
