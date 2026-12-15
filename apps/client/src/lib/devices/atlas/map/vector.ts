import { addProtocol } from 'maplibre-gl';
import { capabilities } from '$lib/platform/platform';

const planet = 'https://tiles.openfreemap.org/planet';
const bucket = 'anima-vector-v1';
let release: Promise<string> | undefined;
let writing = Promise.resolve();

async function catalogue(): Promise<string> {
  // eslint-disable-next-line no-restricted-globals -- Explicitly enabled desktop tile provider.
  const response = await fetch(planet, { credentials: 'omit', redirect: 'error', referrerPolicy: 'no-referrer' });
  const data = await response.json() as { tiles?: string[] };
  const path = data.tiles?.[0];
  if (!path?.startsWith(planet + '/') || !/^\/[\w-]+\/\{z\}\/\{x\}\/\{y\}\.pbf$/.test(path.slice(planet.length))) {
    throw new Error('Invalid vector catalogue');
  }
  return path.split('/{z}')[0] ?? '';
}

async function upstream(index: string, signal: AbortSignal): Promise<Response> {
  if (!capabilities().thisMachine) {
    // eslint-disable-next-line no-restricted-globals -- Browser session authenticated by this hub, same origin only.
    return fetch('/atlas/vector/' + index, { method: 'POST', mode: 'same-origin', signal, redirect: 'error' });
  }
  release ??= catalogue().catch((error: unknown) => { release = undefined; throw error; });
  // eslint-disable-next-line no-restricted-globals -- Desktop only, fixed host with no device or hub identifiers.
  return fetch(await release + '/' + index + '.pbf', { signal, credentials: 'omit', redirect: 'error', referrerPolicy: 'no-referrer' });
}

async function remember(cache: Cache, key: string, data: ArrayBuffer): Promise<void> {
  const keys = [...await cache.keys()];
  let size = 0;
  for (const item of keys) size += Number(new URL(item.url).searchParams.get('bytes'));
  while (keys.length >= 512 || size + data.byteLength > 64 * 1024 * 1024) {
    const first = keys.shift();
    if (!first) break;
    size -= Number(new URL(first.url).searchParams.get('bytes'));
    await cache.delete(first);
  }
  await cache.put(key + '?bytes=' + String(data.byteLength), new Response(data, { headers: { 'x-saved': String(Date.now()) } }));
}

export function clearDetail(): void {
  writing = writing.then(async () => { await globalThis.caches?.delete(bucket); }).catch(() => undefined);
}

export async function vector({ url }: { url: string }, { signal }: AbortController): Promise<{ data: ArrayBuffer }> {
  const index = /^anima-vector:\/\/tiles\/(\d+\/\d+\/\d+)$/.exec(url)?.[1];
  if (!index) throw new Error('Invalid tile');
  const key = 'https://tiles.openfreemap.org/cache/' + index;
  const cache = await globalThis.caches?.open(bucket).catch(() => undefined);
  const stored = await cache?.match(key, { ignoreSearch: true }).catch(() => undefined);
  if (stored && Date.now() - Number(stored.headers.get('x-saved')) < 86_400_000) return { data: await stored.arrayBuffer() };
  try {
    const response = await upstream(index, signal);
    if (!response.ok) throw new Error('Map tile unavailable');
    const data = await response.arrayBuffer();
    if (cache && data.byteLength <= 4 * 1024 * 1024 && !signal.aborted) {
      writing = writing.then(() => remember(cache, key, data)).catch(() => undefined);
    }
    return { data: data.slice(0) };
  } catch (error) {
    if (signal.aborted) throw error;
    if (stored) return { data: await stored.arrayBuffer() };
    window.dispatchEvent(new Event('anima-tile-missing'));
    return { data: new ArrayBuffer(0) };
  }
}

addProtocol('anima-vector', vector);
