// @vitest-environment jsdom
import { mount, tick, unmount } from 'svelte';
import { fromStore, writable } from 'svelte/store';
import { afterEach, expect, it } from 'vitest';
import SecretRow from './SecretRow.svelte';

let row: ReturnType<typeof mount>;

afterEach(async () => {
  await unmount(row);
  document.body.replaceChildren();
});

function button(label: string): HTMLButtonElement {
  const found = [...document.querySelectorAll('button')].find((node) => node.textContent.trim() === label);
  if (!found) throw new Error('Missing button ' + label);
  return found;
}

async function activate(label: string): Promise<void> {
  const control = button(label);
  control.focus();
  control.click();
  await tick();
  await tick();
}

async function edit(kind: 'key' | 'password' = 'password') {
  const result = Promise.withResolvers<string | null>();
  const stored = kind === 'password';
  row = mount(SecretRow, {
    target: document.body,
    props: {
      kind, stored, label: stored ? 'Password' : 'Private key', id: 'sample', mark: undefined,
      unavailable: null, onSave: () => result.promise,
    },
  });
  await activate(stored ? 'Replace' : 'Add key');
  const field = document.getElementById('sample');
  if (!(field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement)) throw new Error('Missing editor');
  expect(document.activeElement).toBe(field);
  field.value = 'synthetic fixture';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  return { field, finish: async (problem: string | null) => {
    result.resolve(problem);
    await tick();
    await tick();
  } };
}

it('returns focus to Add key on Cancel', async () => {
  await edit('key');
  await activate('Cancel');
  expect(document.activeElement).toBe(button('Add key'));
});

it('returns focus to Replace after saving with Enter', async () => {
  const { field, finish } = await edit();
  field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  await finish(null);
  expect(document.activeElement).toBe(button('Replace'));
});

it('a successful save leaves focus outside the editor alone', async () => {
  const { finish } = await edit();
  await activate('Save password');
  const elsewhere = document.body.appendChild(document.createElement('button'));
  elsewhere.focus();
  await finish(null);
  expect(document.getElementById('sample')).toBeNull();
  expect(document.activeElement).toBe(elsewhere);
});

it('a refused save keeps the focused field available for correction', async () => {
  const { field, finish } = await edit();
  field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  await finish('Try again.');
  expect(document.activeElement).toBe(field);
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('Try again.');
});

it('an earlier save cannot close or move focus out of a reopened editor', async () => {
  const { finish } = await edit();
  await activate('Save password');
  await activate('Cancel');
  await activate('Replace');
  const reopened = document.getElementById('sample');
  await finish(null);
  expect(reopened?.isConnected).toBe(true);
  expect(document.activeElement).toBe(reopened);
});

it('links a refused key and passphrase to one explanation and clears it on Cancel', async () => {
  const { field, finish } = await edit('key');
  await activate('Save key');
  await finish('Could not store the key.');
  const alert = document.querySelector('[role="alert"]');
  expect(alert?.id).toBe('sample-problem');
  expect(field.getAttribute('aria-describedby')).toBe(alert?.id);
  expect(document.getElementById('sample-passphrase')?.getAttribute('aria-describedby')).toBe(alert?.id);
  await activate('Cancel');
  await activate('Add key');
  expect(document.getElementById('sample')?.getAttribute('aria-describedby')).toBeNull();
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('');
});

it('keeps the submitted draft read-only while allowing Cancel and a fresh editable draft', async () => {
  const { field, finish } = await edit('key');
  await activate('Save key');
  expect(field.readOnly).toBe(true);
  expect(document.getElementById('sample-passphrase')?.hasAttribute('readonly')).toBe(true);
  await activate('Cancel');
  await activate('Add key');
  const next = document.getElementById('sample');
  expect(next?.hasAttribute('readonly')).toBe(false);
  await finish('The prior attempt was refused.');
  expect(document.activeElement).toBe(next);
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('');
});

it('prevents Replace during removal and keeps a late refusal out of the next editor', async () => {
  const removal = Promise.withResolvers<{ ok: false; error: { code: 'unreachable'; message: string } }>();
  row = mount(SecretRow, {
    target: document.body,
    props: {
      kind: 'password', stored: true, label: 'Password', id: 'sample', mark: undefined,
      unavailable: null, onSave: async () => null, onRemove: () => removal.promise,
    },
  });
  await tick();
  await activate('Remove');
  await activate('Replace');
  expect(document.getElementById('sample')).toBeNull();
  removal.resolve({ ok: false, error: { code: 'unreachable', message: 'Could not remove.' } });
  await tick();
  await tick();
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('Could not remove.');
  await activate('Replace');
  expect(document.activeElement?.id).toBe('sample');
  expect(document.activeElement?.hasAttribute('aria-describedby')).toBe(false);
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('');
});

it('leaves Enter to the input method until composition ends', async () => {
  const { field } = await edit();
  for (const flags of [{ isComposing: true }, { keyCode: 229 }]) {
    const event = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true, ...flags });
    field.dispatchEvent(event);
    await tick();
    expect(event.defaultPrevented).toBe(false);
    expect(field.readOnly).toBe(false);
  }
});

it('blocks a conflicting removal after remounting during a save', async () => {
  let removed = false;
  row = mount(SecretRow, {
    target: document.body,
    props: {
      kind: 'password', stored: true, label: 'Password', id: 'sample', mark: 'saving',
      unavailable: null, onSave: async () => null,
      onRemove: async () => { removed = true; return { ok: true, value: null }; },
    },
  });
  await tick();
  await activate('Remove');
  expect(removed).toBe(false);
  expect(button('Remove').getAttribute('aria-disabled')).toBe('true');
});

it('returns keyboard focus to Add after the focused Remove action disappears', async () => {
  const stored = writable(true);
  const state = fromStore(stored);
  row = mount(SecretRow, {
    target: document.body,
    props: {
      kind: 'password', get stored() { return state.current; }, label: 'Password', id: 'sample', mark: undefined,
      unavailable: null, onSave: async () => null,
      onRemove: async () => { stored.set(false); return { ok: true, value: null }; },
    },
  });
  await tick();
  await activate('Remove');
  expect(document.activeElement).toBe(button('Add password'));
});
