import type { DeviceWrite } from './api';

/**
 * A write that can change what the list shows, by any client, `anima`, an agent or the hub: a device or a site
 * (DEVICE), a check or a maintenance window by a person or an agent. The checks of the hub itself write CHECK events
 * for a new status, which `deviceStatusChanged` already gives (DEV-002).
 */
export function changesList(write: DeviceWrite): boolean {
  if (write.source === 'DEVICE') return true;
  const byPerson = write.actorKind === 'USER' || write.actorKind === 'AGENT';
  return byPerson && (write.source === 'CHECK' || write.source === 'HUB');
}

/** Only a DEVICE write changes the tags or the sites: they are fields of a device, and a site is added as a device write. */
export function changesFilters(write: DeviceWrite): boolean {
  return write.source === 'DEVICE';
}
