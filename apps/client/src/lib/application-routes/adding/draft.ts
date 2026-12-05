import type { ApplicationRouteAccess, ApplicationRouteInput, ApplicationRouteKind } from '$lib/hub/generated/graphql';
import { isStream } from '../route';
import type { RecordedPort, RouteTarget, Transport } from './targets';

/** What the person has chosen so far in Add a route (mockup routes, Frames 2 and 4). */
export interface Draft {
  readonly kind: ApplicationRouteKind;
  readonly access: ApplicationRouteAccess;
  /** The key of the chosen application on its machine, or empty. */
  readonly target: string;
  /** The chosen port of that application, or null. */
  readonly port: number | null;
  readonly name: string;
  /** The port of the hub of a stream, as typed. */
  readonly listenPort: string;
  /** A protocol of the fixed list, or empty. */
  readonly protocol: string;
  readonly redirectTo: string;
}

/** A new route is private unless the person makes it public (Section 16.4). */
export const EMPTY_DRAFT: Draft = { kind: 'WEB', access: 'PRIVATE', target: '', port: null, name: '', listenPort: '', protocol: '', redirectTo: '' };

export const KIND_CHOICES: readonly { readonly kind: ApplicationRouteKind; readonly label: string; readonly line: string }[] = [
  { kind: 'WEB', label: 'Web', line: 'HTTPS by name, with a certificate' },
  { kind: 'REDIRECT', label: 'Redirect', line: 'A name that you proved, to an https:// address' },
  { kind: 'TCP_STREAM', label: 'TCP stream', line: 'A port of the hub to a port of the application' },
  { kind: 'UDP_STREAM', label: 'UDP stream', line: 'The same for UDP; not through the link' },
];

/** The fixed list of the protocols of a public stream, as the hub keeps it (`kinds.rs`). */
const PROTOCOLS: Record<Transport, readonly string[]> = {
  tcp: ['imaps', 'pop3s', 'smtps', 'ldaps', 'xmpps'],
  udp: ['openvpn', 'wireguard'],
};

export function transportOf(kind: ApplicationRouteKind): Transport {
  return kind === 'UDP_STREAM' ? 'udp' : 'tcp';
}

export function protocols(kind: ApplicationRouteKind): readonly string[] {
  return isStream(kind) ? PROTOCOLS[transportOf(kind)] : [];
}

/** Why a kind cannot be chosen on this hub, or null. A hosted hub has no streams (OD-HOST-47). */
export function kindOff(kind: ApplicationRouteKind, hosted: boolean): string | null {
  if (!hosted || !isStream(kind)) return null;
  return 'Needs a hub that you host: the front door of a hosted hub has no address of its own for this hub yet.';
}

/** The ports of an application that a route of this kind may go to: web and TCP to TCP, UDP to UDP; a redirect to none. */
export function portsFor(target: RouteTarget, kind: ApplicationRouteKind): RecordedPort[] {
  if (kind === 'REDIRECT') return [];
  return target.ports.filter((each) => each.transport === transportOf(kind));
}

/** The draft after a change of the kind: a port, a protocol or a port of the hub that the kind does not take is dropped. */
export function withKind(draft: Draft, kind: ApplicationRouteKind): Draft {
  const keepsPort = kind !== 'REDIRECT' && transportOf(kind) === transportOf(draft.kind) && draft.kind !== 'REDIRECT';
  return {
    ...draft,
    kind,
    port: keepsPort ? draft.port : null,
    protocol: protocols(kind).includes(draft.protocol) ? draft.protocol : '',
    listenPort: isStream(kind) ? draft.listenPort : '',
  };
}

const PORT = /^\d{1,5}$/;

/** The first thing that the draft still lacks, in the order of the form; null when the hub may be asked. The hub checks the rest. */
export function missing(draft: Draft, targets: readonly RouteTarget[]): string | null {
  const target = targets.find((each) => each.key === draft.target);
  if (target === undefined) return 'Choose an application.';
  if (draft.kind !== 'REDIRECT' && draft.port === null) return 'Choose a port of the application.';
  if (draft.name.trim() === '') return 'Type a name.';
  if (draft.kind === 'REDIRECT' && !draft.redirectTo.trim().startsWith('https://')) return 'Type an https:// address to redirect to.';
  if (isStream(draft.kind) && !PORT.test(draft.listenPort.trim())) return 'Type the port of the hub.';
  if (isStream(draft.kind) && draft.access === 'PUBLIC' && draft.protocol === '') return 'A public stream needs a protocol.';
  return null;
}

/** The input of addApplicationRoute: only the fields of the kind. Call it when `missing` is null. */
export function routeInput(draft: Draft, target: RouteTarget): ApplicationRouteInput {
  const stream = isStream(draft.kind);
  return {
    name: draft.name.trim().toLowerCase(),
    applicationId: target.applicationId,
    deviceId: target.deviceId,
    kind: draft.kind,
    access: draft.access,
    port: draft.kind === 'REDIRECT' ? null : draft.port,
    listenPort: stream ? Number(draft.listenPort.trim()) : null,
    protocol: stream && draft.protocol !== '' ? draft.protocol : null,
    redirectTo: draft.kind === 'REDIRECT' ? draft.redirectTo.trim() : null,
  };
}

/** One choice of the list of applications: an application with one of its ports, or with none for a redirect. */
export interface TargetChoice {
  readonly key: string;
  readonly target: RouteTarget;
  readonly port: number | null;
  readonly line: string;
}

/** The choices of the list for this kind; an application with no port of the kind is left out. */
export function targetChoices(targets: readonly RouteTarget[], kind: ApplicationRouteKind): TargetChoice[] {
  if (kind === 'REDIRECT') return targets.map((target) => ({ key: target.key, target, port: null, line: target.machine }));
  const transport = transportOf(kind).toUpperCase();
  return targets.flatMap((target) =>
    portsFor(target, kind).map(({ port }) => ({ key: `${target.key}:${String(port)}`, target, port, line: `${target.machine} · ${transport} port ${String(port)}` })),
  );
}
