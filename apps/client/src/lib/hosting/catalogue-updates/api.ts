import { graphql } from '$lib/hub/generated';
import type { HostingCatalogueApplicationsQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const APPLICATIONS = graphql(`
  query HostingCatalogueApplications($deviceId: ID!) {
    catalogueApplications(deviceId: $deviceId) {
      applicationId
      entryId
      name
      version
      revision
      state
      deprecated { note replacement { id name } }
      update {
        version
        revision
        notes { version note }
        changes { file diff }
      }
    }
  }
`);

const IGNORE = graphql(`
  mutation HostingIgnoreEntryVersion($target: UpdateSkipTarget!, $skipped: String!) {
    skipUpdate(target: $target, skipped: $skipped) { skipped }
  }
`);

const UNDO = graphql(`
  mutation HostingUndoEntryVersion($target: UpdateSkipTarget!) {
    unskipUpdate(target: $target)
  }
`);

/** Tasks H317 and H320: an application installed from the catalogue, against the catalogue now. */
export type CatalogueApplication = HostingCatalogueApplicationsQuery['catalogueApplications'][number];
export type CatalogueUpdate = NonNullable<CatalogueApplication['update']>;

/** HOST-065, HOST-068: what the catalogue offers each application of a machine; Ignore and Undo change only a record of the hub (HOST-056). */
export interface CatalogueUpdateCalls {
  read(machineId: string): Promise<HubResult<readonly CatalogueApplication[]>>;
  ignore(machineId: string, entryId: string, version: string): Promise<HubResult<null>>;
  undo(machineId: string, entryId: string): Promise<HubResult<null>>;
}

export function catalogueUpdatesApi(hub: Pick<Hub, 'request'>): CatalogueUpdateCalls {
  const target = (deviceId: string, subject: string) => ({ deviceId, kind: 'ENTRY_VERSION' as const, subject });
  return {
    read: async (machineId) => {
      const result = await hub.request(APPLICATIONS, { deviceId: machineId });
      return result.ok ? { ok: true, value: result.value.catalogueApplications } : result;
    },
    ignore: async (machineId, entryId, version) => {
      const result = await hub.request(IGNORE, { target: target(machineId, entryId), skipped: version });
      return result.ok ? { ok: true, value: null } : result;
    },
    undo: async (machineId, entryId) => {
      const result = await hub.request(UNDO, { target: target(machineId, entryId) });
      return result.ok ? { ok: true, value: null } : result;
    },
  };
}
