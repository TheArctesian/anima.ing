// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { ConnectionTestInput } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import { installAnimations } from '../../../forms/animations.fixture';
import type { ConnectionTestResult } from '../connection-test';
import { testResult } from '../result.fixture';
import { formValues, type DeviceFields, type HostKey } from '../values';
import type { EditedValues } from './editing';
import TestConnection from './TestConnection.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('../../../motion/engine.fixture')).fakeRun,
}));

const SAVED: DeviceFields = {
  name: 'nas',
  host: 'nas.home.arpa',
  kind: 'server',
  os: 'LINUX',
  tags: [],
  ssh: { enabled: true, port: 22, username: 'root', auth: 'PASSWORD' },
};
const HOST_KEY: HostKey = { algorithm: 'ssh-ed25519', fingerprintSha256: 'SHA256:abc', firstSeenAt: '2026-11-04T09:00:00Z' };
const ACCEPTED = testResult({ reachable: true, authenticated: true, hostKeyChanged: false });
const NEW_KEY = testResult({ reachable: true, authenticated: false, hostKeyChanged: false, hostKey: HOST_KEY });

let app: ReturnType<typeof mount> | undefined;

beforeEach(installAnimations);

afterEach(() => {
  if (app) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function show(answer: HubResult<ConnectionTestResult>, canTest = true) {
  const values = $state(structuredClone(formValues(SAVED)) as EditedValues);
  const onTest = vi.fn<(input: ConnectionTestInput) => Promise<HubResult<ConnectionTestResult>>>(() => Promise.resolve(answer));
  const onAcceptHostKey = vi.fn<(fingerprint: string) => Promise<HubResult<unknown>>>(() => Promise.resolve({ ok: true, value: undefined }));
  app = mount(TestConnection, {
    target: document.body,
    props: { initial: formValues(SAVED), values, deviceId: 'd1', canTest: () => canTest, onTest, onAcceptHostKey },
  });
  flushSync();
  return { values, onTest, onAcceptHostKey };
}

function button(label: string): HTMLButtonElement | undefined {
  return [...document.querySelectorAll('button')].find((candidate) => candidate.textContent.trim() === label);
}

async function press(label: string): Promise<void> {
  const found = button(label);
  if (found === undefined) throw new Error(`no button ${label}`);
  found.click();
  for (let turn = 0; turn < 4; turn += 1) await tick();
}

const line = () => document.querySelector('.test [role="status"] p');
const dialog = () => document.querySelector('[role="dialog"]');

it.each([
  ['unreachable', testResult({ reachable: false, authenticated: false, hostKeyChanged: false, message: 'Connection timed out.' }), 'Connection timed out.', false],
  ['authentication failed', testResult({ reachable: true, authenticated: false, hostKeyChanged: false }), 'The device refused the credential.', false],
  ['accepted', ACCEPTED, 'Connected. Credential accepted.', false],
  ['changed key without a key', testResult({ reachable: true, authenticated: true, hostKeyChanged: true }), 'The host key changed. Do not trust this device until you check it.', true],
] as const)('DEV-013, SEC-007: the %s outcome shows its message, as a warning only when the key changed', async (_name, value, text, warning) => {
  show({ ok: true, value });
  await press('Test connection');
  expect(line()?.textContent).toBe(text);
  expect(line()?.classList.contains('warning')).toBe(warning);
  expect(dialog()).toBeNull();
});

it('DEV-013: a hub error from the test is shown as an alert', async () => {
  show({ ok: false, error: { code: 'unreachable', message: 'The hub did not answer.' } });
  await press('Test connection');
  expect(document.querySelector('.test [role="alert"]')?.textContent).toBe('The hub did not answer.');
});

it('SEC-006: a new host key opens the host key modal; Accept sends the fingerprint, and the result and the dialog go', async () => {
  const { onAcceptHostKey } = show({ ok: true, value: NEW_KEY });
  await press('Test connection');
  expect(dialog()?.textContent).toContain('SHA256:abc');
  await press('Accept');
  expect(onAcceptHostKey).toHaveBeenCalledExactlyOnceWith('SHA256:abc');
  expect(line()).toBeNull();
  expect(dialog()).toBeNull();
});

it('SEC-007: a changed host key opens the modal as a warning', async () => {
  show({ ok: true, value: { ...NEW_KEY, authenticated: true, hostKeyChanged: true } });
  await press('Test connection');
  expect(document.querySelector('[role="dialog"] [role="alert"]')?.textContent).toContain('Do not trust this device');
});

it('SEC-007, D-5: after the host was edited, a new key cannot be accepted until the device is saved and tested again', async () => {
  const { values } = show({ ok: true, value: NEW_KEY });
  values.host = 'other.home.arpa';
  await press('Test connection');
  expect(dialog()?.textContent).toContain('SHA256:abc');
  expect(dialog()?.textContent).toContain('Save the device, then test again to accept this key.');
  expect(button('Accept')).toBeUndefined();
});

it('DEV-013: an edited host is tested without the device ID, and the operator is told that the stored credential is not used', async () => {
  const { values, onTest } = show({ ok: true, value: ACCEPTED });
  expect(document.body.textContent).not.toContain('the stored credential is not used');
  values.host = 'nas2.home.arpa';
  await press('Test connection');
  expect(onTest).toHaveBeenCalledExactlyOnceWith({ host: 'nas2.home.arpa', ssh: { enabled: true, port: 22, username: 'root', auth: 'PASSWORD' } });
  expect(document.body.textContent).toContain('the stored credential is not used');
});

it('DEV-013: the result, or an error, is dropped when the tested settings change, and kept when only the name does', async () => {
  const { values, onTest } = show({ ok: true, value: ACCEPTED });
  await press('Test connection');
  values.name = 'nas2';
  flushSync();
  expect(line()?.textContent).toContain('Credential accepted');
  values.host = 'other.home.arpa';
  flushSync();
  expect(line()).toBeNull();

  onTest.mockResolvedValueOnce({ ok: false, error: { code: 'unreachable', message: 'The hub did not answer.' } });
  await press('Test connection');
  expect(document.querySelector('.test [role="alert"]')).not.toBeNull();
  values.ssh.port = '2200';
  flushSync();
  expect(document.querySelector('.test [role="alert"]')).toBeNull();
});

it('DEV-013: the test is not run while the settings are invalid', async () => {
  const { onTest } = show({ ok: true, value: ACCEPTED }, false);
  await press('Test connection');
  expect(onTest).not.toHaveBeenCalled();
});

it('DEV-013: Test connection clicked twice while the first test is pending asks once', async () => {
  const { onTest } = show({ ok: true, value: ACCEPTED });
  onTest.mockImplementation(() => new Promise(() => undefined));
  await press('Test connection');
  await press('Test connection');
  expect(onTest).toHaveBeenCalledOnce();
});
