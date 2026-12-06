import { expect, it } from 'vitest';
import type { CodeDeviceInventoryQuery, MobileInventoryState } from '$lib/hub/generated/graphql';
import { androidImages, offeredAndroidImages } from './api';

const NOW = Date.parse('2026-12-05T22:50:00Z');
const FRESH = new Date(NOW).toISOString();
const OLD = new Date(NOW - 26 * 60 * 60 * 1000).toISOString();
const IMAGE = 'system-images;android-36;google_apis;x86_64';
const BETA = 'system-images;android-Beta;google_apis;arm64-v8a';

function report(id: string, paths: readonly string[], overrides: {
  readonly os?: string;
  readonly foundAt?: string;
  readonly receivedAt?: string;
  readonly emulator?: MobileInventoryState;
  readonly sdk?: MobileInventoryState;
} = {}): CodeDeviceInventoryQuery['capabilities'][number] {
  const { os = 'linux', foundAt = FRESH, receivedAt = FRESH, emulator = 'READ', sdk = 'READ' } = overrides;
  return {
    device: { id, name: id },
    os,
    foundAt,
    mobileTools: {
      receivedAt,
      apple: {
        simulatorRuntimes: { state: 'MISSING', entries: null },
        deviceTypes: { state: 'MISSING', entries: null },
      },
      android: {
        emulator: { state: emulator },
        sdkPackages: { state: sdk, entries: paths.map((path) => ({ path })) },
      },
    },
  };
}

it('lists only current installed Android images from enrolled Linux reports with a readable emulator', () => {
  const inventory: CodeDeviceInventoryQuery = {
    capabilities: [
      report('linux-one', [IMAGE, IMAGE, 'platforms;android-36', 'system-images;android-36;bare']),
      report('linux-two', [IMAGE]),
      report('mac', [BETA], { os: 'macos' }),
      report('stale-tooling', [BETA], { receivedAt: OLD }),
      report('stale-inventory', [BETA], { foundAt: OLD }),
      report('emulator-failed', [BETA], { emulator: 'TIMED_OUT' }),
      report('sdk-failed', [BETA], { sdk: 'INVALID_OUTPUT' }),
    ],
  };
  expect(androidImages(inventory, NOW)).toEqual([
    { value: IMAGE, label: 'Android 36 · google apis · x86_64', hosts: 2 },
  ]);
});


it('offers only hardware profiles paired with each unexpired image', () => {
  const until = new Date(NOW + 90_000).toISOString();
  const choices = offeredAndroidImages([
    { runtimeId: IMAGE, deviceTypeId: 'pixel_6', expiresAt: until },
    { runtimeId: IMAGE, deviceTypeId: 'expired_pixel', expiresAt: FRESH },
    { runtimeId: BETA, deviceTypeId: 'pixel_8', expiresAt: until },
    { runtimeId: BETA, deviceTypeId: 'invalid_expiry', expiresAt: 'unknown' },
  ], NOW);
  expect(choices.map(({ value, devices }) => [value, devices.map((device) => device.value)]))
    .toEqual(expect.arrayContaining([[BETA, ['pixel_8']], [IMAGE, ['pixel_6']]]));
});
