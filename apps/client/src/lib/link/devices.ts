import type { DeviceLinkStatus } from '$lib/desktop/link/shell';
import { parseHubAddress, type HubAddress, type HubError } from '$lib/hub/hub';
import { formatBytes } from '$lib/metrics/units';
import type { LinkDevice } from './api';

/** How a device reaches the hub, in words (LNK-006). */
export function pathText(device: Pick<LinkDevice, 'path' | 'relay'>): string {
  switch (device.path) {
    case 'DIRECT':
      return 'Direct';
    case 'RELAYED':
      return device.relay === null || device.relay === '' ? 'Relayed' : `Relayed through ${device.relay}`;
    case 'NONE':
      return 'Not yet connected';
  }
}

/** The bytes of a device since the hub link started (LNK-019); null when the hub does not count them. */
export function trafficText(device: Pick<LinkDevice, 'sentBytes' | 'receivedBytes'>): string | null {
  const { sentBytes, receivedBytes } = device;
  if (sentBytes == null || receivedBytes == null) return null;
  return `${formatBytes(sentBytes)} sent, ${formatBytes(receivedBytes)} received`;
}

/** A day and a time of day; a dash for a time the client cannot read. */
export function timeText(time: string, locale?: string): string {
  const at = new Date(time);
  return Number.isNaN(at.getTime()) ? '—' : at.toLocaleString(locale, { dateStyle: 'medium', timeStyle: 'short' });
}

export function expiryText(expiresAt: string | null, locale?: string): string {
  return expiresAt === null ? 'No expiry' : timeText(expiresAt, locale);
}

/** 0 for a time the client cannot read (LNK-003). */
export function secondsLeft(expiresAt: string, now: Date): number {
  const end = Date.parse(expiresAt);
  if (Number.isNaN(end)) return 0;
  return Math.max(0, Math.ceil((end - now.getTime()) / 1000));
}

export function countdownText(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  return `${String(Math.floor(whole / 60))}:${String(whole % 60).padStart(2, '0')}`;
}

/** The device list's state: hidden on a hub that is not in the link mode (VPS mode, UNAVAILABLE) (FRN-009). */
export type DevicesShown = 'loading' | 'hidden' | 'failed' | 'listed';

export function devicesShown(result: { readonly ok: true } | { readonly ok: false; readonly error: Pick<HubError, 'code'> } | null): DevicesShown {
  if (result === null) return 'loading';
  if (result.ok) return 'listed';
  return result.error.code === 'UNAVAILABLE' ? 'hidden' : 'failed';
}

/** The fixed text for a refused invite (LOG-007: the hub's own text is not shown for a secret-bearing call). */
export function inviteFailure(error: Pick<HubError, 'code'>): string {
  switch (error.code) {
    case 'VALIDATION':
      return 'Use 1 to 64 visible characters for the name.';
    case 'FORBIDDEN':
    case 'UNAUTHENTICATED':
      return 'Sign in again to invite a device.';
    case 'unreachable':
      return 'The hub did not answer. Retry.';
    default:
      return "Can't make an invite. Retry.";
  }
}

/** The "Link to the hub" row's sentence on a joined device (LNK-006, F-2). */
export function deviceLinkText(status: DeviceLinkStatus): string {
  switch (status.state) {
    case 'up': {
      const path = status.path === 'direct' ? 'direct' : status.path === 'relayed' ? 'relayed' : 'not yet connected';
      const latency = status.latencyMs === undefined ? '' : `, ${String(Math.round(status.latencyMs))} ms`;
      return `Up: ${path}${latency}.`;
    }
    case 'starting':
      return 'Starting.';
    case 'stopped':
      return 'Stopped.';
    case 'down':
      return status.reason === 'port-taken'
        ? `Down: another program holds port ${String(status.port ?? '')}.`
        : status.reason === 'not-carried'
          ? 'Down: this build does not carry the link program.'
          : status.reason === 'repeated-failure'
            ? 'Down: the link kept stopping. Check the application log and system security notifications, then restart Anima.'
            : 'Down: the link ended. Restarting in 10 seconds.';
  }
}

/** The hub address of the device link at `port`: always `127.0.0.1`, never `localhost` (F-1, F-2). */
export function deviceLinkAddress(port: number): HubAddress | null {
  const parsed = parseHubAddress(`http://127.0.0.1:${String(port)}`);
  return parsed.ok ? parsed.value : null;
}

export function activeLinkKey(origin: string, { joined, state, port, publicKey }: DeviceLinkStatus): string | undefined {
  if (!joined || state !== 'up' || port === undefined || deviceLinkAddress(port)?.origin !== origin) return undefined;
  return publicKey;
}
