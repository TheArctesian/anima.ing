import { describe, expect, it } from 'vitest';
import { heldKeysym, waitsForLetter, type HeldKey } from './keys';

const key = (code: string, shiftKey = false, capsLock = false, name = 'Process'): HeldKey => ({
  code,
  key: name,
  shiftKey,
  getModifierState: (modifier: string) => modifier === 'CapsLock' && capsLock,
});

describe('TRL-016: a key that an input method holds goes as its physical key', () => {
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
    expect(heldKeysym(key(code, shift, caps), false)).toBe(keysym);
  });

  it.each(['Lang1', 'Convert', 'F13', 'Numpad5', 'IntlRo', ''])('the key %s has no keysym and stays with the input method', (code) => {
    expect(heldKeysym(key(code), false)).toBeUndefined();
  });

  it('a key that is one character but follows no dead key still goes as its physical key, for the input method of the device', () => {
    expect(heldKeysym(key('KeyG', false, false, 'ㅎ'), false)).toBe(0x67);
  });
});

describe('TRL-029: a dead key and the letter that it composes', () => {
  it('a dead key sends nothing, also directly after another dead key', () => {
    expect(heldKeysym(key('Equal', false, false, 'Dead'), false)).toBeUndefined();
    expect(heldKeysym(key('Equal', false, false, 'Dead'), true)).toBeUndefined();
  });

  it.each([
    ['é', 'KeyE', 0xe9],
    ['Á', 'KeyA', 0xc1],
    ['ł', 'KeyL', 0x0100_0142],
    ['ǘ', 'KeyU', 0x0100_01d8],
  ])('after a dead key, the letter %s goes as itself, not as its physical key', (letter, code, keysym) => {
    expect(heldKeysym(key(code, false, false, letter), true)).toBe(keysym);
  });

  it('after a dead key, a named key (Process, Enter) still goes as its physical key', () => {
    expect(heldKeysym(key('KeyK'), true)).toBe(0x6b);
    expect(heldKeysym(key('Enter', false, false, 'Enter'), true)).toBe(0xff0d);
  });

  it('a dead key waits for its letter through the modifiers, and the next other key ends the wait', () => {
    const after = (keys: string[]) => keys.reduce((waiting, name) => waitsForLetter(waiting, { key: name }), false);
    expect(after(['Dead'])).toBe(true);
    expect(after(['Dead', 'Shift', 'Alt', 'AltGraph'])).toBe(true);
    expect(after(['Dead', 'é'])).toBe(false);
    expect(after(['Dead', 'Enter'])).toBe(false);
    expect(after(['Shift'])).toBe(false);
  });
});
