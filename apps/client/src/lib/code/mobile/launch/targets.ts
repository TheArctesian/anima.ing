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
      names[id] = view.rows.flatMap((row) => row.phase !== 'deleted' && row.phoneProject ? [row.phoneProject] : []);
      return { device: id, name };
    }));
    for (const item of batch) if (item) result.push({ ...item, program: 'codex' }, { ...item, program: 'claude_code' });
  }
  const offline = listed.value.filter((item) => item.status === 'DOWN' && item.metricsSource === 'DAEMON'
    && ['LINUX', 'WINDOWS', 'MACOS'].includes(item.os ?? ''));
  return { nodes: result, projects: names, offline };
}

function sameProject(a: StartTarget, b: StartTarget) {
  return a.device === b.device && a.project === b.project && a.program === b.program;
}

// Keep the enrollment directory first. Separate explicitly offered projects
// on the same computer by their full paths, never by their display names.
export function projectRoots(targets: readonly StartTarget[]): StartTarget[] {
  const roots = targets.filter((item) => item.folder.startsWith('/') && item.folder.length > 1
    && !targets.some((other) => sameProject(item, other) && item.folder.startsWith(other.folder + '/')));
  return roots.sort((a, b) => Number(dedicated(b)) - Number(dedicated(a)));
}

/** Only a live offer in the same account project and provider can be a parent. */
export function locations(targets: readonly StartTarget[], selected: StartTarget | null): StartTarget[] {
  if (!selected) return [];
  const matches = targets.filter((item) => item.device === selected.device
    && item.project === selected.project && item.program === selected.program);
  const root = projectRoots(matches).find((item) => item.folder === selected.folder
    || selected.folder.startsWith(item.folder + '/'));
  if (!root) return [];
  const children = matches.filter((item) => {
    if (!item.folder.startsWith(root.folder + '/')) return false;
    const parts = item.folder.slice(root.folder.length + 1).split('/');
    return parts.length < 8 && parts.every((part) => /^[\p{L}\p{N}][\p{L}\p{N} ._-]{0,79}$/u.test(part));
  });
  return [root, ...children];
}

export function preferredNode(nodes: readonly Destination[], key: string | null) {
  if (!key) return undefined;
  try {
    const saved = JSON.parse(key) as Partial<Destination> | null;
    return nodes.find((item) => item.device === saved?.device && item.program === saved.program);
  } catch {
    return undefined;
  }
}

export function childNames(targets: readonly StartTarget[], selected: StartTarget | null) {
  if (!selected) return [];
  return targets.filter((item) => item.device === selected.device && item.program === selected.program
    && item.project === selected.project && item.folder.slice(0, item.folder.lastIndexOf('/')) === selected.folder)
    .map((item) => item.folder.slice(selected.folder.length + 1));
}

// Navigation is an index over exact offers. An intermediate folder
// never becomes a selectable project just because it has children.
export function branches(rows: readonly StartTarget[], path: string) {
  const prefix = path + '/';
  const children = new Set<string>();
  for (const { folder } of rows) {
    if (!folder.startsWith(prefix)) continue;
    const name = folder.slice(prefix.length).split('/')[0];
    if (name && name !== '.' && name !== '..') children.add(prefix + name);
  }
  return [...children].sort((a, b) => a.localeCompare(b));
}
