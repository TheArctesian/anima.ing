import type { Hub } from '$lib/hub/hub';
import type { StartTarget } from '../api';
import type { Destination } from '../../nodes/workspace/phone';
import { nodeCodeApi, readInboxNodes } from '../../nodes/api';
import { inventory, type PhoneLabel } from '../../nodes/workspace/records';

export function dedicated(target: StartTarget): boolean {
  return /^Anima-Workspaces(?:-\d+)?$/.test(target.folder.split('/').at(-1) ?? '');
}

export function targetKey({ device, project, folder, program }: StartTarget): string {
  return JSON.stringify([device, project, folder, program]);
}

export async function discover(hub: Hub) {

  const listed = await readInboxNodes(hub);
  if (!listed.ok) return { nodes: [], projects: {}, offline: [] };
  const managed = nodeCodeApi(hub);
  const online = listed.value.filter((item) => item.os === 'LINUX' && item.status === 'UP');
  const result: Destination[] = [];
  const names: Record<string, PhoneLabel[]> = {};
  for (let i = 0; i < online.length; i += 4) {
    const batch = await Promise.all(online.slice(i, i + 4).map(async ({ id, name }) => {
      const reply = await managed.workspaceInventory(id);
      const view = reply.ok ? inventory(reply.value.managedNodeWorkspaces, id) : null;
      if (!view?.available) return null;
      names[id] = view.rows.flatMap((row) => row.phoneProject ? [row.phoneProject] : []);
      return { device: id, name };
    }));
    for (const item of batch) if (item) result.push({ ...item, program: 'codex' }, { ...item, program: 'claude_code' });
  }
  const offline = listed.value.filter((item) => item.status === 'DOWN' && item.metricsSource === 'DAEMON'
    && ['LINUX', 'WINDOWS', 'MACOS'].includes(item.os ?? ''));
  return { nodes: result, projects: names, offline };
}
