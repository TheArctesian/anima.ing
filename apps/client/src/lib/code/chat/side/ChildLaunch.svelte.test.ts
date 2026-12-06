// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import type { Action, Outcome } from '$lib/agent-threads/live/run';
import ChildLaunch from './ChildLaunch.svelte';

const PARENT = '0190b000-0000-7000-8000-000000000045';
const CHILD = '0190b000-0000-7000-8000-000000000046';
let view: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (view !== undefined) await unmount(view);
  view = undefined;
});

function button(label: string): HTMLButtonElement {
  return [...document.querySelectorAll('button')].find((item) => item.textContent?.trim() === label)
    ?? expect.fail('Missing ' + label);
}

it('checks the original child request and opens it only when the operator chooses', async () => {
  const calls: Action[] = [];
  const outcomes: Outcome[] = [
    { outcome: 'refused', why: 'cannot_change', said: 'The original start is unconfirmed.' },
    { outcome: 'started', thread: CHILD, folder: '/separate/worktree' },
  ];
  const live = new LiveThreads({
    call: (action) => {
      calls.push(action);
      return Promise.resolve(outcomes.shift() ?? { outcome: 'ok' });
    },
    watch: async () => () => undefined,
    notify: async () => undefined,
  }, () => ({ front: true, chosen: PARENT }));
  live.linked = true;
  const opened = vi.fn();
  view = mount(ChildLaunch, { target: document.body, props: { live, parent: PARENT, onOpen: opened } });
  flushSync();
  const brief = document.querySelector('textarea') ?? expect.fail('Missing brief');
  brief.value = 'Review this test.';
  brief.dispatchEvent(new InputEvent('input', { bubbles: true }));
  flushSync();
  button('Start child thread').click();
  await vi.waitFor(() => expect(document.querySelector('[role="alert"]')?.textContent).toContain('unconfirmed'));
  expect(brief.readOnly).toBe(true);
  button('Check the same request').click();
  await vi.waitFor(() => expect(document.querySelector('[role="status"]')?.textContent).toContain('own worktree'));
  expect(calls[0]).toMatchObject({ call: 'start_child', parent: PARENT, brief: 'Review this test.' });
  expect(calls[1]).toEqual(calls[0]);
  expect(opened).not.toHaveBeenCalled();
  button('Open child thread').click();
  expect(opened).toHaveBeenCalledOnce();
  expect(opened).toHaveBeenCalledWith(CHILD);
});
