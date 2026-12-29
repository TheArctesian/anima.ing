import type { Protocol } from '$lib/hub/generated/graphql';
import type { SessionEnding } from '../../ending';

/**
 * The numbers of RA-067 for one session, as the toolbar shows them. A number that its source does not give (for
 * example the processing lag on a hub with guacd) is absent and reads "Unknown".
 */
export interface SessionNumbers {
  readonly hubRoundTripMs?: number | undefined;
  readonly deviceRoundTripMs?: number | undefined;
  readonly processingLagMs?: number | undefined;
  readonly framesPerSecond?: number | undefined;
  readonly droppedFrames?: number | undefined;
  readonly bytesPerSecond?: number | undefined;
}

/** Anima's own gateway, or a hub with guacd (RA-067). */
export type GatewayKind = 'anima' | 'guacd';

/** The path of the link or of the VPN (LNK-006, VPN-005). */
export interface SessionPath {
  readonly kind: 'direct' | 'relayed';
  /** The name of the relay from the relay map (TRL-002). */
  readonly relay?: string | undefined;
}

/** What "Copy details" knows of a session; each part it does not know reads "Unknown" (TRL-009). */
export interface SessionFacts {
  readonly protocol: Protocol;
  readonly gateway?: GatewayKind | undefined;
  readonly path?: SessionPath | undefined;
  readonly numbers?: SessionNumbers | undefined;
  readonly ending?: SessionEnding | undefined;
  /** When the session ended, or when the details were copied from an open session. */
  readonly at: Date;
}

const UNKNOWN = 'Unknown';
/** A relay name is a short word of the relay map: no dot, colon, slash or at sign, so never an address or a key. */
const RELAY_NAME = /^[\p{L}\p{N}][\p{L}\p{N} ()_-]{0,31}$/u;
/** The release version, or the build time that SvelteKit gives a build with no release. */
const VERSION = /^\d+(\.\d+)*([-+][0-9A-Za-z.-]{1,30})?$/;

const GATEWAY_TEXT: Readonly<Record<GatewayKind, string>> = { anima: "Anima.ing's gateway", guacd: 'guacd' };

function gatewayText(protocol: Protocol, gateway: GatewayKind | undefined): string {
  if (protocol === 'SSH') return 'None: the hub runs SSH';
  return gateway === undefined ? UNKNOWN : GATEWAY_TEXT[gateway];
}

function pathText(path: SessionPath | undefined): string {
  if (path === undefined) return UNKNOWN;
  if (path.kind === 'direct') return 'Direct';
  const relay = path.relay?.trim();
  return relay !== undefined && RELAY_NAME.test(relay) ? `Relayed through ${relay}` : 'Relayed';
}

function measure(value: number | undefined, unit: string): string {
  return value === undefined || !Number.isFinite(value) || value < 0 ? UNKNOWN : `${String(Math.round(value))}${unit}`;
}

function numberLines(numbers: SessionNumbers | undefined): string[] {
  if (numbers === undefined) return ['Session numbers: Not measured'];
  return [
    `Round trip to the hub: ${measure(numbers.hubRoundTripMs, ' ms')}`,
    `Round trip to the device: ${measure(numbers.deviceRoundTripMs, ' ms')}`,
    `Processing lag: ${measure(numbers.processingLagMs, ' ms')}`,
    `Frames each second: ${measure(numbers.framesPerSecond, '')}`,
    `Dropped frames: ${measure(numbers.droppedFrames, '')}`,
    `Bytes each second: ${measure(numbers.bytesPerSecond, '')}`,
  ];
}

/** The reason is a value of `SessionEndReason` and its text is the client's own (R-035). */
function endLines(ending: SessionEnding | undefined): string[] {
  if (ending === undefined) return ['End: The session is open'];
  return [`End: ${ending.reason ?? 'No reason'}. ${ending.text}`, `Opened: ${ending.opened ? 'Yes' : 'No'}`];
}

/**
 * The fixed text that "Copy details" copies (TRL-009). It holds no address, key, token or content of the session
 * (LOG-007): only fixed words, the version, the protocol, numbers, a relay name that passes `RELAY_NAME` and the time.
 */
export function detailsText(facts: SessionFacts, version: string): string {
  return [
    'Anima.ing session details',
    `Client: ${VERSION.test(version) ? version : UNKNOWN}`,
    `Protocol: ${facts.protocol}`,
    `Gateway: ${gatewayText(facts.protocol, facts.gateway)}`,
    `Path: ${pathText(facts.path)}`,
    ...numberLines(facts.numbers),
    ...endLines(facts.ending),
    `Time: ${facts.at.toISOString()}`,
  ].join('\n');
}
