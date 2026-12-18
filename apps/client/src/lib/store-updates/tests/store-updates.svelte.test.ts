import { describe, expect, it, vi } from 'vitest';
import type { StorePort } from '$lib/desktop/store-updates/store';
import { StoreUpdates } from '../store-updates.svelte';
import { STORE_CHECK_INTERVAL_MS } from '../notice';

function port(over: Partial<StorePort> = {}): StorePort & { asked: boolean } {
  const state = { asked: false };
  return Object.assign(state, {
    listing: () => Promise.resolve({ version: '0.9.0', pageUrl: 'https://apps.apple.com/app/id1' }),
    runningVersion: () => Promise.resolve('0.8.40'),
    open: () => Promise.resolve(),
    wasAskedAutomaticUpdates: () => state.asked,
    markAskedAutomaticUpdates: () => {
      state.asked = true;
    },
    ...over,
  });
}

describe('UPD-017: the store notice of the window', () => {
  it('shows the notice, and the button opens the page of the store', async () => {
    const open = vi.fn(() => Promise.resolve());
    const updates = new StoreUpdates(port({ open }));
    await updates.checkIfDue();
    expect(updates.notice?.version).toBe('0.9.0');
    await updates.update();
    expect(open).toHaveBeenCalledWith('https://apps.apple.com/app/id1');
  });

  it('asks to turn on the automatic updates of the store once, over two starts', async () => {
    const shared = port();
    const first = new StoreUpdates(shared);
    await first.checkIfDue();
    const second = new StoreUpdates(shared);
    await second.checkIfDue();
    expect([first.asksAutomaticUpdates, second.asksAutomaticUpdates]).toEqual([true, false]);
  });

  it('asks the store again only after the interval', async () => {
    let time = 0;
    const listing = vi.fn(() => Promise.resolve(null));
    const updates = new StoreUpdates(port({ listing }), () => time);
    await updates.checkIfDue();
    await updates.checkIfDue();
    time = STORE_CHECK_INTERVAL_MS;
    await updates.checkIfDue();
    expect(listing).toHaveBeenCalledTimes(2);
  });

  it('closes the notice and keeps it closed on the next check', async () => {
    let time = 0;
    const updates = new StoreUpdates(port(), () => time);
    await updates.checkIfDue();
    updates.close();
    time = STORE_CHECK_INTERVAL_MS;
    await updates.checkIfDue();
    expect(updates.notice).toBeNull();
  });

  it('says so when the store page cannot open', async () => {
    const updates = new StoreUpdates(port({ open: () => Promise.reject(new Error('x')) }));
    await updates.checkIfDue();
    await updates.update();
    expect(updates.problem).toMatch(/Could not open the store/);
  });
});
