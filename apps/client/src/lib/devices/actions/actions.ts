import type { AccessWarning, CardDevice } from '$lib/devices/api';
import { offersSsh } from '$lib/devices/card/card';
import type { IconName } from '$lib/icons/icons';
import type { SessionProtocol } from '$lib/sessions/tabs';
import type { WebInterface } from '$lib/web-interfaces/api';

export const PROTOCOL_ICONS: Readonly<Record<SessionProtocol, IconName>> = {
  SSH: 'carbon:terminal',
  RDP: 'carbon:remote-connection',
  VNC: 'carbon:screen',
};

/** The kind of the hub's own device in a hosted hub (HMD-045). */
const HUB_KIND = 'hub';

/** Whether the device is the hub's own device: the container of a hosted hub, which its own daemon reads (HMD-046). */
export function isHubDevice(device: { readonly kind?: string }): boolean {
  return device.kind === HUB_KIND;
}

/** Whether anything may offer SSH, RDP or VNC for the device: not for the hub's own device, whose container no session reaches (HMD-045, HMD-046). */
export function hasWaysIn(device: { readonly kind?: string }): boolean {
  return !isHubDevice(device);
}

/** The protocol buttons a card or table row shows, in order (RA-030, D-4): SSH with an accepted host key, RDP and VNC when on. */
export function connectProtocols(device: Pick<CardDevice, 'ssh' | 'rdp'> & { readonly vnc: Pick<CardDevice['vnc'], 'enabled'> }): SessionProtocol[] {
  return [
    ...(offersSsh(device) ? (['SSH'] as const) : []),
    ...(device.rdp.enabled ? (['RDP'] as const) : []),
    ...(device.vnc.enabled ? (['VNC'] as const) : []),
  ];
}

/** The device's web interfaces; none until the hub serves them (WEB-003). */
export function webInterfacesOf(device: { readonly webInterfaces?: readonly WebInterface[] }): readonly WebInterface[] {
  return device.webInterfaces ?? [];
}

/** RA-031: a device can be woken from the list only when the operator gave it a MAC address. */
export function canWake(device: Pick<CardDevice, 'macAddress'>): boolean {
  return device.macAddress != null && device.macAddress !== '';
}

/** The accessible name of a protocol button (RA-030). */
export function connectLabel(protocol: SessionProtocol, deviceName: string): string {
  return `${protocol} to ${deviceName}`;
}

/** The warnings that ask for attention. Unencrypted VNC is a setting: only the VNC settings and the way in say it (RA-020). */
export type RaisedWarning = Exclude<AccessWarning, 'UNENCRYPTED_VNC'>;

export function raisedWarnings(warnings: readonly AccessWarning[]): RaisedWarning[] {
  return warnings.filter((warning) => warning !== 'UNENCRYPTED_VNC');
}

const WARNING_TEXT: Record<RaisedWarning, string> = {
  IGNORED_CERTIFICATE: 'The certificate is ignored: an impostor would not be detected.',
  RDP_SECURITY: 'Standard RDP security is weak: the sign-in is poorly protected.',
};

/** RA-020: what the Warning badge means, before its list of warnings. */
export const WARNING_MEANING = 'A way into this device is not well protected. The device itself can be up and working.';

/** RA-020: each warning in words, in the order the hub gave them. */
export function warningLines(warnings: readonly RaisedWarning[]): string[] {
  return warnings.map((warning) => WARNING_TEXT[warning]);
}

/** RA-020: what a screen reader says for the badge: the word, what it means, then each warning. */
export function warningName(warnings: readonly RaisedWarning[]): string {
  return [`Warning: ${WARNING_MEANING}`, ...warningLines(warnings)].join(' ');
}

export interface Point {
  readonly left: number;
  readonly top: number;
}

interface Box {
  readonly left: number;
  readonly top: number;
  readonly bottom: number;
}

export interface Spacing {
  readonly margin: number;
  readonly gap: number;
}

interface Size {
  readonly width: number;
  readonly height: number;
}

/** A fixed panel lies under its button, or above it, and stays `margin` inside the window (WEB-003); fixed, as a card clips its overflow. */
export function panelPosition(anchor: Box, panel: Size, viewport: Size, spacing: Spacing): Point {
  const { margin, gap } = spacing;
  const below = anchor.bottom + gap;
  const fitsBelow = below + panel.height + margin <= viewport.height;
  const top = fitsBelow ? below : Math.max(margin, anchor.top - gap - panel.height);
  const toRight = Math.min(0, viewport.width - margin - (anchor.left + panel.width));
  const left = anchor.left + Math.max(toRight, margin - anchor.left);
  return { left, top };
}
