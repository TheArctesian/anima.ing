import { graphql } from '$lib/hub/generated';
import type { CodeAndroidEmulatorOffersQuery, CodeDeviceInventoryQuery, CodeDeviceLeasesQuery, DeviceLeaseStage } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const LEASES = graphql(`
  query CodeDeviceLeases {
    deviceLeases {
      id generation platform kind stage endsAt estimateSeconds
      nodeId displayName heldByCaller attention { kind reason } holder { kind displayName }
    }
  }
`);

const ANDROID_OFFERS = graphql(`
  query CodeAndroidEmulatorOffers {
    androidEmulatorOffers { runtimeId deviceTypeId expiresAt }
  }
`);

const INVENTORY = graphql(`
  query CodeDeviceInventory {
    capabilities {
      device { id name }
      os
      foundAt
      mobileTools {
        receivedAt
        apple {
          simulatorRuntimes { state entries { identifier version available } }
          deviceTypes { state entries { identifier } }
        }
        android {
          sdkPackages { state entries { path } }
          emulator { state }
        }
      }
    }
  }
`);

const REQUEST = graphql(`
  mutation CodeRequestSimulator($input: RequestDeviceLeaseInput!) {
    requestDeviceLease(input: $input) { id generation stage }
  }
`);

const RENEW = graphql(`
  mutation CodeRenewSimulator($id: ID!, $generation: Int!) {
    renewDeviceLease(id: $id, generation: $generation) { id generation stage }
  }
`);

const RELEASE = graphql(`
  mutation CodeReleaseSimulator($id: ID!, $generation: Int!) {
    releaseDeviceLease(id: $id, generation: $generation) { id generation stage }
  }
`);

const OPEN_SCREEN = graphql(`
  mutation CodeOpenDeviceScreen($id: ID!, $generation: Int!) {
    openDeviceLeaseScreen(id: $id, generation: $generation) { token tunnelPath }
  }
`);

export type AndroidEmulatorOffer = CodeAndroidEmulatorOffersQuery['androidEmulatorOffers'][number];

export type DeviceLease = CodeDeviceLeasesQuery['deviceLeases'][number];

interface Choice {
  readonly value: string;
  readonly label: string;
}

export interface SimulatorRuntime extends Choice {
  readonly devices: readonly Choice[];
}

const FRESH_MS = 25 * 60 * 60 * 1000;

export function simulatorRuntimes(inventory: CodeDeviceInventoryQuery, now: number): SimulatorRuntime[] {
  const runtimes = new Map<string, { version: string; devices: Set<string> }>();
  for (const { mobileTools } of inventory.capabilities) {
    if (mobileTools === null || !freshAt(mobileTools.receivedAt, now)) continue;
    const { simulatorRuntimes, deviceTypes } = mobileTools.apple;
    if (simulatorRuntimes.state !== 'READ' || deviceTypes.state !== 'READ') continue;
    const models = (deviceTypes.entries ?? []).filter(({ identifier }) => identifier.startsWith('com.apple.CoreSimulator.SimDeviceType.i'));
    for (const runtime of simulatorRuntimes.entries ?? []) {
      if (!runtime.available || !runtime.identifier.startsWith('com.apple.CoreSimulator.SimRuntime.iOS-')) continue;
      const selected = runtimes.get(runtime.identifier) ?? { version: runtime.version, devices: new Set<string>() };
      for (const model of models) selected.devices.add(model.identifier);
      if (selected.devices.size > 0) runtimes.set(runtime.identifier, selected);
    }
  }
  return [...runtimes].map(([value, runtime]) => ({
    value, label: `iOS ${runtime.version}`,
    devices: [...runtime.devices].sort().map((id) => ({ value: id, label: deviceModel(id) })),
  })).sort((a, b) => b.label.localeCompare(a.label, undefined, { numeric: true }));
}

interface AndroidImage extends Choice {
  readonly hosts: number;
}

const ANDROID_IMAGE = /^system-images;([A-Za-z0-9][A-Za-z0-9._-]{0,95});([A-Za-z0-9][A-Za-z0-9._-]{0,95});([A-Za-z0-9][A-Za-z0-9._-]{0,95})$/;

