import type { HubError, HubResult } from '$lib/hub/hub';
import type { FitMachine, FitRequest, LibraryCalls, LibraryModel, ModelFit, ModelManifest } from '../api';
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
    devices: [] as (string | undefined)[],
    pulls: [] as [string, string][],
    reads: [] as string[],
    comparisons: [] as FitRequest[],
    pullFails: null as HubError | null,
    models: (): Promise<HubResult<readonly LibraryModel[]>> => Promise.resolve({ ok: true, value: LIBRARY }),
    model: (name: string): Promise<HubResult<ModelManifest | null>> => {
      calls.reads.push(name);
      return Promise.resolve({ ok: true, value: MANIFESTS[name] ?? null });
    },
    fits: (model: string, context: number | null, deviceId?: string): Promise<HubResult<readonly ModelFit[]>> => {
      calls.contexts.push(context);
      calls.devices.push(deviceId);
      return Promise.resolve({ ok: true, value: FITS[model] ?? [] });
    },
    fitMachines: (): Promise<HubResult<readonly FitMachine[]>> => Promise.resolve({
      ok: true,
      value: [{ id: 'm-pop-os', name: 'pop-os' }, { id: 'm-no-reading', name: 'No hardware' }],
    }),
    compareFit: (request: FitRequest): Promise<HubResult<ModelFit | null>> => {
      calls.comparisons.push(request);
      const value = FITS['qwen3']?.find((fit) => fit.address === request.address && fit.place.id === request.deviceId) ?? null;
      return Promise.resolve({ ok: true, value });
    },
    pull: (deviceId: string, address: string): Promise<HubResult<unknown>> => {
      calls.pulls.push([deviceId, address]);
      return Promise.resolve(calls.pullFails === null ? { ok: true, value: null } : { ok: false, error: calls.pullFails });
    },
  };
  return calls satisfies LibraryCalls;
}
