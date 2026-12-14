// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import PromptStash from './PromptStash.svelte';

let view: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (view !== undefined) await unmount(view);
  view = undefined;
  localStorage.clear();
});

function button(text: string): HTMLButtonElement {
  return [...document.querySelectorAll('button')].find((entry) => entry.textContent === text)
    ?? expect.fail('Could not find the ' + text + ' button');
}

it('saves and reloads exact text under the verified account, and refuses a changed account on insert', async () => {
  const draft = 'First line\n\nSecond line';
  let owner = 'operator-a';
  const scope = () => Promise.resolve(owner);
  const insert = vi.fn(() => true);
  const open = async () => {
    view = mount(PromptStash, { target: document.body, props: { scope, draft, onInsert: insert } });
    flushSync();
    document.querySelector('summary')?.click();
    await vi.waitFor(() => expect(button('Save draft text').disabled).toBe(false));
  };
  await open();
  button('Save draft text').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Draft text saved.'));
  await unmount(view ?? expect.fail('Saved prompts did not mount'));
  await open();
  button('Insert').click();
  await vi.waitFor(() => expect(insert).toHaveBeenCalledWith(draft));
  owner = 'operator-b';
  button('Insert').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('The signed-in account changed.'));
  expect(insert).toHaveBeenCalledTimes(1);
  expect(document.body.textContent).not.toContain('First line');
});
