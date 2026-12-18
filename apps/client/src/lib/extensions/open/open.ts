import { LIBRARY, LOGS, PROJECTS, SETTINGS, type NavDestination } from '$lib/nav/nav';

/** A page that a phone opens from Extensions, because the phone bar has no place for it (MOB-010). */
export interface PhonePage extends NavDestination {
  /** The section of the page: the VPN is a section of Settings. */
  readonly hash: string;
}

export interface PhonePagesShown {
  readonly projects: boolean;
  readonly library: boolean;
  /** A hub that Anima.ing hosts has no VPN (R-222). */
  readonly vpn: boolean;
}

const VPN: PhonePage = { href: SETTINGS.href, hash: '#settings-vpn', label: 'VPN', icon: 'carbon:connect' };

/** The pages of the extensions that are on, then the VPN, then the logs (MOB-010, MOB-013). */
export function phonePages(shown: PhonePagesShown): readonly PhonePage[] {
  return [
    ...(shown.projects ? [{ ...PROJECTS, hash: '' }] : []),
    ...(shown.library ? [{ ...LIBRARY, hash: '' }] : []),
    ...(shown.vpn ? [VPN] : []),
    { ...LOGS, hash: '' },
  ];
}
