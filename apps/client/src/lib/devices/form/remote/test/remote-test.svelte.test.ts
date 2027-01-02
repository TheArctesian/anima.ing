// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { ServerCertificate } from '$lib/sessions/api';
import type { EditedValues } from '../../form/editing';
import { testResult } from '../../result.fixture';
import { formValues, type DeviceFields } from '../../values';
import RemoteTest from './RemoteTest.svelte';
import type { RemoteTestInput, RemoteTestResult } from './remote-test';

const CERTIFICATE: ServerCertificate = { fingerprintSha256: 'AA:BB:CC', subject: 'CN=desk', notAfter: '2027-01-02T00:00:00Z', firstSeenAt: '2026-11-04T09:00:00Z' };
const SAVED: DeviceFields = {
  name: 'nas',
  host: 'nas.home.arpa',
  kind: 'server',
  os: 'LINUX',
  tags: [],
  ssh: { enabled: true, port: 22, username: 'root', auth: 'PASSWORD' },
  rdp: {
    enabled: true, port: 3389, username: 'admin', domain: null, security: 'NLA', ignoreCertificate: false,
    resizeMethod: 'DISPLAY_UPDATE', audioOut: true, microphone: false, sharedDrive: false, credentialStored: false,
    serverCertificate: null,
  },
  vnc: { serverCertificate: null, enabled: true, port: 5900, username: null, credentialStored: false, credentialSource: null },
};

let app: ReturnType<typeof mount> | undefined;

afterEach(() => {
  if (app) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

interface Options {
  protocol?: 'RDP' | 'VNC';
  acceptedFingerprint?: string;
  withoutAccept?: boolean;
}

function show(answer: Partial<RemoteTestResult>, { protocol = 'RDP', acceptedFingerprint, withoutAccept = false }: Options = {}) {
  const values = $state(structuredClone(formValues(SAVED)) as EditedValues);
  const result = { ...testResult({ reachable: true, authenticated: false, hostKeyChanged: false }), ...answer };
  const onTest = vi.fn<(input: RemoteTestInput) => Promise<HubResult<RemoteTestResult>>>(() => Promise.resolve({ ok: true, value: result }));
  const accept = vi.fn<(fingerprint: string) => Promise<HubResult<unknown>>>(() => Promise.resolve({ ok: true, value: undefined }));
  app = mount(RemoteTest, {
    target: document.body,
    props: {
      protocol, initial: formValues(SAVED), values, deviceId: 'd1', canTest: () => true, onTest,
      ...(acceptedFingerprint === undefined ? {} : { acceptedFingerprint }),
      ...(withoutAccept ? {} : { onAcceptServerCertificate: accept }),
    },
  });
  flushSync();
  return { values, onTest, accept };
}

const accepting = () => [...document.querySelectorAll('button')].find((candidate) => candidate.textContent.includes('Accept certificate'));

async function press(target: HTMLButtonElement | null | undefined): Promise<void> {
  if (!target) throw new Error('no such button');
  target.click();
  for (let turn = 0; turn < 4; turn += 1) await tick();
}

const test = () => press(document.querySelector<HTMLButtonElement>('[data-connection-test]'));

it('DEV-013, SEC-007: a new RDP certificate shows its fingerprint, subject and expiry, and Accept calls back', async () => {
  const { onTest, accept } = show({ serverCertificate: CERTIFICATE, certificateChanged: false });
  await test();
  expect(onTest).toHaveBeenCalledWith({ deviceId: 'd1', protocol: 'RDP' });
  const seen = document.querySelector('[aria-label="Server certificate seen"]')?.textContent;
  for (const part of ['AA:BB:CC', 'CN=desk', '2027-01-02']) expect(seen).toContain(part);

  await press(accepting());
  expect(accept).toHaveBeenCalledWith('AA:BB:CC');
  expect(document.body.textContent).toContain('Certificate accepted');
});

it('D-4: without the callback there is no Accept certificate button', async () => {
  show({ serverCertificate: CERTIFICATE, certificateChanged: false }, { withoutAccept: true });
  await test();
  expect(document.body.textContent).toContain('AA:BB:CC');
  expect(accepting()).toBeUndefined();
});

it('SEC-007: a changed RDP certificate is a warning, never the ok sentence, and its Accept is marked as dangerous', async () => {
  const { accept } = show({ authenticated: true, serverCertificate: CERTIFICATE, certificateChanged: true });
  await test();
  expect(document.querySelector('[role="status"] .warning')?.textContent).toContain('The server certificate changed');
  expect(document.body.textContent).not.toContain('The device answered');
  expect(accepting()?.classList.contains('danger')).toBe(true);
  await press(accepting());
  expect(accept).toHaveBeenCalledWith('AA:BB:CC');
});

it('DEV-013: the VNC test is tested by ID and, with authenticated false, is not shown as a refused sign-in', async () => {
  const { onTest } = show({ authenticated: false, message: null }, { protocol: 'VNC' });
  await test();
  expect(onTest).toHaveBeenCalledWith({ deviceId: 'd1', protocol: 'VNC' });
  expect(document.body.textContent).toContain('The device answered');
  expect(document.body.textContent).not.toContain('refused');
});

it('SEC-007: a certificate seen on settings that are not saved shows the save note and no Accept', async () => {
  const { values } = show({ serverCertificate: CERTIFICATE, certificateChanged: false });
  values.host = 'desk.home.arpa';
  await test();
  expect(document.body.textContent).toContain('Save, then test again to accept this certificate.');
  expect(accepting()).toBeUndefined();
});

it.each([
  ['host', (values: EditedValues) => { values.host = 'other.lan'; }],
  ['port', (values: EditedValues) => { values.rdp.port = '3390'; }],
] as const)('SEC-007: editing the %s after a test hides Accept certificate, so a stale certificate is never accepted', async (_name, edit) => {
  const { values } = show({ serverCertificate: CERTIFICATE, certificateChanged: false });
  await test();
  expect(accepting()).toBeDefined();
  edit(values);
  flushSync();
  expect(accepting()).toBeUndefined();
});

it('DEV-013: the saved accepted certificate seen again gives ok and no second fingerprint block', async () => {
  show({ authenticated: true, serverCertificate: CERTIFICATE, certificateChanged: false }, { acceptedFingerprint: 'AA:BB:CC' });
  await test();
  expect(document.body.textContent).toContain('The device answered');
  expect(document.querySelector('[aria-label="Server certificate seen"]')).toBeNull();
});
