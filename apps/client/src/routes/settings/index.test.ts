import { expect, it } from 'vitest';
import { indexOf } from './index';
import { matchingSections } from './search';

const DESKTOP = { keyStore: true, localModels: true, agentThreads: true, stayAwake: true, desktopRows: true, mcpPermissions: true };

it('R-222: the index has VPN for a hub with a VPN, and leaves it out for a hub that Anima.ing hosts', () => {
  expect(indexOf({ ...DESKTOP, vpn: true }).map((entry) => entry.title)).toContain('VPN');
  expect(indexOf({ ...DESKTOP, vpn: false }).map((entry) => entry.title)).not.toContain('VPN');
});

it('HM-T68: the index has Plan and billing after Account on a hub that Anima.ing hosts, and never on a self-hosted hub', () => {
  const hosted = indexOf({ ...DESKTOP, vpn: false, billing: true });
  expect(hosted.slice(0, 2).map((entry) => entry.title)).toEqual(['Account', 'Plan and billing']);
  expect(hosted.find((entry) => entry.title === 'Plan and billing')?.group).toBe('Hub and account');
  expect(indexOf({ ...DESKTOP, vpn: true }).map((entry) => entry.title)).not.toContain('Plan and billing');
  expect(matchingSections(hosted, 'invoice').map((entry) => entry.title)).toContain('Plan and billing');
});

it('MOB-010, MOB-013: a phone opens the Logs page from the top of the index, and a computer has no such entry', () => {
  expect(indexOf({ ...DESKTOP, vpn: true, logs: true })[0]).toMatchObject({ title: 'Logs', href: '/logs', listed: true });
  expect(indexOf({ ...DESKTOP, vpn: true }).map((entry) => entry.title)).not.toContain('Logs');
});

it('R-224, OD-THR61: the index is in four groups, and each entry names its group', () => {
  const entries = indexOf({ ...DESKTOP, vpn: true });
  expect(entries.map((entry) => entry.title)).toEqual(['Account', 'Hub', 'Routes in Hosting', 'Notifications', 'Default check settings', 'Data retention', 'Machine updates', 'Stay awake', 'Appearance', 'Local models', 'App and tools', 'MCP', 'Code appearance', 'Code shortcuts', 'Code notifications', 'Integrations', 'API keys', 'VPN', 'Outside connections']);
  expect([...new Set(entries.map((entry) => entry.group))]).toEqual(['Hub and account', 'This computer', 'Code', 'Connections']);
  expect(entries.find((entry) => entry.title === 'Appearance')?.group).toBe('This computer');
});

it('HSE-010: the index still finds Routes, after Hub, and opens it in Hosting', () => {
  const browser = indexOf({ keyStore: false, stayAwake: false, desktopRows: false, mcpPermissions: false, vpn: false });
  expect(browser.map((entry) => entry.id)).not.toContain('settings-code-shortcuts');
  expect(browser.map((entry) => entry.id)).not.toContain('settings-code-notifications');
  expect(browser.slice(0, 2).map((entry) => entry.title)).toEqual(['Account', 'Routes in Hosting']);
  expect(indexOf({ ...DESKTOP, vpn: true }).find((entry) => entry.title === 'Routes in Hosting')?.href).toBe('/hosting/routes');
});


it('indexes conditional local sections only when their content is present', () => {
  const hidden = indexOf({ ...DESKTOP, vpn: false });
  expect(hidden.some((entry) => entry.id === 'settings-local-hub')).toBe(false);
  expect(hidden.some((entry) => entry.id === 'settings-link-devices')).toBe(false);
  const shown = indexOf({ ...DESKTOP, vpn: false, remoteAccess: true, localHub: true, linkDevices: true });
  expect(shown.find((entry) => entry.id === 'settings-remote-access')?.group).toBe('This computer');
  expect(shown.find((entry) => entry.id === 'settings-local-hub')?.group).toBe('This computer');
  expect(shown.find((entry) => entry.id === 'settings-link-devices')?.group).toBe('Hub and account');
});

it.each([
  ['keyboard', 'Code shortcuts'],
  ['code quiet hours', 'Code notifications'],
])('TC6, SET-004: finds the desktop Code setting for %s', (query, title) => {
  const desktop = indexOf({ ...DESKTOP, vpn: false });
  const web = indexOf({ ...DESKTOP, agentThreads: false, vpn: false });
  expect(matchingSections(desktop, query).map((entry) => entry.title)).toContain(title);
  expect(matchingSections(web, query).map((entry) => entry.title)).not.toContain(title);
});

it('ROL-022, SET-006: Machine updates is in Hub and account on every platform, because it is a function of the hub', () => {
  const browser = indexOf({ keyStore: false, stayAwake: false, desktopRows: false, mcpPermissions: false, vpn: false });
  expect(browser.find((entry) => entry.id === 'settings-machine-updates')?.group).toBe('Hub and account');
  const desktop = indexOf({ ...DESKTOP, vpn: true });
  expect(desktop.find((entry) => entry.title === 'Machine updates')?.group).toBe('Hub and account');
});

it.each(['map', 'privacy', 'OpenFreeMap', 'outside'])('SET-004: "%s" finds Outside connections on every platform', (query) => {
  for (const shown of [{ ...DESKTOP, vpn: true }, { keyStore: false, stayAwake: false, desktopRows: false, mcpPermissions: false, vpn: false }]) {
    expect(matchingSections(indexOf(shown), query).map((entry) => entry.title)).toContain('Outside connections');
  }
});
