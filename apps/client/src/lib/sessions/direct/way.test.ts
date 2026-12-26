import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { DirectSession } from './api';
import { DIRECT_LIMIT_MS, findRoutes, NO_PATH_MS, type HubReason, type Ways } from './way';

const HUB = 'https://hub.anima.ing';
const ADDRESS: HubResult<DirectSession> = { ok: true, value: { address: 'secret-address', hubReason: null } };
const through = (reason: HubReason) => ({ origin: HUB, way: { kind: 'hub', reason } });
const never = <T>() => new Promise<T>(() => undefined);

function ways(changes: Partial<Ways> & { key?: () => Promise<string | undefined>; open?: Ways['link']['open'] } = {}) {
  const ask = vi.fn<Ways['ask']>(changes.ask ?? (() => Promise.resolve(ADDRESS)));
  const key = vi.fn(changes.key ?? (() => Promise.resolve('nodekey:1a')));
  const open = vi.fn<Ways['link']['open']>(changes.open ?? (() => Promise.resolve(41_000)));
  return { ask, key, open, find: findRoutes({ hubOrigin: HUB, ask, link: { key, open } }) };
}

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe('the way of a session (DRS-008, DRS-011)', () => {
  it('DRS-008: the session goes straight to the device, at the port of this computer', async () => {
    const { ask, open, find } = ways();
    expect(await find('d-1', 's-1')).toEqual({ origin: 'http://127.0.0.1:41000', way: { kind: 'direct' } });
    expect(ask).toHaveBeenCalledWith('s-1', 'nodekey:1a');
    expect(open).toHaveBeenCalledWith('nodekey:1a', 'secret-address', DIRECT_LIMIT_MS);
  });

  it('DRS-011: an app with no link asks the hub nothing', async () => {
    const { ask, find } = ways({ key: () => Promise.resolve(undefined) });
    expect(await find('d-1', 's-1')).toEqual(through('NO_LINK'));
    expect(ask).not.toHaveBeenCalled();
  });

  it("DRS-011: the hub's reason is kept, and an older hub that refuses the call is one too", async () => {
    const restricted = ways({ ask: () => Promise.resolve({ ok: true, value: { address: null, hubReason: 'RESTRICTED' } }) });
    expect(await restricted.find('d-1', 's-1')).toEqual(through('RESTRICTED'));
    expect(restricted.open).not.toHaveBeenCalled();
    const older = ways({ ask: () => Promise.resolve({ ok: false, error: { code: 'malformed', message: 'Unknown field' } }) });
    expect(await older.find('d-1', 's-1')).toEqual(through('NOT_SUPPORTED'));
  });

  it('DRS-011: 5 seconds after the hub was asked the session goes through the hub, however the time was used', async () => {
    const silent = ways({ ask: never });
    const route = silent.find('d-1', 's-1');
    await vi.advanceTimersByTimeAsync(DIRECT_LIMIT_MS);
    expect(await route).toEqual(through('NOT_ANSWERED'));

    const slow = ways({ ask: () => new Promise((resolve) => setTimeout(resolve, 3000, ADDRESS)), open: never });
    const found = vi.fn();
    void slow.find('d-1', 's-1').then(found);
    await vi.advanceTimersByTimeAsync(DIRECT_LIMIT_MS - 1);
    expect(slow.open).toHaveBeenCalledWith('nodekey:1a', 'secret-address', 2000);
    expect(found).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(found).toHaveBeenCalledWith(through('NO_PATH'));
  });

  it('DRS-011: a device with no direct path is not tried again at once, and other devices are', async () => {
    const { ask, open, find } = ways({ open: () => Promise.resolve(undefined) });
    expect(await find('d-1', 's-1')).toEqual(through('NO_PATH'));
    expect(await find('d-1', 's-2')).toEqual(through('NO_PATH'));
    expect(ask).toHaveBeenCalledTimes(1);
    await find('d-2', 's-3');
    expect(ask).toHaveBeenCalledTimes(2);
    vi.advanceTimersByTime(NO_PATH_MS);
    open.mockResolvedValue(41_000);
    expect(await find('d-1', 's-4')).toMatchObject({ way: { kind: 'direct' } });
  });
});
