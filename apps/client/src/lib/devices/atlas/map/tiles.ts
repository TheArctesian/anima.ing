import { asset } from '$app/paths';
import { addProtocol } from 'maplibre-gl';

const scheme = 'anima-atlas';
const origin = scheme + '://data';

export const detailSources = {
  regions: { path: '/atlas/regions.json.gz', zoom: 5 },
  neighborhoods: { path: '/atlas/neighborhoods.json.gz', zoom: 10 },
} as const;

export function detailUrl(path: (typeof detailSources)[keyof typeof detailSources]['path']): string {
  return origin + new URL(asset(path), location.href).pathname;
}

async function unpackAtlas({ url }: { url: string }, controller: AbortController) {
  const path = new URL(url).pathname;
  const bundle = Object.values(detailSources).find((detail) => detailUrl(detail.path) === url);
  if (bundle === undefined) throw new Error('Unknown atlas bundle');
  // eslint-disable-next-line no-restricted-globals -- Loads bundled map geometry from the same origin, outside the hub API.
  const response = await fetch(path, { signal: controller.signal });
  if (!response.ok || response.body === null) throw new Error(`Atlas data failed to load (${response.status})`);
  // Vite serves precompressed files with Content-Encoding. Fetch has already decoded those.
  if (response.headers.get('content-encoding') === 'gzip') return { data: await response.json() };
  const stream = response.body.pipeThrough(new DecompressionStream('gzip'));
  return { data: await new Response(stream).json() };
}

addProtocol(scheme, unpackAtlas);
