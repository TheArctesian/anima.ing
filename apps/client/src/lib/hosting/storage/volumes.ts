import type { Container, ContainerStorage, ContainerVolume } from '$lib/containers/api';
import type { Tone } from '$lib/containers/rows';
import { imageName, usedBy } from '$lib/containers/storage/rows';
import { statusLabel } from '$lib/devices/card/card';
import type { Machine } from '../api';
import { MACHINE_TONES } from '../list';
import { byGreatest, matches, type Choice, type Pill } from '../toolbar/toolbar';
import { reportedUnused } from './api';

/** HSE-021: all volumes, or the volumes that no container uses. */
export type VolumeShow = 'all' | 'not-used' | 'volumes' | 'images';

export type VolumeSort = 'name' | 'size';

export const VOLUME_SORTS: readonly Choice<VolumeSort>[] = [
  { value: 'name', label: 'Name' },
  { value: 'size', label: 'Size' },
];

export interface VolumeNarrowing {
  readonly search: string;
  /** The identifier of one machine, or empty for all. */
  readonly machine: string;
  readonly show: VolumeShow;
  readonly sort: VolumeSort;
}

/** What the hub has answered for the volumes of one machine, as the store keeps it. */
export interface VolumePlace extends Machine {
  readonly status: 'loading' | 'ready' | 'failed';
  /** Why the volumes did not load, in the hub's words; empty when they did. */
  readonly problem: string;
  readonly volumes: readonly ContainerVolume[];
  readonly images: readonly ContainerStorage['images'][number][];
  /** Docker's own usage totals and reclaimable estimates (HOST-020, H104). */
  readonly usage: readonly ContainerStorage['usage'][number][];
  readonly containers: readonly Container[];
}

/** One volume (HSE-015): its name, what uses it and its size as Docker writes it. */
export interface VolumeRow {
  readonly image?: VolumePlace['images'][number];
  readonly key: string;
  readonly name: string;
  readonly usedBy: string;
  readonly size: string;
  /** The driver when it is not Docker's own `local`: the volume is then kept somewhere else. */
  readonly driver: string;
  /** No container uses the volume: the row is marked. */
  readonly unused: boolean;
}

/** The volumes of one machine (HSE-015, grouped as HSE-002): its header, then its rows. */
export interface VolumeGroup {
  readonly id: string;
  readonly name: string;
  readonly state: string;
  readonly tone: Tone;
  readonly status: VolumePlace['status'];
  readonly problem: string;
  /** The volume count, with unused volumes when there are any. */
  readonly summary: string;
  readonly images: VolumePlace['images'];
  readonly usage: VolumePlace['usage'];
  readonly rows: readonly VolumeRow[];
  /** The machine was read and has no volume. */
  readonly empty: boolean;
}

/** HSE-015: the volumes of each machine, the machines by name, narrowed by a part of the name of a volume or of what uses it. */
export function volumeGroups(places: readonly VolumePlace[], narrowing: VolumeNarrowing, volumesOnly = false): readonly VolumeGroup[] {
  const words = narrowing.search.trim();
  const kept = (row: VolumeRow): boolean => visible(row, narrowing.show) && matches(words, row.name, row.usedBy);
  return [...places]
    .filter((place) => narrowing.machine === '' || place.id === narrowing.machine)
    .sort((a, b) => a.name.localeCompare(b.name))
    .map((place) => {
      const rows = place.volumes.map((volume) => volumeRow(place, volume));
      const images = volumesOnly ? [] : place.images.map((image) => imageRow(place, image));
      return {
        id: place.id,
        name: place.name,
        state: statusLabel(place.state),
        tone: MACHINE_TONES[place.state],
        status: place.status,
        problem: place.problem,
        summary: place.status === 'ready' ? summary(rows) : '',
        images: place.images,
        usage: place.usage,
        rows: sorted([...rows, ...images].filter(kept), narrowing.sort),
        empty: place.status === 'ready' && rows.length === 0,
      };
    })
    .filter((group) => group.rows.length > 0 || (words === '' && narrowing.show === 'all'));
}

function visible(row: VolumeRow, show: VolumeShow): boolean {
  if (show === 'not-used') return row.unused;
  if (show === 'images') return !!row.image;
  return show === 'all' || !row.image;
}

function imageRow(place: VolumePlace, image: VolumePlace['images'][number]): VolumeRow {
  const names = [...new Set(image.containers)];
  const count = image.containerCount;
  return {
    key: JSON.stringify([place.id, image.id, image.repository, image.tag]),
    name: imageName(image), image, size: image.size, driver: '',
    usedBy: count != null && count < names.length ? 'Reports disagree' : usedBy(count, names),
    unused: reportedUnused(image),
  };
}

/** The pills of Storage, with the volumes of all machines. */
export function volumePills(places: readonly VolumePlace[], volumesOnly = false, selected: VolumeShow = 'all'): readonly Pill<VolumeShow>[] {
  const volumes = places.flatMap((place) => place.volumes);
  const images = volumesOnly ? [] : places.flatMap((place) => place.images);
  const resources = [...volumes, ...images];
  const options: Pill<VolumeShow>[] = images.length === 0 && selected !== 'images' && selected !== 'volumes' ? [] : [
    { value: 'volumes', label: 'Volumes', count: volumes.length },
    { value: 'images', label: 'Images', count: images.length },
  ];
  return [
    { value: 'all', label: 'All', count: resources.length },
    ...options,
    { value: 'not-used', label: 'Not used', count: resources.filter(reportedUnused).length },
  ];
}

function sorted(rows: readonly VolumeRow[], sort: VolumeSort): readonly VolumeRow[] {
  return sort === 'size' ? byGreatest(rows, (row) => sizeBytes(row.size), (row) => row.name) : rows.toSorted((a, b) => a.name.localeCompare(b.name));
}

const UNITS: Readonly<Record<string, number>> = { B: 1, KB: 1e3, MB: 1e6, GB: 1e9, TB: 1e12, KIB: 1024, MIB: 1024 ** 2, GIB: 1024 ** 3, TIB: 1024 ** 4 };

/** The bytes of a size as Docker writes it ("39.6GB", "512kB"), or null when it gives none ("N/A"). */
export function sizeBytes(size: string): number | null {
  const match = /^(\d+(?:\.\d+)?)\s*([a-z]+)$/i.exec(size.trim());
  const unit = match === null ? undefined : UNITS[(match[2] ?? '').toUpperCase()];
  const result = match === null || unit === undefined ? NaN : Number(match[1]) * unit;
  return Number.isFinite(result) ? result : null;
}

function volumeRow(place: VolumePlace, volume: ContainerVolume): VolumeRow {
  const names = [...new Set(volume.containers)];
  const labels = [...new Set(names.map((name) => place.containers.find((container) => container.name === name)?.composeProject ?? name))];
  const count = volume.containerCount;
  const labelCount = count == null ? null : labels.length + Math.max(count - names.length, 0);
  const used = count != null && count < names.length ? 'Reports disagree' : usedBy(labelCount, labels);
  return { key: `${place.id}/${volume.name}`, name: volume.name, usedBy: used, size: volume.size, driver: volume.driver === 'local' ? '' : volume.driver, unused: reportedUnused(volume) };
}

function summary(rows: readonly VolumeRow[]): string {
  const unused = rows.filter((row) => row.unused).length;
  const all = `${String(rows.length)} ${rows.length === 1 ? 'volume' : 'volumes'}`;
  return unused === 0 ? all : `${all}, ${String(unused)} not used`;
}
