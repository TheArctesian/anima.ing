import { graphql } from '$lib/hub/generated';
import type { HostingDaemonVersionQuery, HostingMachineToolsQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const TOOLS = graphql(`
  query HostingMachineTools {
    capabilities {
      device { id }
      foundAt
      os
      tools { name usable version reason }
    }
  }
`);

export type ToolProbe = HostingMachineToolsQuery['capabilities'][number];

export function machineToolProbe(hub: Pick<Hub, 'request'>): (id: string) => Promise<HubResult<ToolProbe | null>> {
  return async (id) => {
    const result = await hub.request(TOOLS, {});
    if (!result.ok) return result;
    const reported = result.value.capabilities.find((row) => row.device.id === id);
    if (reported === undefined) return { ok: true, value: null };
    return { ok: true, value: { ...reported, tools: reported.tools.filter((tool) => tool.name === 'docker' || tool.name === 'podman' || tool.name === 'proot') } };
  };
}

// R-122 is a separate read so older Hubs can still answer the ordinary inventory.
const VERSION = graphql(`
  query HostingDaemonVersion($id: ID!) {
    device(id: $id) { id metricsSource metricsStale daemonVersion daemonNeed }
  }
`);

export type VersionReport = HostingDaemonVersionQuery['device'];

export function machineVersion(hub: Pick<Hub, 'request'>): (id: string) => Promise<HubResult<VersionReport>> {
  return async (id) => {
    const result = await hub.request(VERSION, { id });
    if (!result.ok) return result;
    const report = result.value.device;
    return { ok: true, value: report?.id === id ? report : null };
  };
}
