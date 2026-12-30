import type { Page } from '@playwright/test';
import type { VoiceStatus } from '../../../src/lib/desktop/voice/shell';
import { COPIES } from '../../../src/lib/model-copies/fixtures/copies';
import { DEVICE_IDS, onOperations } from '../steps';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';
import { installVoice } from './desktop-voice';

/** `SPEECH_SOURCE` of the client; its file reads `$lib`, which these tests cannot. */
const SPEECH_SOURCE = 'csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8';
const MAC_ADDRESS = '100.64.0.4';

export const NEW: VoiceStatus = {
  talk: false,
  key: 'option_space',
  keyProblem: null,
  microphone: 'not_asked',
  accessibility: false,
  models: { on: false, speech: { copy: null, state: 'off', reason: null } },
};
export const ON: VoiceStatus = { ...NEW, talk: true, microphone: 'allowed', models: { on: true, speech: { copy: 'speech', state: 'ready', reason: null } } };

export type Copy = Record<string, unknown> | null;
export const speech = (more: Record<string, unknown>): Copy => ({
  ...COPIES[0],
  id: 'speech',
  place: { kind: 'MACHINE', id: DEVICE_IDS.macMini, name: 'mac-mini' },
  repository: SPEECH_SOURCE,
  progress: null,
  reason: null,
  ...more,
});
export const READY = speech({ state: 'VALIDATED' });

export async function prepareVoice(page: Page, status: VoiceStatus, copy: Copy): Promise<void> {
  await installDesktopShell(page.context(), EVERY_STATE);
  await installVoice(page.context(), { status, address: MAC_ADDRESS });
  await onOperations(page, ['HostingModelCopies'], (route) => route.fulfill({ json: { data: { modelCopies: copy === null ? [] : [copy] } } }));
  // This Mac is mac-mini; the client finds it by its VPN address.
  await onOperations(page, ['VpnLoginServer'], (route) => route.fulfill({ json: { data: { vpnLoginServer: 'https://vpn.example' } } }));
  await onOperations(page, ['DeviceHosts'], (route) => route.fulfill({ json: { data: { devices: { edges: [{ node: { id: DEVICE_IDS.macMini, name: 'mac-mini', host: MAC_ADDRESS, metricsSource: 'DAEMON' } }], pageInfo: { hasNextPage: false, endCursor: null } } } } }));
}
