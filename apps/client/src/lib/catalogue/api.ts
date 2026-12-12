import { graphql } from '$lib/hub/generated';
import type { CatalogueEntriesQuery, CatalogueInstallEntryMutation } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';
import type { ApplyStatus } from '$lib/hosting/compose/api';
import { overrideApi } from './overrides/api';
import { readPlan, type Plan } from './plan/api';

const CATALOGUE_ENTRIES = graphql(`
  query CatalogueEntries {
    catalogueEntries {
      id
      name
      description
      kind
      version
      author
      tags
      documentationUrl
      marks
      networkPorts {
        port
        protocols
      }
      class
      tier
      origin {
        publisher
        read
      }
      reviewedBy
      reviewedOn
      streams {
        port
        protocols
      }
      optionalParts {
        kind
        path
        on
        needsMachineSetting
      }
      lastMachineTest
      pinned
      install {
        refusal
        reason
        needsOpenToNetwork
      }
      environmentVariables
      composeFile
      digests
    }
  }
`);

/** Task H60: the hub queues the entry as a managed apply on the machine, or gives its refusal. */
const INSTALL = graphql(`
  mutation CatalogueInstallEntry($entryId: String!, $deviceId: ID!, $digest: String) {
    installCatalogueEntry(entryId: $entryId, deviceId: $deviceId, digest: $digest) {
      refusal
      reason
      apply { id applicationId deviceId state reason health }
    }
  }
`);

const APPLY = graphql(`
  query CatalogueInstallApply($id: ID!) {
    applicationApply(id: $id) { id applicationId deviceId state reason health }
  }
`);

export type CatalogueEntry = CatalogueEntriesQuery['catalogueEntries'][number];

export type CatalogueInstall = CatalogueInstallEntryMutation['installCatalogueEntry'];

export interface CatalogueCalls {
  overrides?(id: string): Promise<boolean>;
  plan(entryId: string, deviceId: string): Promise<HubResult<Plan>>;
  entries(): Promise<HubResult<readonly CatalogueEntry[]>>;
  install(entryId: string, deviceId: string, digest: string | null): Promise<HubResult<CatalogueInstall>>;
  apply(id: string): Promise<HubResult<ApplyStatus | null>>;
}

export function catalogueApi(hub: Pick<Hub, 'request'>): CatalogueCalls {
  return {
    overrides: overrideApi(hub).available,
    plan: (entryId, deviceId) => readPlan(hub, entryId, deviceId),
    entries: async () => {
      const result = await hub.request(CATALOGUE_ENTRIES, {});
      return result.ok ? { ok: true, value: result.value.catalogueEntries } : result;
    },
    install: async (entryId, deviceId, digest) => {
      const result = await hub.request(INSTALL, { entryId, deviceId, digest });
      return result.ok ? { ok: true, value: result.value.installCatalogueEntry } : result;
    },
    apply: async (id) => {
      const result = await hub.request(APPLY, { id });
      return result.ok ? { ok: true, value: result.value.applicationApply ?? null } : result;
    },
  };
}
