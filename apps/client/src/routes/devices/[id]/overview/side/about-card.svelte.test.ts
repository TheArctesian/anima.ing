// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import AboutCard from './AboutCard.svelte';
import type { SideDevice } from './side';

const DEVICE = {
  id: 'd1',
  name: 'pop-os',
  status: 'UP',
  host: 'pop-os.lan',
  ip: null,
  os: 'LINUX',
  distribution: 'pop',
  accessWarnings: [],
  webInterfaces: [],
  kind: 'server',
  tags: [],
  metricsSource: 'DAEMON',
  metricsStale: false,
  daemonVersion: '0.2.4',
  daemonBuild: { versionKnown: true, commit: null, architecture: 'x86_64', updater: 'UNIT' },
  sessionLimit: null,
  ssh: { enabled: false, hostKey: null, port: 22, username: null },
  rdp: { enabled: false, port: 3389 },
  vnc: { enabled: false, username: null, port: 5900 },
} as unknown as SideDevice;

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function show(device: SideDevice): HTMLElement {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(AboutCard, { target, props: { device } });
  flushSync();
  return target;
}

it('ROL-022: the Daemon line has "Update available" as a link to the machine updates section', () => {
  const target = show({ ...DEVICE, update: { state: 'AVAILABLE' } });
  const link = target.querySelector('a');
  expect(link?.textContent).toBe('Update available');
  expect(link?.getAttribute('href')).toMatch(/\/settings#settings-machine-updates$/u);
  expect(target.querySelector('dd')?.closest('div')?.textContent).not.toContain('Update available');
  expect([...target.querySelectorAll('div')].find((row) => row.querySelector('dt')?.textContent === 'Daemon')?.textContent).toContain('0.2.4');
});

it('ROL-022: no link when the machine is up to date or has no update state', () => {
  expect(show({ ...DEVICE, update: { state: 'UP_TO_DATE' } }).querySelector('a')).toBeNull();
});
