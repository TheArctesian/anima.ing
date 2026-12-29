// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Turn } from '../record';
import Exchange from './Exchange.svelte';

const turn: Turn = { id: 'one', model: 'local', prompt: 'Hello', answer: 'Hi.' };
const animate = vi.fn(() => ({ cancel: () => undefined }) as unknown as Animation);
let app: ReturnType<typeof mount>;

beforeEach(() => {
  window.matchMedia = (query: string) => ({ matches: false, media: query, addEventListener: () => undefined, removeEventListener: () => undefined }) as unknown as MediaQueryList;
  Element.prototype.animate = animate;
  animate.mockClear();
});
afterEach(async () => {
  await unmount(app);
  document.body.replaceChildren();
});

function render(streaming: boolean, waiting = ''): { streaming: boolean; waiting: string } {
  const props = $state({ turn, streaming, waiting });
  app = mount(Exchange, { target: document.body, props });
  flushSync();
  return props;
}

const controls = (): (string | null)[] => [...document.querySelectorAll('button')].map((each) => each.getAttribute('aria-label'));

/** What a screen reader gets from the status line. */
function announced(): string {
  const line = document.querySelector('[role="status"]')?.cloneNode(true) as HTMLElement;
  for (const hidden of line.querySelectorAll('[aria-hidden="true"]')) hidden.remove();
  return line.textContent;
}

it('offers the controls of a reply only when it is complete, and fades them in', () => {
  const props = render(true, 'Generating reply…');
  expect(controls()).toEqual([]);
  animate.mockClear();
  props.streaming = false;
  flushSync();
  expect(controls()).toEqual(['Copy message', 'Copy reply']);
  expect(document.body.textContent).not.toContain('Generating');
  expect(animate).toHaveBeenCalled();
});

it('shows the facts of a saved reply without a fade', () => {
  render(false);
  expect(controls()).toEqual(['Copy message', 'Copy reply']);
  expect(animate).not.toHaveBeenCalled();
});

it('announces each step once, and shines the new words', () => {
  const props = render(true, 'Asking Claude Opus…');
  expect(announced()).toBe('Asking Claude Opus…');
  animate.mockClear();
  props.waiting = 'Generating reply…';
  flushSync();
  expect(announced()).toBe('Generating reply…');
  expect(document.querySelector('[data-band]')?.textContent).toBe('Generating reply…');
  expect(animate).toHaveBeenCalledTimes(2);
});
