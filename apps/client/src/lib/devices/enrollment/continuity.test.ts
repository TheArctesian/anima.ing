// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { setAutomatic } from '$lib/devices/enrollment/automatic';
import { forgetDaemonHere, installDaemonHere, watchEnrollment } from '$lib/desktop/daemon/here';

const tauri = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: () => true }));
vi.mock('@tauri-apps/api/core', () => tauri);
vi.mock('@tauri-apps/plugin-log', () => ({ warn: () => Promise.resolve() }));
const origin = 'http://127.0.0.1:41001';
const host = 'fd41:4e49:4d41::7';

afterEach(() => {
  localStorage.clear();
  forgetDaemonHere();
  tauri.invoke.mockReset();
});

function desktop(precedence: () => Promise<string>) {
  const faked = fakeHub({
    LinkDevices: { linkDevices: [{ key: 'local', name: 'desktop', address: host }] },
    DeviceHosts: { devices: { edges: [{ node: { id: 'desk', host, metricsSource: 'NONE' } }], pageInfo: { hasNextPage: false } } },
    EnrolDaemon: { enrolDaemon: { code: 'synthetic' } },
  });
  tauri.invoke.mockImplementation(async (command: string, settings?: { enabled?: boolean }) => {
    if (command === 'daemon_enrollment') return settings?.enabled ?? true;
    if (command === 'link_status') return { joined: true, state: 'up', port: 41001, publicKey: 'local' };
    if (command === 'daemon_precedence') return precedence();
    return command === 'daemon_bundled';
  });
  return { ...faked, hub: { ...faked.hub, address: { ...faked.hub.address, origin } } };
}

it('starts once on explicit opt-in without reopening the desktop app', async () => {
  const { hub, requests } = desktop(async () => 'as-before');
  await setAutomatic(origin, false);
  const show = vi.fn();
  const stop = watchEnrollment(hub, show);
  try {
    expect(requests).toHaveLength(0);
    expect(show).toHaveBeenCalledWith({ kind: 'disabled' });
    setAutomatic(origin, true);
    setAutomatic(origin, true);
    await vi.waitFor(() => expect(show).toHaveBeenCalledWith({ kind: 'installed' }));
    expect(requests.filter((r) => r.operation === 'EnrolDaemon')).toHaveLength(1);
  } finally { stop(); }
});

it.each(['opt-out', 'sign-out'])('stops before requesting a code on %s during startup', async (choice) => {
  let resolve!: (answer: string) => void;
  const held = new Promise<string>((done) => { resolve = done; });
  const precedence = vi.fn(() => held);
  const { hub, requests } = desktop(precedence);
  const show = vi.fn();
  const stop = watchEnrollment(hub, show);
  try {
    await vi.waitFor(() => expect(precedence).toHaveBeenCalledOnce());
    if (choice === 'opt-out') await setAutomatic(origin, false);
    else stop();
    resolve('as-before');
    await new Promise((done) => setTimeout(done, 0));
    expect(requests.some((r) => r.operation === 'EnrolDaemon')).toBe(false);
    expect(show.mock.calls).toEqual(choice === 'opt-out' ? [['installing'], [{ kind: 'disabled' }]] : [['installing']]);
  } finally { stop(); }
});

it('does not misreport a pending recovery code as a healthy daemon when Link starts late', async () => {
  const recover = vi.fn().mockResolvedValueOnce({ code: 'synthetic' }).mockResolvedValue(null);
  const install = vi.fn().mockResolvedValueOnce({ ok: false, problem: 'origin' }).mockResolvedValue({ ok: true });
  const result = await installDaemonHere({
    origin, bundled: async () => true, address: async () => ({ address: host }),
    devices: async () => ({ ok: true, value: [{ id: 'desk', host, metricsSource: 'DAEMON' }] }),
    enrol: vi.fn(), install, recover, wait: async () => undefined,
  });
  expect(result.kind).toBe('installed');
  expect(recover).toHaveBeenCalledOnce();
  expect(install.mock.calls).toEqual([['synthetic', origin], ['synthetic', origin]]);
});

it('honors the private opt-out after clearing browser storage and overlapping choices', async () => {
  const { enrollmentReady } = await import('./automatic');
  let saved = true;
  tauri.invoke.mockImplementation(async (_command, { enabled }) => {
    if (enabled !== undefined) saved = enabled;
    return saved;
  });
  await Promise.all([setAutomatic(origin, true), setAutomatic(origin, false)]);
  localStorage.clear();
  expect(await enrollmentReady(origin)).toBe(false);
  tauri.invoke.mockRejectedValueOnce(new Error('unavailable'));
  localStorage.clear();
  expect(await enrollmentReady(origin)).toBe(false);
});
