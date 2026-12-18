import { spanish } from './spanish';

const english = {
  loading: 'Loading locations…',
  offline: 'The hub could not load locations. Check the connection and hub version.',
  missing: 'No location report for this device.',
  manual: 'Manual pin',
  automatic: 'Automatic location',
  expired: 'Preview expired. Waiting for an update.',
  inherited: 'Inherited position. This device did not measure it. The hub matched signed observations on the same physical network.',
  permission: 'Check location permission on the reporting device.',
  allow: 'Allow automatic location',
  explain: 'Turning this off deletes automatic reports and stops sharing. Manual pins stay in place. Public IP estimates can follow a VPN.',
  share: 'Share measured positions with devices on the same trusted network',
  explainSharing: 'The hub can use this position to place nearby devices. Sharing enables local network discovery. A phone may ask for permission. Turning sharing off stops discovery.',
  shared: 'Network sharing on',
  private: 'Network sharing off',
  failed: 'The hub could not save this setting.',
  clear: 'Remove pin and use automatic location',
  review: 'Review manual pins',
  clearSelected: 'Remove selected pins',
  needsPreview: 'Each pin needs a current automatic position before removal.',
  rejected: 'Could not remove the pins. Check the current positions and try again.',
  cleared: 'Pins removed. The map now uses automatic locations.',
  pinRequired: 'Use the pin removal control to switch to automatic location.',
  last: 'Last known',
  lastMember: 'Includes a last-known position',
  approximate: 'Approximate location',
  noDevices: 'No mapped devices',
  status: {
    current: 'Current', assigned: 'Assigned',
    'last-known': 'Last known',
    waiting: 'Waiting for a position.',
    unsupported: 'This version cannot report location. Upgrade the device daemon.',
    unavailable: 'Location unavailable.',
    disabled: 'Automatic location is off.',
    withdrawn: 'Location permission withdrawn.',
  },
  sources: {
    system: 'System location', gps: 'GPS', cloud: 'Cloud region', network: 'Public IP estimate',
    verified_site: 'Assigned site', inherited: 'Trusted network',
  },
  confidence: { high: 'High confidence', medium: 'Medium confidence', low: 'Low confidence', unknown: 'Confidence unknown' },
};

export const words: typeof english = typeof navigator !== 'undefined' && navigator.language.split('-')[0] === 'es'
  ? spanish : english;

export function describe(labels: Readonly<Record<string, string>>, value: string): string {
  return Object.hasOwn(labels, value) ? labels[value] ?? value : value;
}

export function coordinates(latitude: number, longitude: number): string {
  const degrees = new Intl.NumberFormat(undefined, { maximumFractionDigits: 5, style: 'unit', unit: 'degree' });
  return [degrees.format(latitude), degrees.format(longitude)].join(' / ');
}

export function uncertainty(metres: number): string {
  const large = metres >= 1000;
  const distance = new Intl.NumberFormat(undefined, {
    style: 'unit', unit: large ? 'kilometer' : 'meter', maximumFractionDigits: large ? 1 : 0, roundingMode: 'ceil',
  });
  return distance.format(large ? metres / 1000 : metres);
}
