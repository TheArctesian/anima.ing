// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import Toast from './Toast.svelte';

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  document.body.replaceChildren();
});

function show() {
  installAnimations();
  const dismiss = vi.fn();
  const run = vi.fn(() => Promise.resolve());
  app = mount(Toast, {
    target: document.body,
    props: { title: 'Update available', dismiss, action: { label: 'Update', run } },
  });
  flushSync();
  const [action, close] = document.querySelectorAll('button');
  if (!action || !close) throw new Error('Missing toast controls');
  return { action, close, dismiss, run };
}

it('Escape only dismisses the focused notice and never performs its action', () => {
  const { action, close, dismiss, run } = show();
  const escape = () => new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true });
  document.body.dispatchEvent(escape());
  expect(dismiss).not.toHaveBeenCalled();
  action.focus();
  expect(action.dispatchEvent(escape())).toBe(false);
  expect(dismiss).toHaveBeenCalledOnce();
  expect(run).not.toHaveBeenCalled();
  expect(close.getAttribute('aria-label')).toBe('Close');
  expect(document.getElementById(close.getAttribute('aria-describedby') ?? '')?.textContent).toBe('Update available');
});

it('ignores repeated clicks until the action settles', async () => {
  const { action, run, dismiss } = show();
  action.click();
  action.click();
  expect(run).toHaveBeenCalledOnce();
  await Promise.resolve();
  action.click();
  expect(run).toHaveBeenCalledTimes(2);
  expect(dismiss).not.toHaveBeenCalled();
});
