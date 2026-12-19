/** The `keyCode` of a key-down that an input method holds; Guacamole.Keyboard 1.5.5 drops each such key-down. */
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

export type PhysicalKey = Pick<KeyboardEvent, 'code' | 'shiftKey' | 'getModifierState'>;

/**
 * The keysym of the physical key of `event`, for a key-down that an input method holds: a letter (in capitals with
 * Shift or Caps Lock, not both), a digit, a sign of the main block, or one of the keys of `NAMED`. Each other key has
 * none, so it stays with the input method.
 */
export function physicalKeysym(event: PhysicalKey): number | undefined {
  const letter = LETTER.exec(event.code)?.[1];
  if (letter !== undefined) {
    const capital = event.shiftKey !== event.getModifierState('CapsLock');
    return (capital ? letter : letter.toLowerCase()).charCodeAt(0);
  }
  const digit = DIGIT.exec(event.code)?.[1] ?? SIGNS[event.code];
  return digit === undefined ? NAMED[event.code] : digit.charCodeAt(0);
}
