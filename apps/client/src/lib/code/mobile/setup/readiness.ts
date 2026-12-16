import type { Hub } from '$lib/hub/hub';
import { botsApi } from '../../bots/api';
import { nodeCodeApi } from '../../nodes/api';
import { workspaces, type Workspace } from '../../nodes/receipts';
import { fitsCapacity, inventory, type Inventory } from '../../nodes/workspace/records';
import { codeConnection, remoteCodeApi } from '../api';

export async function readiness(hub: Hub, device: string, linux: boolean) {
  const providers = botsApi(hub);
  const [offers, managed, codex, claude, sessions, channel] = await Promise.all([
    remoteCodeApi(hub).targets(),
    linux ? nodeCodeApi(hub).workspaceInventory(device) : null,
    providers.sources('codex'), providers.sources('claude_code'),
    linux ? nodeCodeApi(hub).workspaces(device) : null,
    codeConnection(hub, device),
  ]);
  const targets = offers.ok ? offers.value.filter((target) => target.device === device && Date.parse(target.expiresAt) > Date.now()) : [];
  const node = managed?.ok ? inventory(managed.value.managedNodeWorkspaces, device) : null;
  const active = sessions?.ok ? workspaces(sessions.value.managedCodeWorkspaces) : null;
  const programs = [codex, claude].map((reply, index) => {
    const program = index === 0 ? 'codex' : 'claude_code';
    const source = reply.ok ? reply.value.find((item) => item.deviceId === device && item.program === program) : null;
    const signed = source?.state === 'SIGNED_IN';
    return {
      name: index === 0 ? 'Codex' : 'Claude',
      sources: reply.ok ? reply.value.filter((item) => item.deviceId !== device && item.program === program
        && item.state === 'SIGNED_IN' && item.copy === 'PERMITTED').length : null,
      offered: channel?.fresh !== false && targets.some((item) => item.program === program),
      signIn: signed ? (source.copy === 'PERMITTED' ? 'Signed in · sharing allowed' : 'Signed in') : 'No confirmed sign-in',
    };
  });
  return {
    programs, channel,
    ...runner(node, active, targets.length > 0 && channel?.fresh !== false),
    unknown: !offers.ok || (managed !== null && !managed.ok),
    folders: new Set(targets.map((item) => item.folder)).size,
  };
}

function runner(node: Inventory | null, active: Workspace[] | null, native: boolean) {
  const room = canCreate(node);
  const managed = node?.available === true;
  const enabled = active?.some((item) => item.enabled && item.ready) === true;
  return {
    ready: native || (managed && (room || enabled)),
    managed,
    room,
    sessions: active?.filter((row) => row.session && !row.session.pending).length,
    projects: node?.rows.flatMap((row) => row.phoneProject && row.phase !== 'deleted' ? [row.phoneProject.name] : []) ?? [],
    running: node?.rows.filter((row) => row.phase === 'running').length,
    capacity: node?.capacity,
  };
}

function canCreate(node: Inventory | null): boolean {
  if (!node?.capacity) return false;
  return fitsCapacity(node.capacity, { kind: 'prepare', storage_bytes: 2 ** 31 })
    && fitsCapacity(node.capacity, { kind: 'start', generation: 1, memory_bytes: 2 ** 30, cpu_millis: 500, tasks: 256 });
}
