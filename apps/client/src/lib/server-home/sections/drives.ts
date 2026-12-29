import type { StorageDrive } from '$lib/metrics/api';
import { LEGACY_IOS_DISK_MOUNT } from '$lib/metrics/storage/storage';
import { MOST, type Disk, type Drives, type Space } from '../home';

type Mount = StorageDrive['mounts'][number];

/** Anima OS keeps its data under `/persist`; its `/` is read-only and says nothing about free space. */
const SYSTEM_MOUNTS = ['/persist', '/'] as const;

/** Null when the hub knows no drive. The hub has no drive health and no data volumes, so both stay unknown. */
export function drives(storage: readonly StorageDrive[]): Drives | null {
  const mounts = storage.flatMap((drive) => drive.mounts);
  const system = SYSTEM_MOUNTS.map((path) => mounts.find((mount) => mount.path === path)).find((mount) => mount !== undefined);
  const disks = storage.filter((drive) => drive.name !== null && drive.name !== LEGACY_IOS_DISK_MOUNT).map(disk);
  if (system === undefined && disks.length === 0) return null;
  return { system: space(system), volumes: null, disks: disks.slice(0, MOST.drives), more: Math.max(0, disks.length - MOST.drives) };
}

function disk(drive: StorageDrive): Disk {
  return { name: drive.name ?? '', kind: drive.kind?.toLowerCase() ?? null, bytes: drive.sizeBytes, mounted: drive.mounted, health: 'unknown', temperature: null };
}

function space(mount: Mount | undefined): Space {
  const used = mount?.usedBytes ?? null;
  const total = mount?.sizeBytes ?? null;
  return { used, total, available: used !== null && total !== null && total >= used ? total - used : null };
}
