import type { HubError, HubResult } from '$lib/hub/hub';
import type { LibraryCalls, LibraryModel, ModelFit, ModelManifest } from '../api';
import { FITS, LIBRARY, MANIFESTS } from '../fixtures/library';

export { fit, LLAMA, QWEN } from '../fixtures/library';

/** Fake library calls that record the contexts and the pulls. */
export function fakeLibrary() {
  const calls = {
    endpoints: {
      machines: () => Promise.resolve({ ok: true as const, value: [] }),
      read: () => Promise.resolve({ ok: false as const, error: { code: 'NOT_FOUND' as const, message: 'No matching machine.' } }),
    },
    contexts: [] as (number | null)[],
    pulls: [] as [string, string][],
    reads: [] as string[],
    pullFails: null as HubError | null,
    models: (): Promise<HubResult<readonly LibraryModel[]>> => Promise.resolve({ ok: true, value: LIBRARY }),
    model: (name: string): Promise<HubResult<ModelManifest | null>> => {
      calls.reads.push(name);
      return Promise.resolve({ ok: true, value: MANIFESTS[name] ?? null });
    },
    fits: (model: string, context: number | null): Promise<HubResult<readonly ModelFit[]>> => {
      calls.contexts.push(context);
      return Promise.resolve({ ok: true, value: FITS[model] ?? [] });
    },
    pull: (deviceId: string, address: string): Promise<HubResult<unknown>> => {
      calls.pulls.push([deviceId, address]);
      return Promise.resolve(calls.pullFails === null ? { ok: true, value: null } : { ok: false, error: calls.pullFails });
    },
  };
  return calls satisfies LibraryCalls;
}
