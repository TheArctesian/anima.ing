import { adoptedApi, type AdoptedCalls } from './adopted/api';
import { composeApplyApi, type ApplyCalls } from './compose/api';
import { historyApi, type HistoryCalls } from './history/api';
import { sourceApi, type SourceCalls } from './source/api';
import { configurationApi, type ConfigurationCalls } from './configuration/api';
import { removalApi, type RemovalCalls } from './removal/api';
import { skipsApi, type SkipCalls } from './skips/api';
import { catalogueUpdatesApi, type CatalogueUpdateCalls } from './catalogue-updates/api';
import { containerActionApi, type ContainerActionCalls } from '$lib/containers/action/api';
import type { SavedSetup } from './readiness/observations';
import { graphql } from '$lib/hub/generated';
import { containersApi, type Container, type ContainerCalls, type ContainerStorage, type ImageUpdate } from '$lib/containers/api';
import type { HostingMachinesQuery, MetricsSource, OperatingSystem } from '$lib/hub/generated/graphql';
import type { BarReadings } from '$lib/metrics/bars/bars';
import type { Hub, HubResult } from '$lib/hub/hub';

const MACHINES = graphql(`
  query HostingMachines($after: String, $diagnose: Boolean! = false) {
    devices(first: 100, after: $after) {
      pageInfo {
        hasNextPage
        endCursor
      }
      edges {
        node {
          id
          name
          status
          os
          host
          metricsSource
          metricsStale
          readings {
            ...CardReadings
          }
          ssh {
            enabled
            credentialStored @include(if: $diagnose)
            hostKey @include(if: $diagnose) { __typename }
          }
          work @include(if: $diagnose) {
            onAtMachine
            onInHub
            heldOffUntil
          }
        }
      }
    }
  }
`);

/** A machine of the hub that can hold containers: the hub reads Docker on it through SSH (HOST-001). */
export interface Machine {
  readonly id: string;
  readonly name: string;
  /** Enrolled Android with no separately configured SSH host. */
  readonly androidNode?: boolean;
  readonly linkAddress?: string;
  readonly address?: string;
  readonly platform?: string;
  /** The operating system of the Hub's device record, for setup diagnosis (H227). */
  readonly os?: OperatingSystem;
  /** The status of the device in the hub: Up, Down, Degraded, Maintenance or Unknown. */
  readonly state: HostingMachinesQuery['devices']['edges'][number]['node']['status'];
  /** HSE-017: where its metrics come from and the last of them, as the Devices list shows them; absent for the machine of a device page. */
  readonly metricsSource?: MetricsSource;
  readonly metricsStale?: boolean;
  readonly readings?: BarReadings | null;
  readonly setup?: SavedSetup;
  readonly work?: HostingMachinesQuery['devices']['edges'][number]['node']['work'];
}

/** What the section Applications asks of the hub (HSE-002). Each call reads the machine at that time; the hub keeps nothing. */
export interface HostingCalls {
  readonly actions: ContainerActionCalls;
  readonly apply: ApplyCalls;
  /** Task H59 (HSE-026): the removal of an application that Anima installed (task H6). */
  readonly removal: RemovalCalls;
  /** Task H20 (HOST-036): the result of each item of work of an application. */
  readonly history: HistoryCalls;
  readonly source?: SourceCalls;
  readonly configuration?: ConfigurationCalls;
  /** Task H16 (HOST-031): start, stop, restart or update of a Compose project adopted at the machine. */
  readonly adopted: AdoptedCalls;
  /** Task H319 (HOST-056): ignore one newer image, and take that back. */
  readonly skips?: SkipCalls;
  /** Tasks H317 and H320 (HOST-065, HOST-068): what the catalogue offers each application installed from it. */
  readonly catalogueUpdates?: CatalogueUpdateCalls;
  /** The SSH-enabled inventory, or the full device cohort for setup diagnosis. */
  machines(diagnose?: boolean, includeAndroid?: boolean): Promise<HubResult<readonly Machine[]>>;
  containers(machineId: string, includeUsage?: boolean): Promise<HubResult<readonly Container[]>>;
  /** HOST-021: whether a newer image exists for each container of one machine. */
  updates(machineId: string): Promise<HubResult<readonly ImageUpdate[]>>;
  /** HOST-001, HOST-017 and HOST-020: the log, details and networks of one machine. */
  machine(machineId: string): Pick<ContainerCalls, 'log' | 'detail' | 'networks'>;
  /** HOST-020 and HSE-015: the images and the volumes of one machine, with their sizes. */
  storage(machineId: string): Promise<HubResult<ContainerStorage>>;
}

function isAndroidNode(node: HostingMachinesQuery['devices']['edges'][number]['node']): boolean {
  return node.os === 'ANDROID' && node.metricsSource === 'DAEMON' && !node.ssh.enabled;
}

function includeMachine(node: HostingMachinesQuery['devices']['edges'][number]['node'], diagnose: boolean, android: boolean) {
  return diagnose || node.ssh.enabled || (android && isAndroidNode(node));
}

/** The calls of the section Applications: the device list of the hub, then the container calls of each machine (task H42). */
export function hostingApi(hub: Pick<Hub, 'request'>): HostingCalls {
  return {
    actions: containerActionApi(hub),
    apply: composeApplyApi(hub),
    removal: removalApi(hub),
    history: historyApi(hub),
    source: sourceApi(hub),
    configuration: configurationApi(hub),
    adopted: adoptedApi(hub),
    skips: skipsApi(hub),
    catalogueUpdates: catalogueUpdatesApi(hub),
    machines: async (diagnose = false, includeAndroid = false) => {
      const machines: Machine[] = [];
      let after: string | null = null;
      for (;;) {
        const result: HubResult<HostingMachinesQuery> = await hub.request(MACHINES, diagnose ? { after, diagnose } : { after });
        if (!result.ok) return result;
        const page: HostingMachinesQuery['devices'] = result.value.devices;
        for (const { node } of page.edges) if (includeMachine(node, diagnose, includeAndroid)) machines.push({
          id: node.id,
          name: node.name,
          state: node.status,
          ...(isAndroidNode(node) ? { androidNode: true, linkAddress: node.host } : {}),
          metricsSource: node.metricsSource,
          metricsStale: node.metricsStale,
          readings: node.readings,
          ...(diagnose ? {
            address: node.host,
            platform: { LINUX: 'Linux', WINDOWS: 'Windows', MACOS: 'macOS', IPADOS: 'iPadOS', ANDROID: 'Android', OTHER: 'Other' }[node.os],
            os: node.os,
            setup: { enabled: node.ssh.enabled, credentialStored: node.ssh.credentialStored ?? null,
              acceptedHostKey: node.ssh.hostKey === undefined ? null : node.ssh.hostKey !== null },
            work: node.work,
          } : {}),
        });
        if (!page.pageInfo.hasNextPage || page.pageInfo.endCursor == null) return { ok: true, value: machines };
        after = page.pageInfo.endCursor;
      }
    },
    containers: (machineId, includeUsage) => containersApi(hub, machineId).list(includeUsage),
    updates: (machineId) => containersApi(hub, machineId).updates(),
    machine: (machineId) => containersApi(hub, machineId),
    storage: (machineId) => containersApi(hub, machineId).storage(),
  };
}
