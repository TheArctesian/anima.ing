import { BUILDS, LIBRARY, PROJECTS, SETTINGS, VPN, type NavDestination } from '$lib/nav/nav';

/** A page that a phone opens from Extensions, because the phone bar has no place for it (MOB-010). */
export interface PhonePage extends NavDestination {
  /** The section of the page, or nothing. */
  readonly hash: string;
}

export interface PhonePagesShown {
  readonly projects: boolean;
  readonly library: boolean;
  /** Only a narrow window of the desktop app has the builder (BLD-080). */
  readonly builds: boolean;
  /** Only a narrow window of the desktop app has the page of System VPN. */
  readonly systemVpn: boolean;
  /** A hub that Anima.ing hosts has no VPN (R-222). */
  readonly hubVpn: boolean;
}

const HUB_VPN: PhonePage = { href: SETTINGS.href, hash: '#settings-vpn', label: 'Hub VPN', icon: 'carbon:connect' };

const at = (page: NavDestination): PhonePage => ({ ...page, hash: '' });

export function phonePages(shown: PhonePagesShown): readonly PhonePage[] {
  return [
    ...(shown.projects ? [at(PROJECTS)] : []),
    ...(shown.library ? [at(LIBRARY)] : []),
    ...(shown.builds ? [at(BUILDS)] : []),
    ...(shown.systemVpn ? [at(VPN)] : []),
    ...(shown.hubVpn ? [HUB_VPN] : []),
  ];
}