/** Installed images on supported hosts. K8 reports tooling, not lease readiness or AVD hardware profiles. */
export function androidImages(inventory: CodeDeviceInventoryQuery, now: number): AndroidImage[] {
  const images = new Map<string, { label: string; nodes: Set<string> }>();
  for (const { device, os, foundAt, mobileTools } of inventory.capabilities) {
    if (os !== 'linux' || mobileTools === null || !freshAt(foundAt, now) || !freshAt(mobileTools.receivedAt, now)) continue;
    const { sdkPackages, emulator } = mobileTools.android;
    if (sdkPackages.state !== 'READ' || emulator.state !== 'READ') continue;
    for (const { path } of sdkPackages.entries ?? []) {
      const label = androidImageLabel(path);
      if (label === undefined) continue;
      const image = images.get(path) ?? { label, nodes: new Set<string>() };
      image.nodes.add(device.id);
      images.set(path, image);
    }
  }
  return [...images].map(([value, image]) => ({ value, label: image.label, hosts: image.nodes.size }))
    .sort((left, right) => right.label.localeCompare(left.label, undefined, { numeric: true }));
}

export function androidImageLabel(value: string): string | undefined {
  const fields = ANDROID_IMAGE.exec(value);
  if (fields === null) return undefined;
  const [, platform, flavor, architecture] = fields;
  return [platform?.replace(/^android-/, 'Android '), flavor?.replaceAll('_', ' '), architecture].join(' · ');
}

export function offeredAndroidImages(offers: readonly AndroidEmulatorOffer[], now: number): SimulatorRuntime[] {
  const images = new Map<string, { label: string; devices: Set<string> }>();
  for (const offer of offers) {
    const label = androidImageLabel(offer.runtimeId);
    if (label === undefined || !(Date.parse(offer.expiresAt) > now)) continue;
    const image = images.get(offer.runtimeId) ?? { label, devices: new Set<string>() };
    image.devices.add(offer.deviceTypeId);
    images.set(offer.runtimeId, image);
  }
  return [...images].map(([value, image]) => ({
    value, label: image.label,
    devices: [...image.devices].sort().map((id) => ({ value: id, label: id.replaceAll('_', ' ') })),
  })).sort((left, right) => right.label.localeCompare(left.label, undefined, { numeric: true }));
}

function freshAt(received: string, now: number): boolean {
  const age = now - new Date(received).getTime();
  return Number.isFinite(age) && age >= 0 && age <= FRESH_MS;
}

function deviceModel(id: string): string {
  return id.replace('com.apple.CoreSimulator.SimDeviceType.', '').replaceAll('-', ' ');
}

export const STAGE: Readonly<Record<DeviceLeaseStage, string>> = {
  REQUESTED: 'Request received',
  QUEUED: 'Waiting for a worker',
  DOWNLOADING: 'Downloading',
  RECLAIMING: 'Cleaning up',
  PROVISIONING: 'Preparing',
  BOOTING: 'Starting',
  READY: 'Ready',
  RELEASING: 'Releasing',
  ENDED: 'Ended',
};

export function simulatorApi(hub: Hub) {
  return {
    list: () => hub.request(LEASES, {}),
    inventory: () => hub.request(INVENTORY, {}),
    androidOffers: () => hub.request(ANDROID_OFFERS, {}),
    requestAndroid: (requestId: string, runtimeId: string, deviceTypeId: string) => hub.request(REQUEST, {
      input: { requestId, platform: 'ANDROID', kind: 'EMULATOR', runtimeId, deviceTypeId },
    }),
    request: (requestId: string, runtimeId: string, deviceTypeId: string) => hub.request(REQUEST, {
      input: { requestId, platform: 'IOS', kind: 'SIMULATOR', runtimeId, deviceTypeId },
    }),
    renew: ({ id, generation }: DeviceLease) => hub.request(RENEW, { id, generation }),
    release: ({ id, generation }: DeviceLease) => hub.request(RELEASE, { id, generation }),
    openScreen: ({ id, generation }: Pick<DeviceLease, 'id' | 'generation'>) => hub.request(OPEN_SCREEN, { id, generation }),
  };
}
