import { graphql } from '$lib/hub/generated';
import type { CatalogueEntriesQuery, CatalogueHardwareQuery, CatalogueInstallEntryMutation } from '$lib/hub/generated/graphql';
import { needsNewerHub, type Hub, type HubResult } from '$lib/hub/hub';
import type { ApplyStatus } from '$lib/hosting/compose/api';
import { overrideApi } from './overrides/api';
import { readPlan, type Plan } from './plan/api';
import type { MachineHardware } from './runs';

void graphql(`
  fragment CatalogueRecipe on CatalogueEntry {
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
    needs {
      memoryMib
      diskGib
      gpu
      gpuMemoryMib
    }
    paidHosting {
      license
      allowed
      note
      read
    }
  }
`);

// H324 adds optional guidance. Older hubs still supply the entire recipe and install restrictions.
const RECIPES = graphql(`
  query CatalogueRecipes {
    catalogueEntries {
      ...CatalogueRecipe
    }
  }
`);

const CATALOGUE_ENTRIES = graphql(`
  query CatalogueEntries {
    catalogueEntries {
      ...CatalogueRecipe
      signIn {
        kind
        variable
        service
        note
      }
    }
  }
`);

/** HOST-060: the hardware values that the daemon of each machine last sent (CAP-001 to CAP-005). */
const HARDWARE = graphql(`
  query CatalogueHardware {
    capabilities {
      device {
        id
      }
      hardware {
        systemMemoryBytes
        dedicatedMemoryBytes
        freeDiskBytes
        backends {
          name
          usable
        }
      }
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
      shownOnce { variable label value }
    }
  }
`);

/** Task H288: the web interfaces of the machine, which a done apply adds for the ports that it publishes past the machine. */
const ADDRESSES = graphql(`
  query CatalogueAddresses($id: ID!) {
    device(id: $id) { webInterfaces { id label url } }
  }
`);

const APPLY = graphql(`
  query CatalogueInstallApply($id: ID!) {
    applicationApply(id: $id) { id applicationId deviceId state reason health }
  }
`);

export type CatalogueEntry = CatalogueEntriesQuery['catalogueEntries'][number];

export type CatalogueInstall = CatalogueInstallEntryMutation['installCatalogueEntry'];
/** A generated value that the hub shows one time to the person who installs (task H288). May be a secret: never logged. */
export type ShownValue = CatalogueInstall['shownOnce'][number];
/** A web interface of the machine: where to open an installed application. */
export interface WebAddress { readonly id: string; readonly label: string; readonly url: string }

export interface CatalogueCalls {
  overrides?(id: string): Promise<boolean>;
  plan(entryId: string, deviceId: string): Promise<HubResult<Plan>>;
  entries(): Promise<HubResult<readonly CatalogueEntry[]>>;
  install(entryId: string, deviceId: string, digest: string | null): Promise<HubResult<CatalogueInstall>>;
  apply(id: string): Promise<HubResult<ApplyStatus | null>>;
  addresses?(deviceId: string): Promise<HubResult<readonly WebAddress[]>>;
  /** HOST-060: the hardware of each machine that sent it, by the identifier of the device. */
  hardware?(): Promise<HubResult<ReadonlyMap<string, MachineHardware>>>;
}

type Sent = NonNullable<CatalogueHardwareQuery['capabilities'][number]['hardware']>;

/** A GPU that a model or an application can use: a usable CUDA or ROCm backend. */
function machineHardware(sent: Sent): MachineHardware {
  return {
    memoryBytes: sent.systemMemoryBytes,
    freeDiskBytes: sent.freeDiskBytes ?? null,
    videoMemoryBytes: sent.dedicatedMemoryBytes ?? null,
    gpu: sent.backends.some((backend) => backend.usable && (backend.name === 'cuda' || backend.name === 'rocm')),
  };
}

export function catalogueApi(hub: Pick<Hub, 'request'>): CatalogueCalls {
  return {
    overrides: overrideApi(hub).available,
    plan: (entryId, deviceId) => readPlan(hub, entryId, deviceId),
    entries: async () => {
      const result = await hub.request(CATALOGUE_ENTRIES, {});
      if (result.ok) return { ok: true, value: result.value.catalogueEntries };
      if (!needsNewerHub(result.error)) return result;
      const recipes = await hub.request(RECIPES, {});
      if (!recipes.ok) return recipes;
      return { ok: true, value: recipes.value.catalogueEntries.map((recipe) => ({ ...recipe, signIn: null })) };
    },
    install: async (entryId, deviceId, digest) => {
      const result = await hub.request(INSTALL, { entryId, deviceId, digest });
      return result.ok ? { ok: true, value: result.value.installCatalogueEntry } : result;
    },
    apply: async (id) => {
      const result = await hub.request(APPLY, { id });
      return result.ok ? { ok: true, value: result.value.applicationApply ?? null } : result;
    },
    addresses: async (id) => {
      const result = await hub.request(ADDRESSES, { id });
      return result.ok ? { ok: true, value: result.value.device?.webInterfaces ?? [] } : result;
    },
    hardware: async () => {
      const result = await hub.request(HARDWARE, {});
      if (!result.ok) return result;
      const sent = result.value.capabilities.flatMap(({ device, hardware }) => (hardware ? [[device.id, machineHardware(hardware)] as const] : []));
      return { ok: true, value: new Map(sent) };
    },
  };
}
