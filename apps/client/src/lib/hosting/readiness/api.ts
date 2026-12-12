import { graphql } from '$lib/hub/generated';
import type { HostingMachineToolsQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const TOOLS = graphql(`
  query HostingMachineTools {
    capabilities {
      device { id }
      foundAt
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
