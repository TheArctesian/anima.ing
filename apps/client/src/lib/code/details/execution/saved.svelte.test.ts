// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { outcomeFrom, type Action } from '$lib/agent-threads/live/run';
import SavedExecution from './SavedExecution.svelte';

const THREAD = '0190b000-0000-7000-8000-000000000045';
const VERSION = { outcome: 'version', version: 'fixture', execution_receipts: true };
let panel: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (panel) await unmount(panel);
  panel = undefined;
  document.body.replaceChildren();
});

function mountPanel(answer: (action: Action) => unknown) {
  const call = vi.fn(async (action: Action) => {
    const result = outcomeFrom(answer(action));
    if (result === null) throw new Error('Invalid response');
    return result;
  });
  const live = new LiveThreads({ call, watch: async () => () => undefined, notify: async () => undefined }, () => ({ front: true, chosen: THREAD }));
  panel = mount(SavedExecution, { target: document.body, props: { live, thread: THREAD } });
  flushSync();
  const details = document.querySelector<HTMLDetailsElement>('details') ?? expect.fail('Missing saved results');
  return { call, details };
}

function open(details: HTMLDetailsElement): void {
  details.open = true;
  details.dispatchEvent(new Event('toggle'));
}

it('reads only on disclosure and preserves reported versus unconfirmed outcomes', async () => {
  const { call, details } = mountPanel((action) => action.call === 'version' ? VERSION : {
    outcome: 'execution_receipts', thread: THREAD,
    receipts: [
      { turn: 2, attempt: 3, result: 'reported_success' },
      { turn: 2, attempt: 7, result: 'reported_failure' },
      { turn: 2, attempt: 10, result: 'effects_unconfirmed' },
    ],
  });
  expect(call).not.toHaveBeenCalled();
  open(details);
  await vi.waitFor(() => expect([...details.querySelectorAll('li')].map((row) => row.textContent)).toEqual([
    'Provider reported success', 'Provider reported failure', 'Effects unconfirmed',
  ]));
  expect(call.mock.calls).toEqual([[{ call: 'version' }], [{ call: 'execution_receipts', thread: THREAD }]]);
});

it('does not send an unrecognized receipt request to an older runner', async () => {
  const { call, details } = mountPanel(() => ({ outcome: 'version', version: 'old' }));
  open(details);
  await vi.waitFor(() => expect(details.textContent).toContain('does not provide saved command results'));
  expect(call.mock.calls).toEqual([[{ call: 'version' }]]);
});

it('keeps another thread’s receipts out of the selected disclosure', async () => {
  const { details } = mountPanel((action) => action.call === 'version' ? VERSION : {
    outcome: 'execution_receipts', thread: 'another-thread',
    receipts: [{ turn: 2, attempt: 3, result: 'reported_success' }],
  });
  open(details);
  await vi.waitFor(() => expect(details.textContent).toContain('Saved command results are unavailable'));
  expect(details.querySelector('li')).toBeNull();
});

it('rejects a malformed or ambiguous daemon result at the wire boundary', () => {
  const receipt = { turn: 2, attempt: 3, result: 'reported_success' };
  const accept = (receipts: unknown) => outcomeFrom({ outcome: 'execution_receipts', thread: THREAD, receipts });
  expect(accept([receipt, receipt])).toBeNull();
  expect(accept([{ ...receipt, turn: 4 }])).toBeNull();
  expect(accept([{ ...receipt, result: 'unknown' }])).toBeNull();
  expect(accept(Array.from({ length: 33 }, (_, index) => ({ ...receipt, attempt: index + 3 })))).toBeNull();
});
