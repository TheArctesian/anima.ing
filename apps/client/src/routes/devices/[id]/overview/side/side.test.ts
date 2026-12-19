import { expect, it } from 'vitest';
import { metricsOffText } from '../overview';
import { aboutFacts, daemonText, updateAvailable, waysIn, webDetail, type SideDevice } from './side';

const DEVICE: SideDevice = {
  id: 'd1',
  name: 'pop-os',
  status: 'UP',
  host: 'pop-os.lan',
  ip: null,
  os: 'LINUX',
  distribution: 'pop',
  accessWarnings: ['UNENCRYPTED_VNC'],
  webInterfaces: [{ id: 'w1', deviceId: 'd1', label: 'Grafana', url: 'https://pop-os.lan:3000/', openIn: 'ANIMA_TAB', pinnedFingerprintSha256: null, pinnedAt: null }],
  kind: 'Workstation',
  tags: ['lab'],
  metricsSource: 'DAEMON',
  metricsStale: false,
  daemonVersion: '0.8.14',
  daemonBuild: null,
  sessionLimit: 4,
  ssh: { enabled: true, hostKey: { algorithm: 'ssh-ed25519', fingerprintSha256: 'abc', firstSeenAt: '2026-11-01T00:00:00Z' }, port: 22, username: 'okita' },
  rdp: { enabled: false, port: 3389 },
  vnc: { enabled: true, username: null, port: 5900 },
};

it('R-224: each way in is a row in the order SSH, RDP, VNC, then each web interface, with what its button does', () => {
  expect(waysIn(DEVICE, true).map((way) => [way.name, way.detail, way.button, way.main])).toEqual([
    ['SSH', 'okita · port 22', 'Open', true],
    ['RDP', 'Not set up', 'Set up', false],
    ['VNC', 'port 5900 · not encrypted', 'Open', false],
    ['Grafana', 'https, port 3000', 'Open', false],
  ]);
});

it('R-224, DEV-022: SSH with no accepted host key offers the test, and no row is the main one', () => {
  const ways = waysIn({ ...DEVICE, ssh: { ...DEVICE.ssh, hostKey: null }, vnc: { ...DEVICE.vnc, enabled: false } }, true);
  expect(ways.map((way) => [way.name, way.detail, way.button, way.main])).toEqual([
    ['SSH', 'okita · port 22 · host key not accepted yet', 'Test', false],
    ['RDP', 'Not set up', 'Set up', false],
    ['Grafana', 'https, port 3000', 'Open', false],
  ]);
});

it('R-224: a web interface has no button where the page cannot open one', () => {
  expect(waysIn(DEVICE, false).at(-1)?.button).toBeNull();
});

it('R-224: the detail of a web interface is its scheme and its port, with the usual port when the address names none', () => {
  expect(webDetail('http://nas.lan/')).toBe('http, port 80');
  expect(webDetail('https://nas.lan/admin')).toBe('https, port 443');
  expect(webDetail('not an address')).toBe('not an address');
});

it('R-224, MET-018: the daemon line says the version and whether it sends, or what reads the metrics in its place', () => {
  expect(daemonText(DEVICE)).toBe('0.8.14, sending metrics');
  expect(daemonText({ ...DEVICE, metricsStale: true })).toBe('0.8.14, not sending now');
  expect(daemonText({ ...DEVICE, daemonVersion: null })).toBe('Version not known, sending metrics');
  expect(daemonText({ ...DEVICE, metricsSource: 'SSH' })).toBe('Not installed. Metrics are read over SSH');
  expect(daemonText({ ...DEVICE, metricsSource: 'NONE' })).toBe('Not installed');
});

it('R-224, RA-036: the card About gives the system, the kind, the daemon and the session limit', () => {
  expect(aboutFacts(DEVICE).map((fact) => fact.text)).toEqual([
    'Pop!_OS',
    'Workstation',
    '0.8.14, sending metrics',
    'Needs a manual installation',
    'At most 4 at once',
  ]);
  expect(aboutFacts({ ...DEVICE, sessionLimit: null }).at(-1)?.text).toBe('No limit');
});

it('R-222, HMD-049: with no metrics a hosted hub names the daemon only, and a different hub also SSH metrics', () => {
  expect(metricsOffText(true)).toBe('Metrics are off. They appear when the daemon is installed on this device.');
  expect(metricsOffText(false)).toBe('Metrics are off. Install the daemon or turn on SSH metrics in Settings.');
});

it('HMD-046: the Connect card of the hub\'s own device has one row with no button in place of SSH, RDP and VNC', () => {
  const hub = { ...DEVICE, kind: 'hub', ssh: { ...DEVICE.ssh, enabled: false }, vnc: { ...DEVICE.vnc, enabled: false } };
  const ways = waysIn(hub, true);
  expect(ways.filter((way) => way.action !== null)).toEqual([]);
  expect(ways[0]).toMatchObject({ name: 'SSH, RDP and VNC', button: null });
});

it('DEV-026, ROL-022: the Daemon line links to the Updates section only while the state is Update available', () => {
  expect(updateAvailable({ update: { state: 'AVAILABLE' } })).toBe(true);
  expect(updateAvailable({ update: { state: 'UP_TO_DATE' } })).toBe(false);
  expect(updateAvailable({ update: { state: 'ROLLED_BACK' } })).toBe(false);
  expect(updateAvailable({ update: null })).toBe(false);
  expect(updateAvailable({})).toBe(false);
});
