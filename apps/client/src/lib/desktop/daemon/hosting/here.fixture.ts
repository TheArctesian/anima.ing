import { vi } from 'vitest';
import type { HubError, HubResult } from '$lib/hub/hub';
import type { DaemonHereParts, HubDevice } from '../here';

export const ADDRESS = 'fd41:4e49:4d41::7';
export const HUB_DEVICES: readonly HubDevice[] = [
  { id: 'hub', host: 'localhost', metricsSource: 'DAEMON' },
  { id: 'mac', host: 'FD41:4E49:4D41:0:0:0:0:7', metricsSource: 'NONE' },
  { id: 'linux', host: 'fd41:4e49:4d41::2', metricsSource: 'NONE' },
];
export const CODE = 'anima_enrol_AbCdEfGhIjKlMnOpQrStUv';
export const ORIGIN = 'http://127.0.0.1:41001';

export const ok = <T>(value: T): HubResult<T> => ({ ok: true, value });
export const denied: HubResult<never> = { ok: false, error: { code: 'FORBIDDEN', message: 'x' } satisfies HubError };

export type Answers = { readonly [Part in Exclude<keyof DaemonHereParts, 'origin' | 'wait' | 'log' | 'keychainWaits' | 'add' | 'precedence' | 'recover' | 'stopped' | 'host'>]?: Awaited<ReturnType<DaemonHereParts[Part]>> };

export function parts(answers: Answers = {}) {
  return {
    bundled: vi.fn(() => Promise.resolve(answers.bundled ?? true)),
    address: vi.fn(() => Promise.resolve(answers.address ?? { address: ADDRESS })),
    devices: vi.fn(() => Promise.resolve(answers.devices ?? ok(HUB_DEVICES))),
    enrol: vi.fn<DaemonHereParts['enrol']>(() => Promise.resolve(answers.enrol ?? ok({ code: CODE }))),
    install: vi.fn<DaemonHereParts['install']>(() => Promise.resolve(answers.install ?? { ok: true })),
    origin: ORIGIN,
    wait: vi.fn(() => Promise.resolve()),
    log: vi.fn<(line: string) => void>(),
  };
}

export const reportingHere = HUB_DEVICES.map((device) => (device.id === 'mac' ? { ...device, metricsSource: 'DAEMON' as const } : device));
