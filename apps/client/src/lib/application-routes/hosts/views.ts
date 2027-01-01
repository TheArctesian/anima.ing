import type { ApplicationRoute } from '../api';
import { certificateGroups, certificateStatus, isStream, deviceName, type Tone } from '../route';

/** The lists of the page. `domains` holds no routes. */
export type RouteView = 'hosts' | 'domains' | 'redirects' | 'streams' | 'certificates';
export type ListView = Exclude<RouteView, 'domains'>;

export const VIEW_TITLES: Readonly<Record<RouteView, string>> = {
  hosts: 'Hosts',
  domains: 'Domains',
  redirects: 'Redirects',
  streams: 'Streams',
  certificates: 'Certificates',
};

const HOLDS: Readonly<Record<ListView, (route: ApplicationRoute) => boolean>> = {
  hosts: (route) => route.kind === 'WEB',
  redirects: (route) => route.kind === 'REDIRECT',
  streams: (route) => isStream(route.kind),
  certificates: (route) => !isStream(route.kind),
};

export const inView = (routes: readonly ApplicationRoute[], view: RouteView): readonly ApplicationRoute[] =>
  view === 'domains' ? [] : routes.filter(HOLDS[view]);

export function viewOf(route: ApplicationRoute): ListView {
  if (route.kind === 'WEB') return 'hosts';
  return route.kind === 'REDIRECT' ? 'redirects' : 'streams';
}

/** The certificates that end first come first. */
export const inOrder = (routes: readonly ApplicationRoute[], view: RouteView, now: Date): readonly ApplicationRoute[] =>
  view === 'certificates' ? certificateGroups(routes, now).flatMap((group) => group.routes) : routes;

export interface Destination {
  readonly text: string;
  readonly detail: string;
}

export function destination(route: ApplicationRoute, names: ReadonlyMap<string, string>): Destination {
  if (route.kind === 'REDIRECT') return { text: route.redirectTo ?? '', detail: '' };
  const scheme = { WEB: 'http', TCP_STREAM: 'tcp', UDP_STREAM: 'udp' }[route.kind];
  const detail = route.listenPort === null ? '' : `From port ${String(route.listenPort)} of the hub`;
  return { text: `${scheme}://${names.get(route.deviceId) ?? deviceName(route, names)}:${String(route.port ?? '')}`, detail };
}

export interface CertificateCell {
  readonly head: string;
  readonly detail: string;
  readonly tone: Tone;
}

/** The hub does not say who issued a certificate, so this names no issuer. */
export function certificateCell(route: ApplicationRoute, now: Date, locale?: string): CertificateCell {
  if (isStream(route.kind)) return { head: 'None', detail: '', tone: 'unknown' };
  const status = certificateStatus(route, now, locale);
  if (status.tone === 'unknown') return { head: 'Not issued yet', detail: '', tone: 'unknown' };
  if (status.tone === 'up') return { head: 'Valid', detail: status.detail.replace(/\.$/u, ''), tone: 'up' };
  return { head: status.label, detail: status.detail.replace(/\.$/u, ''), tone: status.tone };
}
