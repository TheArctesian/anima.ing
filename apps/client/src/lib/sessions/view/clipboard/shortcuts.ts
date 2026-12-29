/** The modifiers by X11 keysym. Meta is Option on a Mac (DEF-018), and Command goes to a Mac as Super (RA-065). */
const MODIFIERS: ReadonlyMap<number, 'control' | 'shift' | 'super' | 'other'> = new Map([
  [0xffe3, 'control'],
  [0xffe4, 'control'],
  [0xffe1, 'shift'],
  [0xffe2, 'shift'],
  [0xffeb, 'super'],
  [0xffec, 'super'],
  [0xffe9, 'other'],
  [0xffea, 'other'],
  [0xfe03, 'other'],
  [0xffe7, 'other'],
  [0xffe8, 'other'],
]);

/** C and X, small and capital (Caps Lock). */
const COPY_OR_CUT: ReadonlySet<number> = new Set([0x63, 0x43, 0x78, 0x58]);
const INSERT = 0xff63;
const DELETE = 0xffff;

/**
 * Whether `keysym`, sent to the device with the keys of `held` down, is a copy or a cut shortcut: Ctrl+C, Ctrl+X,
 * Ctrl+Insert or Shift+Delete, with no other modifier; Command+C or Command+X for a Mac over VNC (`macVnc`), where
 * Ctrl+C does not copy. `held` holds the keys that went to the device, so the rule follows what the device gets.
 */
export function isCopyShortcut(keysym: number, held: ReadonlySet<number>, macVnc: boolean): boolean {
  const modifiers = new Set([...held].flatMap((key) => MODIFIERS.get(key) ?? []));
  const only = (modifier: 'control' | 'shift' | 'super') => modifiers.size === 1 && modifiers.has(modifier);
  if (macVnc) return COPY_OR_CUT.has(keysym) && only('super');
  if (COPY_OR_CUT.has(keysym) || keysym === INSERT) return only('control');
  return keysym === DELETE && only('shift');
}
