// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import EarlierTurns from './EarlierTurns.svelte';

const HEIGHT = 500;
let app: ReturnType<typeof mount> | undefined;
let list: HTMLElement;

beforeEach(() => {
  installAnimations();
  vi.spyOn(HTMLElement.prototype, 'getClientRects').mockReturnValue([{}] as unknown as DOMRectList);
  vi.stubGlobal('requestAnimationFrame', (run: () => void) => setTimeout(run, 0));
  vi.stubGlobal('cancelAnimationFrame', (id: number) => { clearTimeout(id); });
  list = document.createElement('div');
  list.style.overflowY = 'auto';
  document.body.append(list);
  Object.defineProperties(list, { clientHeight: { value: HEIGHT }, scrollHeight: { value: 4000 } });
});

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const frame = (): Promise<void> => new Promise((done) => { setTimeout(done, 5); });

function open(at: number, start: { more?: boolean; problem?: string | null; retry?: boolean } = {}) {
  const load = vi.fn();
  const props = $state({ more: true, loading: false, problem: null as string | null, retry: true, load, ...start });
  list.scrollTop = at;
  app = mount(EarlierTurns, { target: list, props });
  flushSync();
  return { props, load };
}

function scrollTo(top: number): void {
  list.scrollTop = top;
  list.dispatchEvent(new Event('scroll'));
}

it('loads when the reader comes within one screen of the start, once for each page, with no button', async () => {
  const { props, load } = open(3000);
  await frame();
  expect(load).not.toHaveBeenCalled();
  expect(list.querySelector('button')).toBeNull();
  expect(list.textContent.trim()).toBe('');

  scrollTo(HEIGHT - 1);
  scrollTo(HEIGHT - 2);
  await frame();
  expect(load).toHaveBeenCalledTimes(1);

  props.loading = true;
  flushSync();
  expect(list.querySelector('[role="status"]')?.getAttribute('aria-label')).toBe('Loading earlier turns');
  scrollTo(0);
  await frame();
  expect(load).toHaveBeenCalledTimes(1);

  props.loading = false;
  flushSync();
  await frame();
  expect(load).toHaveBeenCalledTimes(2);
});

it('waits for the reader after a failure, and shows nothing at the start of the thread', async () => {
  const { props, load } = open(0, { problem: 'The hub did not answer.' });
  await frame();
  expect(load).not.toHaveBeenCalled();
  expect(list.textContent).toContain('The hub did not answer.');
  list.querySelector('button')?.click();
  expect(load).toHaveBeenCalledTimes(1);

  props.retry = false;
  flushSync();
  expect(list.querySelector('button')).toBeNull();
  props.more = false;
  flushSync();
  expect(list.children).toHaveLength(0);
});

it('stops watching the removed marker when the last page returns without an error', async () => {
  const { props, load } = open(0);
  await frame();
  expect(load).toHaveBeenCalledTimes(1);
  props.loading = true;
  flushSync();
  props.more = false;
  props.loading = false;
  flushSync();
  expect(list.children).toHaveLength(0);
  scrollTo(0);
  await frame();
  expect(load).toHaveBeenCalledTimes(1);

  props.more = true;
  flushSync();
  await frame();
  expect(load).toHaveBeenCalledTimes(2);
});
