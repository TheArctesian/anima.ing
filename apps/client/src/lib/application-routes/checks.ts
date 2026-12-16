import type { ApplicationRouteWait } from '$lib/hub/generated/graphql';
import type { ApplicationRoute } from './api';
import { certificateStatus, isStream, proofStatus, type Status } from './route';

export interface RouteCheck extends Status {
  readonly title: string;
}

export interface DnsRecord {
  readonly type: 'TXT' | 'CNAME' | 'A';
  readonly name: string;
  readonly valueLabel: string;
  readonly value: string | null;
}

const ORDER: readonly ApplicationRouteWait[] = ['PROOF', 'MACHINE_CONSENT', 'APPLICATION_RECORD', 'CERTIFICATE'];

function waitsAt(route: Pick<ApplicationRoute, 'waitsFor'>): number {
  return route.waitsFor === null ? ORDER.length : ORDER.indexOf(route.waitsFor);
}

/** The hub keeps no field for the record of the application: its state follows from the step the route waits for. */
function recordCheck(route: ApplicationRoute): RouteCheck {
  const at = waitsAt(route);
  const title = 'Record of the application';
  if (at > 2) return { title, label: 'Recorded', tone: 'up', detail: 'The hub knows the application on this device and port.' };
  if (at === 2) return { title, label: 'Waits', tone: 'unknown', detail: 'The Hub has not verified the application on this machine and port.' };
  return { title, label: 'Not checked yet', tone: 'unknown', detail: 'The hub checks it after the steps above.' };
}

export function routeChecks(route: ApplicationRoute, device: string, now: Date, locale?: string): RouteCheck[] {
  const proof = proofStatus(route);
  const consent: RouteCheck = route.machineConsent
    ? { title: 'Consent at the machine', label: 'Given', tone: 'up', detail: `${device} lets the hub reach this port.` }
    : route.access === 'PRIVATE'
      ? // R-390: a private route needs only the approval of the person who adds it.
        { title: 'Consent at the machine', label: 'Not needed while the route is private', tone: 'up', detail: `Private access is limited to your Anima network. Public access requires approval on ${device}.` }
      : { title: 'Consent at the machine', label: 'Not given', tone: 'unknown', detail: `Public access requires approval on ${device}. This screen cannot grant it.` };
  const dns = route.proofRecordName === null ? 'The name points at this hub' : 'The name is proven';
  const checks: RouteCheck[] = [{ title: route.proof === 'PROVEN' ? dns : 'DNS proof', ...proof }, consent, recordCheck(route)];
  if (!isStream(route.kind)) {
    const certificate = certificateStatus(route, now, locale);
    checks.push({ title: 'Certificate', ...certificate, label: certificate.tone === 'up' ? 'Valid' : certificate.label });
  }
  return checks;
}

/** The API gives neither the front door's address nor a self-hosted hub's public address, so those records have no value. */
export function dnsRecords(route: Pick<ApplicationRoute, 'name' | 'proofRecordName' | 'proofRecordValue'>): DnsRecord[] {
  if (route.proofRecordName === null) return [{ type: 'A', name: route.name, valueLabel: 'Address', value: null }];
  return [
    { type: 'TXT', name: route.proofRecordName, valueLabel: 'Value', value: route.proofRecordValue },
    { type: 'CNAME', name: route.name, valueLabel: 'Target', value: null },
  ];
}

/** The consent at the machine comes first. */
export function makePublicRefusal(route: Pick<ApplicationRoute, 'machineConsent' | 'port'>, device: string): string {
  if (!route.machineConsent) {
    return `Consent at ${device} is not given. ${route.port === null ? 'Public access' : `Public access to port ${String(route.port)}`} requires separate approval on the machine. This screen cannot grant it.`;
  }
  return 'This Hub cannot change an existing route to public.';
}

export function removalBody(route: ApplicationRoute, to: { readonly head: string; readonly detail: string }): string {
  const reach = route.access === 'PUBLIC' ? 'the internet' : 'the devices of your Anima network';
  const ends = route.kind === 'REDIRECT'
    ? `${route.name} loses its redirect to ${redirectDestination(route.redirectTo)?.host ?? 'its destination'}`
    : `${route.name} loses its route to ${to.head.replace(/^On /, '')}, ${to.detail}`;
  return `${ends}, for ${reach}. You cannot undo this.`;
}

function redirectDestination(value: string | null): URL | undefined {
  if (value === null) return undefined;
  try {
    const url = new URL(value);
    return url.protocol === 'https:' ? url : undefined;
  } catch {
    return undefined;
  }
}

/** Uses only links in the current route inventory. A redirect itself only serves this Hub's HTTPS listener. */
export function removalLinks(route: ApplicationRoute, routes: readonly ApplicationRoute[]): readonly string[] {
  if (isStream(route.kind)) return [];
  return routes.flatMap((each) => {
    if (each.kind !== 'REDIRECT' || each.id === route.id) return [];
    const destination = redirectDestination(each.redirectTo);
    return destination?.hostname === route.name && destination.port === '' ? [each.name] : [];
  }).toSorted();
}

export function removalDetails(route: ApplicationRoute, routes: readonly ApplicationRoute[], device: string): readonly string[] {
  const lines = [
    `Application ${route.applicationId} stays on ${device} with its data. DNS and tunnel configuration stay in place.`,
    route.certificateNotAfter === null
      ? 'This route’s traffic history goes with the route.'
      : 'The Hub also removes this route’s stored certificate, key and traffic history.',
  ];
  const inbound = removalLinks(route, routes);
  if (inbound.length > 0) {
    const listed = inbound.slice(0, 3).join(', ');
    const more = inbound.length > 3 ? ` and ${String(inbound.length - 3)} more` : '';
    lines.push(`Redirects in this inventory that point here: ${listed}${more}. Those redirects stay registered.`);
  }
  return lines;
}

/** Only the Hub determines serving state. Missing evidence never authorizes a new check. */
export function nextStep(route: ApplicationRoute): string {
  switch (route.waitsFor) {
    case 'PROOF':
      if (route.proof === 'PROVEN') return 'The Hub still reports a proof hold. Refresh the route list to check for a change.';
      return route.proof === 'LOST'
        ? 'Compare the DNS guidance below with your DNS provider, then check ownership again.'
        : 'Review the DNS records below. Check ownership once the records have propagated.';
    case 'MACHINE_CONSENT':
      return route.access === 'PRIVATE' || route.machineConsent
        ? 'The Hub still reports a consent hold. Refresh the route list to check for a change.'
        : 'Public access needs separate approval on the target machine. Checking DNS cannot grant it.';
    case 'APPLICATION_RECORD':
      return 'Review the application, machine and published port. The Hub has not verified this target.';
    case 'CERTIFICATE':
      return 'Review the certificate status below. DNS proof alone does not establish HTTPS.';
    case null:
      return 'The Hub reports this route is serving. Traffic totals do not measure application health.';
  }
}
