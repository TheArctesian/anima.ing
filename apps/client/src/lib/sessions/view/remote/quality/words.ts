// The fixed words of the session quality (RA-067): each number with its source, and the text for "Copy details".
// The relay name is the only text that is not fixed; it comes from the link or the VPN and is shown as text.
import type { QualityNumbers } from '../../../tunnel/quality/meter';
import type { SessionRoute } from '../../../quality/api';
import type { HubReason, SessionWay } from '../../../direct/way';

export interface QualityLine {
  readonly label: string;
  /** The number with its unit, or Unknown. */
  readonly value: string;
  /** Who measured it. */
  readonly source: string;
}

const UNKNOWN = 'Unknown';
const CLIENT = 'this computer';
const GATEWAY = "Anima's gateway";

/** Why a session goes through the hub (K4 Section 15.1). */
const HUB_REASON: Readonly<Record<HubReason, string>> = {
  CLIENT_NOT_ON_LINK: 'this computer does not use the link',
  DEVICE_NOT_ON_LINK: 'the device is not on the link',
  SAME_DEVICE: 'the device is this computer',
  SETTINGS: 'sound, microphone, shared drive and wake need the hub',
  RESTRICTED: 'the hub applies the rules of this session',
  NOT_SUPPORTED: 'the hub or the device does not support direct',
  NOT_ANSWERED: 'the device did not answer in time',
  NO_LINK: 'only the desktop app can go direct',
  NO_PATH: 'no direct network path',
};

function wayLine(way: SessionWay): QualityLine {
  const label = 'Connection';
  if (way.kind === 'direct') return { label, value: 'Direct', source: 'this computer to the device' };
  return { label, value: 'Through the hub', source: HUB_REASON[way.reason] };
}

function ms(value: number | undefined): string {
  return value === undefined ? UNKNOWN : `${String(Math.round(value))} ms`;
}

function perSecond(value: number | undefined): string {
  return value === undefined ? UNKNOWN : `${String(Math.round(value))} per second`;
}

/** Bytes each second in decimal units, as a network speed is given. */
export function rateText(bytes: number | undefined): string {
  if (bytes === undefined) return UNKNOWN;
  if (bytes >= 1_000_000) return `${(bytes / 1_000_000).toFixed(1)} MB/s`;
  if (bytes >= 1_000) return `${(bytes / 1_000).toFixed(1)} kB/s`;
  return `${String(Math.round(bytes))} B/s`;
}

function networkName(route: SessionRoute | undefined): string {
  if (route?.network === 'LINK') return 'the link';
  if (route?.network === 'VPN') return 'the VPN';
  return 'the hub';
}

export function pathText(route: SessionRoute | undefined): string {
  if (route?.path === 'DIRECT') return 'Direct';
  if (route?.path !== 'RELAYED') return UNKNOWN;
  return route.relay === undefined || route.relay === '' ? 'Relayed' : `Relayed through ${route.relay}`;
}

/** The numbers in a fixed order, each with its source. A direct session has no part between the hub and the device. */
export function qualityLines(numbers: QualityNumbers, route: SessionRoute | undefined, way?: SessionWay): readonly QualityLine[] {
  const direct = way?.kind === 'direct';
  return [
    ...(way === undefined ? [] : [wayLine(way)]),
    { label: direct ? 'Round trip to the device' : 'Round trip to the hub', value: ms(numbers.hubRoundTripMs), source: CLIENT },
    { label: 'Round trip of the frames', value: ms(numbers.gatewayRoundTripMs), source: GATEWAY },
    { label: 'Drawing lag', value: ms(numbers.processingLagMs), source: GATEWAY },
    ...(direct ? [] : [{ label: 'Round trip to the device', value: ms(route?.deviceRoundTripMs), source: 'the link' }]),
    { label: 'Frames', value: perSecond(numbers.framesPerSecond), source: CLIENT },
    { label: 'Dropped frames', value: perSecond(numbers.droppedFramesPerSecond), source: CLIENT },
    { label: 'Received', value: rateText(numbers.bytesPerSecond), source: CLIENT },
    ...(direct ? [] : [{ label: 'Path from the hub', value: pathText(route), source: networkName(route) }]),
  ];
}

/** One line for each number, for a "Copy details" text (TRL-009): `label: value (source)`. */
export function qualityDetails(numbers: QualityNumbers, route: SessionRoute | undefined, way?: SessionWay): string {
  return qualityLines(numbers, route, way)
    .map((line) => `${line.label}: ${line.value} (${line.source})`)
    .join('\n');
}
