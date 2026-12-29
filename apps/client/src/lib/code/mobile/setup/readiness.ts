import type { Hub } from '$lib/hub/hub';
import { botsApi } from '../../bots/api';
import { nodeCodeApi } from '../../nodes/api';
import { workspaces, type Workspace } from '../../nodes/receipts';
import { phoneStart } from '../../nodes/workspace/host/memory';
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
    renewals: active?.filter((item) => item.enabled && item.ready && item.session && item.sharing?.[item.session.program]?.available === false).length,
    sessions: active?.filter((row) => row.session && !row.session.pending).length,
    projects: node?.rows.flatMap((row) => row.phoneProject && row.phase !== 'deleted' ? [row.phoneProject.name] : []) ?? [],
    running: node?.rows.filter((row) => row.phase === 'running').length,
    capacity: node?.capacity,
  };
}

function canCreate(node: Inventory | null): boolean {
  if (!node?.capacity) return false;
  return fitsCapacity(node.capacity, { kind: 'prepare', storage_bytes: 2 ** 31 })
    && fitsCapacity(node.capacity, phoneStart(node.capacity, 1));
}

export function runnerStatus(state: Awaited<ReturnType<typeof readiness>>, flags: {
  windows: boolean; offline: boolean; daemon: boolean; stale: boolean; updating: boolean;
}): string {
  if (flags.updating) return 'OS update in progress. Check update status before starting work.';
  if (flags.offline && !state.channel?.fresh && !state.managed) return 'Computer offline. Check power and network, then reconnect.';
  if (!flags.daemon && !state.ready) return 'Set up enrollment to make this computer available.';
  if (state.ready) return 'Runner available';
  if (flags.windows) return 'This version of Anima for Windows does not offer a native Code runner. Choose another computer in Code.';
  if (flags.stale) return 'Reports are overdue. Open Anima on this computer and check the connection.';
  if (state.unknown) return 'Could not verify access. Check your Anima sign-in.';
  if (state.managed) return 'Connected. Check workspace capacity and permissions.';
  if (state.channel?.fresh) return 'Code is connected. Check the installed providers and share a project folder on this computer.';
  return 'No runner available. Check remote Code access and the installed app version.';
}
