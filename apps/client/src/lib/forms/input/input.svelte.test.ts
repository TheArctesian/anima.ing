// @vitest-environment jsdom
import { createRawSnippet, flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import Input from './Input.svelte';
import Select from './Select.svelte';

let app: ReturnType<typeof mount> | undefined;

afterEach(() => {
  if (app) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

it('UI-013: invalid sets aria-invalid, and a valid input sets none', () => {
  app = mount(Input, { target: document.body, props: { invalid: true } });
  flushSync();
  expect(document.querySelector('input')?.getAttribute('aria-invalid')).toBe('true');
  void unmount(app);
  document.body.replaceChildren();
  app = mount(Input, { target: document.body, props: {} });
  flushSync();
  expect(document.querySelector('input')?.hasAttribute('aria-invalid')).toBe(false);
});

it('UI-011: the mono option marks machine text; the number type marks tabular figures', () => {
  app = mount(Input, { target: document.body, props: { mono: true, type: 'number' } });
  flushSync();
  const input = document.querySelector('input');
  expect(input?.classList.contains('mono')).toBe(true);
  expect(input?.classList.contains('number')).toBe(true);
});

it('UI-013: a select keeps its options, is invalid on request, and its chevron is hidden from assistive technology', () => {
  const options = createRawSnippet(() => ({ render: () => '<optgroup label="Ports"><option value="a">A</option><option value="b">B</option></optgroup>' }));
  app = mount(Select, { target: document.body, props: { children: options, invalid: true, 'aria-label': 'Port' } });
  flushSync();
  const select = document.querySelector('select');
  expect(select?.options).toHaveLength(2);
  expect(select?.getAttribute('aria-invalid')).toBe('true');
  expect(document.querySelector('.chevron [aria-hidden="true"]')).not.toBeNull();
});

it('UI-013: a wrapped selection follows the native value and options arriving later', async () => {
  const options = createRawSnippet(() => ({ render: () => '<optgroup label="Machines"><option value="gpu">GPU</option><option value="nas">NAS</option></optgroup>' }));
  app = mount(Select, { target: document.body, props: { children: options, wrap: true, 'aria-label': 'Machine' } });
  flushSync();
  const control = document.querySelector('select');
  if (!control) throw new Error('Missing machine selector');
  const label = document.querySelector('.selected');
  expect(label?.getAttribute('aria-hidden')).toBe('true');
  expect(label?.textContent).toBe('GPU');
  control.value = 'nas';
  control.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
  expect(label?.textContent).toBe('NAS');
  control.selectedOptions[0]?.setAttribute('label', 'Storage server');
  await Promise.resolve();
  flushSync();
  expect(label?.textContent).toBe('Storage server');
});
