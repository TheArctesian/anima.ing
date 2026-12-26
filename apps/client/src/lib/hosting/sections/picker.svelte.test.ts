// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import SectionPicker from './SectionPicker.svelte';
import { HOSTING_SECTIONS, sectionOf } from './sections';

const route = vi.hoisted(() => ({ goto: vi.fn(), page: { url: new URL('http://localhost/hosting') } }));
vi.mock('$app/navigation', () => ({ goto: route.goto }));
vi.mock('$app/state', () => ({ page: route.page }));

let app: ReturnType<typeof mount> | undefined;
beforeEach(() => { route.goto.mockReset(); });
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
});

function open(path: string): HTMLSelectElement {
  route.page.url = new URL(path, 'http://localhost');
  app = mount(SectionPicker, { target: document.body, props: { current: sectionOf(path), sections: HOSTING_SECTIONS } });
  flushSync();
  return document.querySelector('select') as HTMLSelectElement;
}

it('HSE-012: the phone choice names the section, holds all ten and opens the chosen one', () => {
  const select = open('/hosting');
  expect(select.selectedOptions[0]?.textContent).toBe('Applications');
  expect(Array.from(select.options, (option) => option.value).toSorted()).toEqual(HOSTING_SECTIONS.map(({ path }) => path).toSorted());
  select.value = '/hosting/routes';
  select.dispatchEvent(new Event('change', { bubbles: true }));
  expect(route.goto).toHaveBeenCalledWith('/hosting/routes');
});

it('HSE-012: a page below a section can open that section from the choice', () => {
  const select = open('/hosting/machines/m-1');
  expect(select.selectedOptions[0]?.textContent).toBe('Machines');
  expect(select.value).toBe('');
  select.value = '/hosting/machines';
  select.dispatchEvent(new Event('change', { bubbles: true }));
  expect(route.goto).toHaveBeenCalledWith('/hosting/machines');
});
