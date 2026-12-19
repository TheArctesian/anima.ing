import { expect, it } from 'vitest';
import { physicalKeysym, type PhysicalKey } from './keys';

const key = (code: string, shiftKey = false, capsLock = false): PhysicalKey => ({
  code,
  shiftKey,
  getModifierState: (name: string) => name === 'CapsLock' && capsLock,
});

it.each([
  ['KeyA', false, false, 0x61],
  ['KeyA', true, false, 0x41],
  ['KeyZ', false, true, 0x5a],
  ['KeyZ', true, true, 0x7a],
  ['Digit0', false, false, 0x30],
  ['Digit7', true, false, 0x37],
  ['Minus', false, false, 0x2d],
  ['Backslash', false, false, 0x5c],
  ['Space', false, false, 0x20],
  ['Enter', false, false, 0xff0d],
  ['Backspace', false, false, 0xff08],
  ['ArrowLeft', false, false, 0xff51],
  ['Escape', false, false, 0xff1b],
])('the physical key %s (Shift %s, Caps Lock %s) is keysym %i', (code, shift, caps, keysym) => {
  expect(physicalKeysym(key(code, shift, caps))).toBe(keysym);
});

it.each(['Lang1', 'Convert', 'F13', 'Numpad5', 'IntlRo', ''])('the key %s has no keysym and stays with the input method', (code) => {
  expect(physicalKeysym(key(code))).toBeUndefined();
});
