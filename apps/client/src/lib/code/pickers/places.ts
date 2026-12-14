/**
 * The places where a run of a bot or a new session goes (THR-264, THR-291, THR-293): any device, the hub, this
 * computer or a node of the hub. Pure: the devices, the state of the runner of the hub and the offers come in.
 */
import type { OperatingSystem, Status } from '$lib/hub/generated/graphql';

/** The ID of a place that is not a node: a device ID is a UUID, so it is never one of these words. */
export const ANY_DEVICE = 'any';
export const THE_HUB = 'hub';
export const THIS_COMPUTER = 'here';

/** A device of the hub, as the pickers read it. */
export interface PlaceDevice {
  readonly id: string;
  readonly name: string;
  readonly os: OperatingSystem;
  readonly status: Status;
}

export type PlaceKind = 'any' | 'hub' | 'here' | 'node';

/** One row of the picker "Runs on". */
export interface PlaceEntry {
  readonly id: string;
  readonly kind: PlaceKind;
  readonly name: string;
  readonly os: OperatingSystem | null;
  /** The quiet words at the end of the row, or under the name of "Any device". */
  readonly note: string;
  /** The state dot: a node that is down, or a hub whose runner is not ready, is not up. */
  readonly up: boolean;
  readonly choosable: boolean;
}

export interface PlaceFacts {
  /** This computer, for a start of a session that runs here; null in the form of a bot. */
  readonly here?: { readonly name: string; readonly os: OperatingSystem } | null;
  /** The runner of the hub is ready; null when the hub did not say. */
  readonly hubReady: boolean | null;
  /** The nodes that offered a folder for this program and repository; null: none is asked yet, so each node that is up may be chosen. */
  readonly offered?: ReadonlySet<string> | null;
}

/** A folder that a node offered (TH33), with the repository that it holds when the list names several. */
export interface NodeFolder {
  readonly path: string;
  readonly note?: string;
}

export const ANY_DEVICE_NOTE = 'The hub picks the least busy of these';

function nodeEntry(device: PlaceDevice, offered: ReadonlySet<string> | null): PlaceEntry {
  const up = device.status !== 'DOWN';
  const offers = offered === null || offered.has(device.id);
  const note = !up ? 'Down' : offers ? 'Up' : 'No folder of this repository';
  return { id: device.id, kind: 'node', name: device.name, os: device.os, note, up, choosable: up && offers };
}

/**
 * The rows of the picker: any device first, then this computer, the hub, the nodes that can be chosen and the others,
 * each group by name. The device that has the name of this computer is this computer, so it is not listed twice.
 */
export function placeEntries(devices: readonly PlaceDevice[], facts: PlaceFacts): readonly PlaceEntry[] {
  const here = facts.here ?? null;
  const self = here?.name.toLowerCase() ?? null;
  const nodes = devices
    .filter((device) => device.name.toLowerCase() !== self)
    .map((device) => nodeEntry(device, facts.offered ?? null))
    .sort((a, b) => Number(b.choosable) - Number(a.choosable) || a.name.localeCompare(b.name));
  const hubNote = facts.hubReady === null ? '' : facts.hubReady ? 'Ready' : 'Not ready';
  return [
    { id: ANY_DEVICE, kind: 'any', name: 'Any device', os: null, note: ANY_DEVICE_NOTE, up: true, choosable: true },
    ...(here === null ? [] : [{ id: THIS_COMPUTER, kind: 'here' as const, name: 'This computer', os: here.os, note: here.name, up: true, choosable: true }]),
    { id: THE_HUB, kind: 'hub', name: 'The hub', os: null, note: hubNote, up: facts.hubReady !== false, choosable: true },
    ...nodes,
  ];
}

/** The words of the place `id` on its chip: "Any device", "The hub", "This computer" or the name of the node. */
export function placeWords(id: string, names: ReadonlyMap<string, string>): string {
  if (id === ANY_DEVICE) return 'Any device';
  if (id === THE_HUB) return 'The hub';
  if (id === THIS_COMPUTER) return 'This computer';
  return names.get(id) ?? 'A node';
}

/** A node is any place that is not any device, the hub or this computer. */
export function isNode(id: string): boolean {
  return id !== ANY_DEVICE && id !== THE_HUB && id !== THIS_COMPUTER;
}
