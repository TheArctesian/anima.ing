// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import { DEFAULT_QUERY } from '../query';
import Tally from './Tally.svelte';

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function show(props: { waiting?: boolean } = {}): void {
  app = mount(Tally, { target: document.body, props: { tally: null, query: DEFAULT_QUERY, onQueryChange: () => undefined, ...props } });
  flushSync();
}

it('before the first list the line says that it loads, and no count is read', () => {
  show();
  expect(document.querySelector('[role="status"]')?.textContent).toBe('Loading the devices');
  expect(document.querySelector('[role="group"]')).toBeNull();
  expect(document.querySelector('button')?.getAttribute('aria-hidden')).toBe('true');
});

it('when no list can come the line is empty', () => {
  show({ waiting: false });
  expect(document.querySelector('[role="status"]')).toBeNull();
});
