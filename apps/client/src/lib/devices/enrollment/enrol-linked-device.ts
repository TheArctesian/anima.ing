import { uniqueLinkDevice } from '$lib/desktop/link/identity';
import type { DeviceLinkStatus, LinkResult } from '$lib/desktop/link/shell';
import { LINK_SITE } from '$lib/devices/form/site';
import type { OperatingSystem } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import { activeLinkKey } from '$lib/link/devices';
import { comparable, enrolAtAddress, type DeviceEnrolment, type ThisComputerParts } from '$lib/hosted/this-computer';

export interface LinkedDeviceParts extends Omit<ThisComputerParts, 'device' | 'linkDevices'> {
  readonly link: () => Promise<LinkResult<DeviceLinkStatus>>;
  readonly linkDevices: () => Promise<HubResult<readonly { readonly key: string; readonly address: string; readonly name?: string }[]>>;
  readonly enableMetrics?: (address: string) => Promise<boolean>;
}

interface DeviceIdentity {
  readonly name: string;
  readonly kind: string;
  readonly os?: OperatingSystem;
  readonly invitedKey?: string;
}

async function add(origin: string, parts: LinkedDeviceParts, device: DeviceIdentity): Promise<DeviceEnrolment> {
  const local = await parts.link();
  if (!local.ok) return 'failed';
  const publicKey = activeLinkKey(origin, local.value);
  if (publicKey === undefined) return 'not-linked';
  if (device.invitedKey !== undefined && device.invitedKey !== publicKey) return 'not-linked';
  const linked = await parts.linkDevices();
  if (!linked.ok) return 'failed';
  const linkedDevice = uniqueLinkDevice(linked.value, publicKey);
  if (!linkedDevice) return 'not-linked';
  const host = comparable(linkedDevice.address);
  const name = (device.invitedKey !== undefined || parts.enableMetrics !== undefined ? linkedDevice.name : undefined) || device.name;
  const key = JSON.stringify([origin, publicKey, host]);
  const pending = adding.get(key);
  if (pending) return pending;
  const task = addAtLinkAddress(parts, device, name, linkedDevice.address).finally(() => adding.delete(key));
  adding.set(key, task);
  return task;
}

async function addAtLinkAddress(parts: LinkedDeviceParts, device: DeviceIdentity, name: string, host: string): Promise<DeviceEnrolment> {
  const result = await enrolAtAddress(parts, LINK_SITE, { name, kind: device.kind, host, os: device.os ?? 'OTHER', tags: [], metricsSource: 'NONE', addDefaultCheck: false });
  if (result === 'failed' || parts.enableMetrics === undefined) return result;
  return await parts.enableMetrics(host) ? result : 'metrics-failed';
}

const adding = new Map<string, Promise<DeviceEnrolment>>();

export function enrolLinkedDevice(origin: string, parts: LinkedDeviceParts, device: DeviceIdentity): Promise<DeviceEnrolment> {
  return add(origin, parts, device).catch((): DeviceEnrolment => 'failed');
}
