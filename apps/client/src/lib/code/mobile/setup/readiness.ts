import type { Hub } from '$lib/hub/hub';
import { botsApi } from '../../bots/api';
import { nodeCodeApi } from '../../nodes/api';
import { inventory } from '../../nodes/workspace/records';
import { remoteCodeApi } from '../api';

export async function readiness(hub: Hub, device: string, linux: boolean) {
  const providers = botsApi(hub);
  const [offers, managed, codex, claude] = await Promise.all([
    remoteCodeApi(hub).targets(),
    linux ? nodeCodeApi(hub).workspaceInventory(device) : null,
    providers.sources('codex'), providers.sources('claude_code'),
  ]);
  const targets = offers.ok ? offers.value.filter((target) => target.device === device) : [];
  const node = managed?.ok ? inventory(managed.value.managedNodeWorkspaces, device) : null;
  const programs = [codex, claude].map((reply, index) => {
    const program = index === 0 ? 'codex' : 'claude_code';
    const source = reply.ok ? reply.value.find((item) => item.deviceId === device && item.program === program) : null;
    const signed = source?.state === 'SIGNED_IN';
    return {
      name: index === 0 ? 'Codex' : 'Claude',
      offered: targets.some((item) => item.program === program),
      signIn: signed ? (source.copy === 'PERMITTED' ? 'Signed in · sharing allowed' : 'Signed in') : 'No confirmed sign-in',
    };
  });
  return {
    programs,
    ready: targets.length > 0 || node?.available === true,
    unknown: !offers.ok || (managed !== null && !managed.ok),
    folders: new Set(targets.map((item) => item.folder)).size,
    running: node?.rows.filter((row) => row.phase === 'running').length,
    capacity: node?.capacity,
  };
}
