// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import Reply from './Reply.svelte';

let app: ReturnType<typeof mount>;
afterEach(async () => {
  vi.unstubAllGlobals();
  await unmount(app);
});

function render(text: string): void {
  app = mount(Reply, { target: document.body, props: { text, streaming: false } });
}

it('renders OpenUI facts as inert text locally', () => {
  const fetch = vi.fn();
  vi.stubGlobal('fetch', fetch);
  render('root = Card("Machine", [["Status","<img src=x>"],["Memory","16 GB"]])');
  expect(document.querySelector('h3')?.textContent).toBe('Machine');
  expect(document.querySelector('dd')?.textContent).toBe('<img src=x>');
  expect(document.querySelector('img')).toBeNull();
  expect(fetch).not.toHaveBeenCalled();
});

it('renders a fenced comparison with labelled columns', () => {
  render('```openui\nroot = Table("Models", [["Model","Size"],["Small","2 GB"]])\n```');
  expect(document.querySelector('caption')?.textContent).toBe('Models');
  expect(document.querySelector('th')?.textContent).toBe('Model');
  expect(document.querySelector('td')?.textContent).toBe('Small');
});

it.each(['root = Card("Broken",', 'root = Table("Short", [["A","B"],["C"]])', 'root = Button("Run", Action("go"))'])('keeps unsupported input readable: %s', (text) => {
  render(text);
  expect(document.querySelector('table, dl, button')).toBeNull();
  expect(document.body.textContent).toContain('root =');
});
