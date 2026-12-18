import { invoke, isTauri } from '@tauri-apps/api/core';
import { readInstalledChannel } from '$lib/updates/desktop.svelte';
import { linkFailure, readLink } from './shell';

export interface Access {
  readonly configured: boolean;
  readonly desktop: boolean;
  readonly macRdp?: boolean;
  readonly username: string;
  readonly selected: readonly number[];
  readonly listening: readonly number[];
  readonly ready: readonly number[];
  readonly open: readonly number[];
  readonly notes: readonly { readonly port: number; readonly message: string }[];
}

const record = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null;
const ports = (value: unknown): value is number[] => Array.isArray(value) && value.every((port) => [22, 3389, 5900].includes(port as number));

async function accessFailure(reason: unknown): Promise<never> {
  const failure = linkFailure(reason);
  if (failure.problem !== 'folder') throw new Error(failure.message);
  // A folder error can also mean a failed write on an already joined device.
  const link = await readLink();
  if (!link.ok) throw new Error(link.message);
  if (link.value.joined) throw new Error('The app could not access the device link folder.');
  const channel = await readInstalledChannel().catch(() => null);
  const app = channel === 'nightly' ? 'Anima.ing Nightly' : channel === 'stable' ? 'Anima.ing Stable' : 'this app';
  throw new Error(`This computer hasn’t joined a hub in ${app}. Choose “Join with an invite” on the welcome screen, then retry.`);
}

export async function localAccess(selected?: readonly number[], target?: number): Promise<Access | null> {
  if (!isTauri()) return null;
  const value: unknown = await invoke('link_access', selected === undefined ? {} : { ports: selected, target }).catch(accessFailure);
  if (!record(value) || typeof value.configured !== 'boolean' || typeof value.desktop !== 'boolean' || typeof value.username !== 'string' || !ports(value.selected) || !ports(value.open) || !ports(value.ready) || !ports(value.listening)) throw new Error('The app could not read remote access settings.');
  return { configured: value.configured, desktop: value.desktop, macRdp: value.macRdp === true, username: value.username, selected: value.selected, open: value.open, ready: value.ready, listening: value.listening, notes: readNotes(value.notes) };
}

function readNotes(value: unknown): Access['notes'] {
  if (!Array.isArray(value)) throw new Error('The app could not read setup progress.');
  const notes: { port: number; message: string }[] = [];
  for (const note of value) {
    if (!record(note) || typeof note.port !== 'number' || typeof note.message !== 'string') throw new Error('The app could not read setup progress.');
    notes.push({ port: note.port, message: note.message });
  }
  return notes;
}
