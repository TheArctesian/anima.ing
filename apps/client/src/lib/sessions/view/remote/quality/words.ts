// The fixed words of the session quality (RA-067): each number with its source, and the text for "Copy details".
// The relay name is the only text that is not fixed; it comes from the link or the VPN and is shown as text.
import type { QualityNumbers } from '../../../tunnel/quality/meter';
import type { SessionRoute } from '../../../quality/api';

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

/** The numbers in a fixed order, each with its source. */
export function qualityLines(numbers: QualityNumbers, route: SessionRoute | undefined): readonly QualityLine[] {
  return [
    { label: 'Round trip to the hub', value: ms(numbers.hubRoundTripMs), source: CLIENT },
    { label: 'Round trip of the frames', value: ms(numbers.gatewayRoundTripMs), source: GATEWAY },
    { label: 'Drawing lag', value: ms(numbers.processingLagMs), source: GATEWAY },
    { label: 'Round trip to the device', value: ms(route?.deviceRoundTripMs), source: 'the link' },
    { label: 'Frames', value: perSecond(numbers.framesPerSecond), source: CLIENT },
    { label: 'Dropped frames', value: perSecond(numbers.droppedFramesPerSecond), source: CLIENT },
    { label: 'Received', value: rateText(numbers.bytesPerSecond), source: CLIENT },
    { label: 'Path', value: pathText(route), source: networkName(route) },
  ];
}

/** One line for each number, for a "Copy details" text (TRL-009): `label: value (source)`. */
export function qualityDetails(numbers: QualityNumbers, route: SessionRoute | undefined): string {
  return qualityLines(numbers, route)
    .map((line) => `${line.label}: ${line.value} (${line.source})`)
    .join('\n');
}
