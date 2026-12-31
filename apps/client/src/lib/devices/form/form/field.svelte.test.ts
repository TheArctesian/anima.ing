// @vitest-environment jsdom
import { createRawSnippet, flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import type { FieldError } from '$lib/hub/hub';
import Field, { type ControlAttributes } from './Field.svelte';

const mounted: ReturnType<typeof mount>[] = [];

afterEach(async () => {
  for (const app of mounted.splice(0)) await unmount(app);
});

// Forward the snippet attributes to a native control as the daemon target picker does.
function show(field: string, label: string, markup: string, hint?: string) {
  const control = createRawSnippet<[ControlAttributes]>((attributes) => ({
    render: () => markup,
    setup(node) {
      $effect(() => {
        for (const [name, value] of Object.entries(attributes())) {
          if (value === undefined) node.removeAttribute(name);
          else node.setAttribute(name, String(value));
        }
      });
    },
  }));
  const props = $state({ field, label, control, hint, errors: [] as FieldError[] });
  mounted.push(mount(Field, { target: document.body, props }));
  flushSync();
  return props;
}

function descriptions(control: Element) {
  return control.getAttribute('aria-describedby')?.split(' ').map(id => document.getElementById(id)?.textContent);
}

it('links the Computer label to its select without announcing an empty error', () => {
  show('daemon-target', 'Computer', '<select><option>Linux</option><option>Mac</option></select>');
  const picker = document.querySelector('select');
  if (!picker) throw new Error('Missing target picker');
  expect(picker.labels?.length).toBe(1);
  expect(picker.labels?.[0]?.textContent).toBe('Computer');
  expect(picker.hasAttribute('aria-describedby')).toBe(false);
  expect(picker.getAttribute('aria-invalid')).toBe('false');
});

it('adds and removes an optional hint without replacing the focused input or its value', () => {
  const props = show('ssh.port', 'Port', '<input>');
  const input = document.querySelector('input');
  if (!input) throw new Error('Missing port');
  input.focus();
  input.value = '2222';
  flushSync(() => { props.hint = 'Usually 22.'; });
  expect(descriptions(input)).toEqual(['Usually 22.']);
  flushSync(() => { props.hint = undefined; });
  expect(input.hasAttribute('aria-describedby')).toBe(false);
  expect(document.body.textContent).not.toContain('Usually 22.');
  expect(document.activeElement).toBe(input);
  expect(input.value).toBe('2222');
});

it('keeps errors on their own controls and clears stale feedback when the field is corrected', () => {
  const port = show('ssh.port', 'Port', '<input>', 'Usually 22.');
  const host = show('ssh.host', 'Host', '<input>');
  const [first, second] = document.querySelectorAll('input');
  const errors = [{ field: 'ssh.host', message: 'Enter a host.' }, { field: 'ssh.port', message: 'Use a number.' }];
  function update(next: FieldError[]) {
    flushSync(() => {
      host.errors = next;
      port.errors = next;
    });
  }
  update(errors);
  expect(first.labels?.[0]?.textContent).toBe('Port');
  expect(second.labels?.[0]?.textContent).toBe('Host');
  expect(first.getAttribute('aria-invalid')).toBe('true');
  expect(descriptions(first)).toEqual(['Usually 22.', 'Use a number.']);
  expect(descriptions(second)).toEqual(['Enter a host.']);

  update(errors.slice(0, 1));
  expect(first.getAttribute('aria-invalid')).toBe('false');
  expect(descriptions(first)).toEqual(['Usually 22.']);
  expect(document.body.textContent).not.toContain('Use a number.');
  expect(second.getAttribute('aria-invalid')).toBe('true');
  expect(descriptions(second)).toEqual(['Enter a host.']);
});
