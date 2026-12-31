import type { LinkDevice } from '$lib/link/api';
import { preferences, write } from '$lib/vpn/runtime/preferences';

export const variants = ['offline', 'sample', 'unavailable', 'missing-key', 'paused', 'locked'] as const;
type Variant = typeof variants[number];
export const node: LinkDevice = {
  key: 'workshop', name: 'Workshop', fingerprint: 'id-workshop', address: 'fd00::1',
  path: 'DIRECT', relay: null, expiresAt: null, streams: 0,
};

const hub = { address: { origin: 'https://profiles.invalid' } };
const offer = Object.freeze({ synthetic: true });
export const origin = hub.address.origin;
export const trace: string[] = [];
let mode: Variant;
let resume: (() => void) | undefined;

export function seed(value: string) {
  const variant = variants.find(item => item === value);
  if (!variant || resume) throw new Error('Invalid fixture reset');
  mode = variant;
  trace.length = 0;
  write(origin, '.profiles', JSON.stringify({ quick: mode === 'offline' ? 'absent' : node.fingerprint }));
  write(origin, '.rtt.' + node.key, (Date.now() - 86400001) + '/1');
  if (!preferences(origin).quick) throw new Error('Fixture storage unavailable');
}

export function rejectAction(): never {
  trace.push('blocked');
  throw new Error('Unsupported in isolated Profiles');
}
export const cloud = rejectAction;
export const useHub = () => hub;
export const readDeviceKinds = () => ({ ok: true, value: [] });

export function readLink() {
  trace.push('status');
  return { ok: true, value: { publicKey: mode === 'missing-key' ? '' : 'synthetic' } };
}

export function requestExit(source: unknown, key: string, caller: string) {
  if (source !== hub || key !== node.key || caller !== 'synthetic') rejectAction();
  trace.push('offer');
  return offer;
}

export async function changeExit(action: string, payload: unknown) {
  if (action !== 'measure' || payload !== offer || resume || mode === 'locked') rejectAction();
  trace.push('measure');
  if (mode === 'paused') await new Promise<void>(resolve => { resume = resolve; });
  if (mode === 'unavailable') throw new Error('No sample');
  return { traffic: { latency: 17 } };
}

export function release() {
  resume?.();
  resume = undefined;
}
