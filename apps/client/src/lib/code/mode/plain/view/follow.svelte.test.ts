// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { Follow } from './follow.svelte';

let resized: () => void;
let lane: HTMLElement;
let size: { scrollHeight: number; clientHeight: number };

beforeEach(() => {
  vi.stubGlobal('ResizeObserver', class {
    constructor(callback: () => void) { resized = callback; }
    observe(): void { /* The test says when a size changed. */ }
    disconnect(): void { /* Nothing runs. */ }
  });
  size = { scrollHeight: 2000, clientHeight: 500 };
  lane = document.createElement('div');
  Object.defineProperties(lane, { scrollHeight: { get: () => size.scrollHeight }, clientHeight: { get: () => size.clientHeight } });
});

afterEach(() => { vi.unstubAllGlobals(); });

/** A reader at the very top of a long thread. */
function atTop(): Follow {
  const follow = new Follow(() => false);
  follow.attach(lane);
  lane.scrollTop = 0;
  follow.scrolled();
  expect(follow.following).toBe(false);
  return follow;
}

it('is at the end again when the thread becomes too short to scroll', () => {
  const follow = atTop();
  size.scrollHeight = 500;
  resized();
  expect(follow.following).toBe(true);
});

it('keeps the place of the reader while the thread is hidden', () => {
  const follow = atTop();
  size = { scrollHeight: 0, clientHeight: 0 };
  resized();
  size = { scrollHeight: 2000, clientHeight: 500 };
  resized();
  expect(follow.following).toBe(false);
  expect(lane.scrollTop).toBe(0);
});
