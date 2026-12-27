// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { expect, it, onTestFinished, vi } from 'vitest';
import TouchText from './TouchText.svelte';

function setup() {
  const target = document.createElement('div');
  const sendKeyEvent = vi.fn();
  const view = mount(TouchText, { target, props: { client: { sendKeyEvent } } });
  onTestFinished(() => unmount(view));
  const field = target.querySelector('input');
  if (field === null) throw new Error('The remote text field is missing');
  return { field, sendKeyEvent };
}

const options = { bubbles: true, cancelable: true };

it('sends each committed Unicode character once, never its composition updates', () => {
  const { field, sendKeyEvent } = setup();
  field.value = 'e';
  field.dispatchEvent(new InputEvent('input', { bubbles: true, isComposing: true }));
  expect(sendKeyEvent).not.toHaveBeenCalled();
  field.value = 'é你😀';
  field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertFromComposition' }));
  expect(field.value).toBe('');
  expect(sendKeyEvent.mock.calls).toEqual([
    [1, 0xe9], [0, 0xe9], [1, 0x01004f60], [0, 0x01004f60], [1, 0x0101f600], [0, 0x0101f600],
  ]);
});

it.each([
  { key: 'Backspace', inputType: 'deleteContentBackward', code: 0xff08 },
  { key: 'Enter', inputType: 'insertLineBreak', code: 0xff0d },
])('leaves $key to the IME during composition and forwards it otherwise', ({ key, inputType, code }) => {
  const { field, sendKeyEvent } = setup();
  field.value = 'ni';
  expect(field.dispatchEvent(new KeyboardEvent('keydown', { ...options, key, isComposing: true }))).toBe(true);
  const composing = new InputEvent('beforeinput', { ...options, inputType, isComposing: true });
  expect(field.dispatchEvent(composing)).toBe(true);
  expect(field.value).toBe('ni');
  expect(sendKeyEvent).not.toHaveBeenCalled();

  field.value = '';
  // A hardware keyboard sends keydown. A software keyboard can send beforeinput alone.
  expect(field.dispatchEvent(new KeyboardEvent('keydown', { ...options, key }))).toBe(false);
  expect(sendKeyEvent.mock.calls).toEqual([[1, code], [0, code]]);
  sendKeyEvent.mockClear();
  expect(field.dispatchEvent(new InputEvent('beforeinput', { ...options, inputType }))).toBe(false);
  expect(sendKeyEvent.mock.calls).toEqual([[1, code], [0, code]]);
});

it('blocks paste and drop even during composition', () => {
  const { field, sendKeyEvent } = setup();
  for (const inputType of ['insertFromPaste', 'insertFromDrop']) {
    for (const isComposing of [false, true]) {
      const event = new InputEvent('beforeinput', { ...options, inputType, isComposing, data: 'clipboard' });
      expect(field.dispatchEvent(event)).toBe(false);
    }
  }
  expect(sendKeyEvent).not.toHaveBeenCalled();
});
