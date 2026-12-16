import type { CardDevice } from '../../api';

export const categories = {
  cloud: { label: 'Cloud server', icon: 'carbon:network-enterprise' },
  server: { label: 'Local server', icon: 'carbon:data-base' },
  workstation: { label: 'Workstation', icon: 'carbon:screen' },
  mobile: { label: 'Mobile', icon: 'carbon:mobile' },
} as const;

export type Category = keyof typeof categories;
type Machine = Pick<CardDevice, 'kind' | 'os' | 'tags' | 'host' | 'batteries'>;

export function isHub(device: Machine): boolean {
  return device.kind === 'hub' || device.host === 'localhost';
}

export function classify(device: Machine, source?: string | null, override?: string | null): Category {
  if (override && Object.hasOwn(categories, override)) return override as Category;
  const hints = [device.kind, ...device.tags].map((value) => value.toLowerCase());
  const has = (...values: string[]): boolean => values.some((value) => hints.includes(value));
  if (source === 'cloud' || has('cloud', 'vps', 'aws', 'azure', 'gcp', 'cloud server')) return 'cloud';
  if (has('local server', 'home server', 'nas')) return 'server';
  if (has('phone', 'tablet') || device.os === 'ANDROID' || device.os === 'IPADOS') return 'mobile';
  if (has('workstation', 'laptop', 'desktop', 'personal') || device.batteries.length ||
    device.os === 'MACOS' || device.os === 'WINDOWS') return 'workstation';
  return 'server';
}
