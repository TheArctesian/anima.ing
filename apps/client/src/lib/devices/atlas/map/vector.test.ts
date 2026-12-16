// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { clearDetail, vector } from './vector';

vi.mock('maplibre-gl', () => ({ addProtocol: vi.fn() }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => ({ thisMachine: false }) }));

afterEach(() => { vi.unstubAllGlobals(); });

const tile = { url: 'anima-vector://tiles/14/8074/5372' };

it('uses the browser session on this origin and can reopen a tile with the provider offline', async () => {
  let saved: Response | undefined;
  const cache = {
    keys: async () => [],
    put: async (_: string, response: Response) => { saved = response; },
    match: async () => saved?.clone(),
  };
  const remove = vi.fn();
  const load = vi.fn(async () => new Response(new Uint8Array([1, 2, 3])));
  vi.stubGlobal('fetch', load);
  vi.stubGlobal('caches', { open: async () => cache, delete: remove });
  const first = await vector(tile, new AbortController());
  expect(load).toHaveBeenCalledWith('/atlas/vector/14/8074/5372',
    expect.objectContaining({ method: 'POST', mode: 'same-origin', redirect: 'error' }));
  await vi.waitFor(() => { expect(saved).toBeDefined(); });
  load.mockRejectedValue(new Error('Offline'));
  expect(await vector(tile, new AbortController())).toEqual(first);
  expect(load).toHaveBeenCalledTimes(1);
  saved?.headers.set('x-saved', '0');
  expect(await vector(tile, new AbortController())).toEqual(first);
  expect(load).toHaveBeenCalledTimes(2);
  clearDetail();
  await vi.waitFor(() => { expect(remove).toHaveBeenCalledWith('anima-vector-v1'); });
});

it('refuses arbitrary URLs instead of forwarding them', async () => {
  const load = vi.fn();
  vi.stubGlobal('fetch', load);
  await expect(vector({ url: tile.url + '?other' }, new AbortController())).rejects.toThrow('Invalid tile');
  expect(load).not.toHaveBeenCalled();
});
