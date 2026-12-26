// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { glideToEnd } from './glide';

let lane: HTMLElement;
let height: number;
let next: FrameRequestCallback | undefined;
let now: number;

/** One screen of 500 px over `height` px of text, at the top. */
beforeEach(() => {
  height = 1200;
  now = 0;
  next = undefined;
  lane = document.createElement('div');
  Object.defineProperties(lane, { scrollHeight: { get: () => height }, clientHeight: { value: 500 } });
  document.body.append(lane);
  vi.stubGlobal('requestAnimationFrame', (call: FrameRequestCallback) => { next = call; return 1; });
  vi.stubGlobal('cancelAnimationFrame', () => { next = undefined; });
});

afterEach(() => {
  lane.remove();
  vi.unstubAllGlobals();
});

function frames(count: number): void {
  for (let at = 0; at < count; at++) {
    const call = next;
    next = undefined;
    call?.(now += 16);
  }
}

it('follows an end that grows, and says once that it arrived', () => {
  const onstop = vi.fn();
  glideToEnd(lane, onstop, { reduced: false });
  frames(8);
  expect(lane.scrollTop).toBeGreaterThan(0);
  expect(lane.scrollTop).toBeLessThan(700);
  height = 1500;
  frames(100);
  expect(lane.scrollTop).toBeGreaterThanOrEqual(1000);
  expect(onstop).toHaveBeenCalledTimes(1);
});

it.each([
  ['the wheel', () => lane.dispatchEvent(new Event('wheel'))],
  ['a touch', () => lane.dispatchEvent(new Event('touchstart'))],
  ['a scroll key', () => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'PageUp', bubbles: true }))],
  ['a scroll up', () => { lane.scrollTop -= 50; }],
])('stops where it is on %s', (_name, act) => {
  const onstop = vi.fn();
  glideToEnd(lane, onstop, { reduced: false });
  frames(8);
  act();
  const place = lane.scrollTop;
  frames(20);
  expect(lane.scrollTop).toBe(place);
  expect(onstop).toHaveBeenCalledTimes(1);
});

it('goes on while the person types in the composer', () => {
  const field = document.createElement('textarea');
  document.body.append(field);
  const onstop = vi.fn();
  glideToEnd(lane, onstop, { reduced: false });
  field.dispatchEvent(new KeyboardEvent('keydown', { key: ' ', bubbles: true }));
  field.remove();
  expect(onstop).not.toHaveBeenCalled();
});

it('MOT-041: jumps at once under reduced motion', () => {
  const onstop = vi.fn();
  glideToEnd(lane, onstop, { reduced: true });
  expect(lane.scrollTop).toBeGreaterThanOrEqual(700);
  expect(onstop).toHaveBeenCalledTimes(1);
});
