import { readDeviceNames } from '$lib/devices/address/api';
import { graphql } from '$lib/hub/generated';
import type { HostingLibraryQuery, HostingLibraryModelQuery, HostingModelFitsQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';
import { copiesApi } from '$lib/model-copies/api';
import { endpointApi, type EndpointCalls } from './endpoint/api';

// The models of the library with what a person compares them by (SEL-005, LIBM-008).
const LIBRARY = graphql(`
  query HostingLibrary {
    libraryModels {
      name
      family
      parameterCount
      contextLength
      capabilities
      licence
      publisher
      aliases
      variants {
        address
        tag
        format
        quantisation
        referenceSpeed { low high basis }
        sizeBytes
      }
    }
  }
`);

// The pinned file manifest of the model that is open.
const MODEL = graphql(`
  query HostingLibraryModel($name: String!) {
    libraryModel(name: $name) {
      name
      variants {
        address
        sourceRepository
        revision
        files { path sizeBytes sha256 }
      }
    }
  }
`);

// The fit of each variant of one model on each machine (FIT-001 to FIT-005, task L1-20).
const FITS = graphql(`
  query HostingModelFits($model: String!, $filter: ModelFitFilter) {
    modelFits(model: $model, filter: $filter) {
      variant
      address
      place {
        kind
        id
        name
      }
      state
      placement
      backend
      contextTokens
      largestContext
      speed { low high basis }
      sizeBytes
      neededBytes
      usableBytes
      reason
    }
  }
`);

export type LibraryModel = HostingLibraryQuery['libraryModels'][number];
export type LibraryVariant = LibraryModel['variants'][number];
export type ModelManifest = NonNullable<HostingLibraryModelQuery['libraryModel']>;
export type ModelFit = HostingModelFitsQuery['modelFits'][number];
export interface FitMachine {
  readonly id: string;
  readonly name: string;
}
export interface FitRequest {
  readonly address: string;
  readonly deviceId: string;
  readonly contextTokens: number;
}

/** What the Library of Hosting asks of the hub; its store and tests take this. */
export interface LibraryCalls {
  readonly endpoints: EndpointCalls;
  /** The models of the library, in name order. */
  models(): Promise<HubResult<readonly LibraryModel[]>>;
  /** The file manifests of the selected model, if the hub still lists it. */
  model(name: string): Promise<HubResult<ModelManifest | null>>;
  /** The fit of each variant of `model` on each machine, at `context` tokens or the default, optionally for one machine. */
  fits(model: string, context: number | null, deviceId?: string): Promise<HubResult<readonly ModelFit[]>>;
  /** All registered machines eligible as estimate targets, including those without recent hardware data. */
  fitMachines(): Promise<HubResult<readonly FitMachine[]>>;
  /** Read the fit of one concrete variant on a selected machine. */
  compareFit(request: FitRequest): Promise<HubResult<ModelFit | null>>;
  /** Asks one machine to download one variant name:tag (PULL-001). */
  pull(deviceId: string, address: string): Promise<HubResult<unknown>>;
}

/** The library calls of the hub. */
export function libraryApi(hub: Pick<Hub, 'request'>): LibraryCalls {
  const copies = copiesApi(hub);
  return {
    endpoints: endpointApi(hub),
    models: async () => {
      const result = await hub.request(LIBRARY, {});
      return result.ok ? { ok: true, value: result.value.libraryModels } : result;
    },
    model: async (name) => {
      const result = await hub.request(MODEL, { name });
      return result.ok ? { ok: true, value: result.value.libraryModel } : result;
    },
    fits: async (model, context, deviceId) => {
      const result = await hub.request(FITS, { model, filter: { contextTokens: context, ...(deviceId === undefined ? {} : { deviceId }) } });
      return result.ok ? { ok: true, value: result.value.modelFits } : result;
    },
    fitMachines: () => readDeviceNames(hub),
    compareFit: async ({ address, deviceId, contextTokens }) => {
      const result = await hub.request(FITS, { model: address, filter: { deviceId, contextTokens } });
      if (!result.ok) return result;
      const [fit, ...other] = result.value.modelFits;
      if (fit === undefined) return { ok: true, value: null };
      if (other.length > 0 || fit.address !== address || fit.place.id !== deviceId) {
        return { ok: false, error: { code: 'malformed', message: 'The hub returned a different variant or machine.' } };
      }
      return { ok: true, value: fit };
    },
    pull: async (deviceId, address) => copies.pull(deviceId, address),
  };
}
