import type { OperatingSystem } from '$lib/hub/generated/graphql';
import type { IconName } from '$lib/icons/icons';
import { distribution as named } from './distribution';

/** Each logo has its name in words, so the logo never stands alone (UI-003, UI-015). */
const SYSTEMS: Record<OperatingSystem, { readonly icon: IconName; readonly label: string }> = {
  LINUX: { icon: 'simple-icons:linux', label: 'Linux' },
  MACOS: { icon: 'simple-icons:apple', label: 'macOS' },
  WINDOWS: { icon: 'simple-icons:windows', label: 'Windows' },
  IPADOS: { icon: 'simple-icons:apple', label: 'iPadOS' },
  ANDROID: { icon: 'carbon:mobile', label: 'Android' },
  OTHER: { icon: 'carbon:screen', label: 'Other OS' },
};

function distro(os: OperatingSystem, distribution: string | null | undefined) {
  return os === 'LINUX' ? named(distribution) : null;
}

/** The distribution's logo when the hub read one (DEV-016), else the system's. */
export function osIcon(os: OperatingSystem, distribution?: string | null): IconName {
  return distro(os, distribution)?.icon ?? SYSTEMS[os].icon;
}

export function osLabel(os: OperatingSystem, distribution?: string | null): string {
  return distro(os, distribution)?.label ?? SYSTEMS[os].label;
}

/** Enrolled phones and tablets can report OTHER. A reported Linux ID always wins over a display name. */
export function deviceMark(os: OperatingSystem, distribution?: string | null, device?: { kind: string; name: string }): { icon: IconName; label: string } {
  if (os === 'ANDROID' && device?.kind === 'tablet') return { icon: 'carbon:tablet', label: 'Android' };
  if (os === 'OTHER' && device?.kind === 'phone') return { icon: 'carbon:mobile', label: 'Phone' };
  if (os === 'IPADOS' || (os === 'OTHER' && device?.kind === 'tablet')) {
    return { icon: 'carbon:tablet', label: os === 'IPADOS' ? 'iPadOS' : 'Tablet' };
  }
  const id = distribution ?? device?.name.trim().toLowerCase();
  return { icon: osIcon(os, id), label: osLabel(os, id) };
}
