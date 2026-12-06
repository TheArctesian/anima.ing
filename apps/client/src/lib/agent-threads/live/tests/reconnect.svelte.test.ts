import { expect, it, vi } from 'vitest';
import { LiveThreads } from '../live.svelte';
import { outcomeFrom, type Outcome } from '../run';
import { madeShell, rowFrame, THREAD } from './frames.fixture';

const AWAY = { front: false, chosen: null };

function listing(title: string): Outcome {
  const made = outcomeFrom({ outcome: 'listings', listings: [{ thread: THREAD, title, started_by_anima: true }] });
  if (made === null) throw new Error('invalid runner reply');
  return made;
}

it('reloads the inbox when the watch reaches a runner whose first list failed', async () => {
  let connected = false;
  const unsubscribe = vi.fn();
  const shell = madeShell((action) => {
    if (!connected) throw new Error('runner disconnected');
    const reply = action.call === 'list'
      ? { outcome: 'threads', threads: [rowFrame('idle')] }
      : { outcome: 'listings', listings: [{ thread: THREAD, title: 'Recovered project', started_by_anima: true }] };
    const outcome = outcomeFrom(reply);
    if (outcome === null) throw new Error('invalid runner reply');
    return outcome;
  });
  const live = new LiveThreads({
    ...shell,
    async watch(update, link) {
      await shell.watch(update, link);
      return unsubscribe;
    },
  }, () => AWAY);

  const stop = await live.begin();
  expect(live.problem).toBe('runner disconnected');
  expect(live.threads.has(THREAD)).toBe(false);
  connected = true;
  shell.link(true);
  shell.link(true);
  await vi.waitFor(() => expect(live.listings.get(THREAD)?.title).toBe('Recovered project'));
  expect(live.threads.get(THREAD)?.row.state).toBe('idle');
  expect(live.problem).toBeNull();
  expect(shell.calls.map((call) => call.call)).toEqual(['list', 'list', 'listings']);
  stop();
  expect(unsubscribe).toHaveBeenCalledOnce();
  shell.link(false);
  expect(live.linked).toBe(true);
});

it('does not apply an ordinary inbox read from a superseded runner connection', async () => {
  const old = Promise.withResolvers<Outcome>();
  let delay = false;
  let title = 'Original title';
  const shell = madeShell((action) => action.call === 'listings' ? listing(title) : { outcome: 'ok' });
  const live = new LiveThreads({
    ...shell,
    call(action) {
      if (action.call === 'listings' && delay) {
        delay = false;
        return old.promise;
      }
      return shell.call(action);
    },
  }, () => AWAY);

  const stop = await live.begin();
  try {
    delay = true;
    const reading = live.readListings();
    shell.link(false);
    title = 'Current title';
    shell.link(true);
    await vi.waitFor(() => expect(live.listings.get(THREAD)?.title).toBe(title));
    old.resolve(listing('Old connection title'));
    await reading;
    expect(live.listings.get(THREAD)?.title).toBe(title);
  } finally {
    stop();
  }
});

it('keeps a pending optimistic rename while listing snapshots resolve', async () => {
  const old = Promise.withResolvers<Outcome>();
  const confirmed = Promise.withResolvers<Outcome>();
  let delay = false;
  const original = listing('Original title');
  const shell = madeShell((action) => action.call === 'listings' ? original : { outcome: 'ok' });
  const live = new LiveThreads({
    ...shell,
    call(action) {
      if (action.call === 'change_listing') return confirmed.promise;
      if (action.call === 'listings' && delay) return old.promise;
      return shell.call(action);
    },
  }, () => AWAY);

  const stop = await live.begin();
  try {
    delay = true;
    const reading = live.readListings();
    const renaming = live.changeListing(THREAD, { change: 'rename', title: 'Pending rename' });
    expect(live.listings.get(THREAD)?.title).toBe('Pending rename');
    old.resolve(original);
    await reading;
    await live.readListings();
    expect(live.listings.get(THREAD)?.title).toBe('Pending rename');
    confirmed.resolve(listing('Pending rename'));
    expect((await renaming).ok).toBe(true);
  } finally {
    stop();
  }
});
