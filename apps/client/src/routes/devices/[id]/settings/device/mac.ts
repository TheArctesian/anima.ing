import type { MacAddressSource } from '$lib/hub/generated/graphql';

/** The muted line of the MAC address setting: what it is for, and where the saved address came from (RA-075). */
export function macAbout(source: MacAddressSource | null | undefined): string {
  switch (source) {
    case 'REPORTED':
      return "Reported by this device's daemon. Used to wake the device.";
    case 'TYPED':
      return 'Typed in these settings. Used to wake the device.';
    default:
      return 'Optional. Used to wake the device.';
  }
}
