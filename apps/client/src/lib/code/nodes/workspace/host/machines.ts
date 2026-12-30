import { devicesApi } from '$lib/devices/client';
import type { Hub, HubResult } from '$lib/hub/hub';
import { readInboxNodes, type InboxNode } from '../../api';

/** A computer of the hub, and whether it can hold managed workspaces: only Anima OS can; `null` while its system is not known. */
export interface Machine {
  readonly id: string;
  readonly name: string;
  readonly hosts?: boolean | null;
}

/** Whether a computer can hold managed workspaces, by the system it reported. */
export function canHost(node: Pick<InboxNode, 'os' | 'distribution'> | undefined): boolean | null {
  if (node?.distribution === 'anima') return true;
  if (node?.distribution != null || node?.os === 'MACOS' || node?.os === 'WINDOWS') return false;
  return null;
}

/** The enrolled computers. Their systems come from a second read; when that one fails, no computer is ruled out. */
export async function readMachines(hub: Hub): Promise<HubResult<readonly Machine[]>> {
  const [hosts, nodes] = await Promise.all([devicesApi(hub).deviceHosts(), readInboxNodes(hub)]);
  if (!hosts.ok) return hosts;
  const known = new Map(nodes.ok ? nodes.value.map((node) => [node.id, node] as const) : []);
  return { ok: true, value: hosts.value.map(({ id, name }) => ({ id, name, hosts: canHost(known.get(id)) })) };
}

/** The computer to show first when nothing else says which: one that can hold a workspace. */
export function firstMachine(machines: readonly Machine[]): Machine | undefined {
  return machines.find(({ hosts }) => hosts === true) ?? machines.find(({ hosts }) => hosts == null) ?? machines[0];
}

/** Why `machine` holds no managed workspaces, and what works instead; `null` when it can hold them. */
export function notHostWords(machine: Machine | undefined, machines: readonly Machine[]): string | null {
  if (machine?.hosts !== false) return null;
  const preferred = firstMachine(machines);
  let other = 'No computer on this hub runs Anima OS yet';
  if (preferred?.hosts === true) other = 'Choose an Anima OS computer above';
  else if (preferred && preferred.hosts == null) other = 'Check another computer above';
  return `Managed workspaces need Anima OS, and ${machine.name} runs another system. ${other}, or start the session on ${machine.name} itself: it then shows in the Code inbox.`;
}
