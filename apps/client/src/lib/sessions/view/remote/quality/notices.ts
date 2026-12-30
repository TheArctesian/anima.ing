// The fixed texts of the two quality notices: "connection unstable" (RA-070) and the relayed path (TRL-005).
// The relay name comes from the link or the VPN and is shown as text only.
import type { SessionRoute } from '../../../quality/api';

/** Anima's VPN (Headscale) gives its nodes these ranges (deploy/headscale/config/config.yaml). */
const VPN_RANGES = '100.64.0.0/10 or fd7a:115c:a1e0::/48';
/** The device link gives its devices this range (link/devices/address.go). */
const LINK_RANGE = 'fd41:4e49:4d41::/48';

const UNSTABLE_TITLE = 'The connection is unstable';
export const UNSTABLE = 'The session stays open.';
export const UNSTABLE_AT_LOW = 'The session stays open and already uses Low. Check the network of this computer and of the device.';
export const UNSTABLE_AT_LOW_RELAYED = 'The session stays open and already uses Low. It goes through a relay: see what to check.';
const RELAYED = 'It can be slow.';
export const USE_LOW = 'Use Low';
export const WHAT_TO_CHECK = 'What to check';
export const HIDE_CHECKS = 'Hide what to check';

export type QualityNotice =
  | { readonly kind: 'unstable'; readonly title: string; readonly line: string; readonly offerLow: boolean; readonly offerChecks: boolean }
  | { readonly kind: 'relayed'; readonly title: string; readonly line: string };

export function relayedNotice(route: SessionRoute | undefined): QualityNotice {
  const relay = route?.relay;
  const title = relay === undefined || relay === '' ? 'This session goes through a relay' : `This session goes through the relay ${relay}`;
  return { kind: 'relayed', title, line: RELAYED };
}

/** What to check on a relayed path, for the network that carries it; the ranges are those of that network. */
export function relayedChecks(route: SessionRoute | undefined): readonly string[] {
  const ranges = route?.network === 'LINK' ? `${LINK_RANGE}, or the UDP traffic of the link` : route?.network === 'VPN' ? VPN_RANGES : `${VPN_RANGES}, ${LINK_RANGE}, or the UDP traffic of the link`;
  return [
    `A different VPN or proxy program that takes ${ranges}.`,
    'A firewall that blocks UDP.',
    'A network with no IPv6.',
    'Two computers that are both behind a strict NAT.',
  ];
}

/** At Low, the notice offers Low no more: it sends the person to the path (TailRemote overlay.js, an idea only). */
export function unstableNotice(atLow: boolean, route: SessionRoute | undefined, lowOffered: boolean): QualityNotice {
  if (!atLow) return { kind: 'unstable', title: UNSTABLE_TITLE, line: UNSTABLE, offerLow: lowOffered, offerChecks: false };
  const relayed = route?.path === 'RELAYED';
  return { kind: 'unstable', title: UNSTABLE_TITLE, line: relayed ? UNSTABLE_AT_LOW_RELAYED : UNSTABLE_AT_LOW, offerLow: false, offerChecks: relayed };
}
