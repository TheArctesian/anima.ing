/**
 * The `keyCode` of a key-down that an input method holds; Guacamole.Keyboard 1.5.5 drops each such key-down. A
 * browser can also give it to a dead key and to the letter after it (TRL-029).
 */
export const HELD_BY_INPUT_METHOD = 229;

/** The keys that are the same on each layout, by `KeyboardEvent.code`, as X11 keysyms. */
const NAMED: Readonly<Record<string, number>> = {
  Space: 0x20,
  Enter: 0xff0d,
  NumpadEnter: 0xff8d,
  Backspace: 0xff08,
  Tab: 0xff09,
  Escape: 0xff1b,
  Delete: 0xffff,
  Insert: 0xff63,
  Home: 0xff50,
  End: 0xff57,
  PageUp: 0xff55,
  PageDown: 0xff56,
  ArrowLeft: 0xff51,
  ArrowUp: 0xff52,
  ArrowRight: 0xff53,
  ArrowDown: 0xff54,
};

/** The keys of the main block with a sign, as the sign of a US layout without Shift; the device's layout decides the rest. */
const SIGNS: Readonly<Record<string, string>> = {
  Minus: '-',
  Equal: '=',
  BracketLeft: '[',
  BracketRight: ']',
  Backslash: '\\',
  Semicolon: ';',
  Quote: "'",
  Comma: ',',
  Period: '.',
  Slash: '/',
  Backquote: '`',
};

const LETTER = /^Key([A-Z])$/;
const DIGIT = /^Digit([0-9])$/;

type PhysicalKey = Pick<KeyboardEvent, 'code' | 'shiftKey' | 'getModifierState'>;

/**
 * The keysym of the physical key of `event`, for a key-down that an input method holds: a letter (in capitals with
 * Shift or Caps Lock, not both), a digit, a sign of the main block, or one of the keys of `NAMED`. Each other key has
 * none, so it stays with the input method.
 */
function physicalKeysym(event: PhysicalKey): number | undefined {
  const letter = LETTER.exec(event.code)?.[1];
  if (letter !== undefined) {
    const capital = event.shiftKey !== event.getModifierState('CapsLock');
    return (capital ? letter : letter.toLowerCase()).charCodeAt(0);
  }
  const digit = DIGIT.exec(event.code)?.[1] ?? SIGNS[event.code];
  return digit === undefined ? NAMED[event.code] : digit.charCodeAt(0);
}

/** The `key` of a dead key: an accent that types nothing and waits for the next key. */
const DEAD = 'Dead';

/** The keys that can go down between a dead key and its letter, for an accent on a capital or an Option accent. */
const MODIFIERS: ReadonlySet<string> = new Set(['Shift', 'Control', 'Alt', 'AltGraph', 'Meta', 'CapsLock']);

/** Unicode keysyms start here (X11 `keysymdef.h`); Latin-1 keysyms are the code point itself. */
const UNICODE_KEYSYMS = 0x0100_0000;

/** The keysym of `key` if it is one printable character. */
function characterKeysym(key: string): number | undefined {
  const [character, ...more] = key;
  const codepoint = character?.codePointAt(0);
  if (codepoint === undefined || more.length > 0 || codepoint < 0x20 || (codepoint >= 0x7f && codepoint < 0xa0)) return undefined;
  return codepoint < 0x100 ? codepoint : UNICODE_KEYSYMS + codepoint;
}

export type HeldKey = PhysicalKey & Pick<KeyboardEvent, 'key'>;

/** Whether a dead key still waits for its letter after the key-down `event` (`waiting`: it waited before). */
export function waitsForLetter(waiting: boolean, event: Pick<KeyboardEvent, 'key'>): boolean {
  return event.key === DEAD || (waiting && MODIFIERS.has(event.key));
}

/**
 * The keysym to send for a key-down that an input method holds (TRL-029). A dead key sends none. Directly after a dead
 * key (`afterDead`), a key that is one character is the letter that the dead key composed, so it goes as that
 * character. Each other key goes as its physical key (TRL-016), so the input method of the device composes it.
 */
export function heldKeysym(event: HeldKey, afterDead: boolean): number | undefined {
  if (event.key === DEAD) return undefined;
  return (afterDead ? characterKeysym(event.key) : undefined) ?? physicalKeysym(event);
}
