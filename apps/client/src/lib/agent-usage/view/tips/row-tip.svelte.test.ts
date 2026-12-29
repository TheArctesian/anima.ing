// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { RowTip } from './row-tip.svelte';

const at = (key: string) => ({ key, anchor: document.createElement('tr') });

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

it('AU-14: the pointer over a line shows its tip, and the tip stays a moment so the pointer can cross to it', () => {
  const tip = new RowTip(100);
  tip.hovered(at('a'));
  expect(tip.shown?.key).toBe('a');
  tip.unhovered('a');
  expect(tip.shown?.key).toBe('a');
  tip.hovered(at('a'));
  vi.advanceTimersByTime(200);
  expect(tip.shown?.key).toBe('a');
  tip.unhovered('a');
  vi.advanceTimersByTime(200);
  expect(tip.shown).toBeNull();
});

it('AU-14: keyboard focus in a line shows its tip until the focus leaves it', () => {
  const tip = new RowTip();
  tip.focused(at('b'));
  expect(tip.shown?.key).toBe('b');
  tip.unfocused('b');
  expect(tip.shown).toBeNull();
});

it('AU-14: a tap pins the tip, a second tap closes it, and a dismissed tip stays closed until the next hover', () => {
  const tip = new RowTip();
  tip.toggle(at('c'));
  expect(tip.shown?.key).toBe('c');
  tip.toggle(at('c'));
  expect(tip.shown).toBeNull();
  tip.toggle(at('c'));
  tip.dismiss();
  expect(tip.shown).toBeNull();
  tip.hovered(at('d'));
  expect(tip.shown?.key).toBe('d');
});

it('AU-14: scrolling a different row under a stationary pointer keeps the keyboard row visible', () => {
  const tip = new RowTip();
  tip.hovered(at('mouse'));
  tip.focused(at('keyboard'));
  expect(tip.shown?.key).toBe('keyboard');
  tip.hovered(at('scrolled'));
  expect(tip.shown?.key).toBe('keyboard');
  tip.unfocused('keyboard');
  expect(tip.shown?.key).toBe('scrolled');
});

it('AIS-027: Escape keeps a tip closed across stationary re-entry until a real mouse movement', () => {
  const tip = new RowTip();
  const first = at('first');
  const table = document.createElement('table');
  const stop = tip.listen(table);
  const pointer = { type: 'pointerenter', pointerType: 'mouse', clientX: 18, clientY: 200 };
  tip.point(first, pointer);
  expect(tip.shown).toBe(first);
  const escape = new KeyboardEvent('keydown', { key: 'Escape', cancelable: true });
  table.dispatchEvent(escape);
  expect(escape.defaultPrevented).toBe(true);
  tip.unhovered(first.key);
  tip.point(at('second'), pointer);
  tip.point(first, { ...pointer, type: 'pointermove' });
  tip.point(first, { ...pointer, pointerType: 'touch', clientX: 33 });
  expect(tip.shown).toBeNull();
  tip.point(first, { ...pointer, type: 'pointermove', clientX: 23 });
  expect(tip.shown).toBe(first);
  stop();
});
