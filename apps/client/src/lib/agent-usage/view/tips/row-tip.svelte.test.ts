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
