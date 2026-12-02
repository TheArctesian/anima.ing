import { beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { applyHubSettings, exportHubSettings } from './hub-sync';

const file = vi.hoisted(() => ({ read: vi.fn(), patch: vi.fn() }));
vi.mock('./bridge', () => ({ readSettingsFile: file.read, patchSettingsFile: file.patch }));

const notifications = { certificateDays: [21, 7], template: { title: '{device}', body: 'Needs attention' } };
const periods = [
  { subject: 'HEARTBEATS', days: 30, minDays: 1, maxDays: 365, defaultDays: 30 },
  { subject: 'EVENTS', days: 90, minDays: 30, maxDays: 365, defaultDays: 90 },
];
const snapshot = {
  NotificationSettings: { notificationSettings: { ...notifications, placeholders: ['{device}'] } },
  Retention: { retention: periods },
};

beforeEach(() => {
  file.read.mockReset();
  file.patch.mockReset().mockResolvedValue(undefined);
});

it('does not contact or mutate the current hub when the file only names another hub', async () => {
  const connection = fakeHub(snapshot);
  file.read.mockResolvedValue({ version: 1, hubs: { 'https://another.test': { notifications } } });
  await expect(applyHubSettings(connection.hub)).rejects.toThrow('No settings for this hub address');
  expect(connection.requests).toEqual([]);
  expect(file.patch).not.toHaveBeenCalled();
});

it('validates every retention edit before sending even valid notification changes', async () => {
  const connection = fakeHub(snapshot);
  file.read.mockResolvedValue({ version: 1, hubs: {
    'https://hub.test': { notifications, retention: { HEARTBEATS: 14, EVENTS: 29 } },
  } });
  const refresh = vi.fn();
  await expect(applyHubSettings(connection.hub, refresh)).rejects.toThrow('EVENTS');
  expect(refresh).not.toHaveBeenCalled();
  expect(connection.requests.map(({ operation }) => operation).sort()).toEqual(['NotificationSettings', 'Retention']);
  expect(file.patch).not.toHaveBeenCalled();
});

it('exports only editable defaults, without extra response fields or another hub snapshot', async () => {
  const connection = fakeHub({
    ...snapshot,
    NotificationSettings: { notificationSettings: {
      ...snapshot.NotificationSettings.notificationSettings,
      token: 'synthetic-token-do-not-export', channels: [{ password: 'synthetic-password-do-not-export' }],
    } },
  });
  file.read.mockResolvedValue({ version: 1, hubs: { 'https://another.test': { retention: { EVENTS: 60 } } } });
  await exportHubSettings(connection.hub);
  expect(file.patch).toHaveBeenCalledExactlyOnceWith('hubs', {
    'https://hub.test': { notifications, retention: { HEARTBEATS: 30, EVENTS: 90 } },
  });
  expect(connection.requests.map(({ operation }) => operation).sort()).toEqual(['NotificationSettings', 'Retention']);
});

it('reports partial success and stops subsequent mutations after a retention refusal', async () => {
  const connection = fakeHub({
    ...snapshot,
    SetNotificationSettings: { setNotificationSettings: snapshot.NotificationSettings.notificationSettings },
    SetRetention: { code: 'forbidden', message: 'Not allowed' },
  });
  file.read.mockResolvedValue({ version: 1, hubs: {
    'https://hub.test': { notifications, retention: { HEARTBEATS: 14, EVENTS: 60 } },
  } });
  const refresh = vi.fn();
  await expect(applyHubSettings(connection.hub, refresh)).rejects.toThrow('1 settings already applied; remaining settings were not changed');
  expect(refresh).toHaveBeenCalledOnce();
  expect(connection.requests.filter(({ operation }) => operation.startsWith('Set'))).toEqual([
    { operation: 'SetNotificationSettings', variables: { input: notifications } },
    { operation: 'SetRetention', variables: { subject: 'HEARTBEATS', days: 14 } },
  ]);
  expect(file.patch).not.toHaveBeenCalled();
});

it('refuses an empty retention edit instead of claiming hub settings were applied', async () => {
  const connection = fakeHub(snapshot);
  file.read.mockResolvedValue({ version: 1, hubs: { 'https://hub.test': { retention: {} } } });
  await expect(applyHubSettings(connection.hub)).rejects.toThrow('no settings to apply');
  expect(connection.requests.filter(({ operation }) => operation.startsWith('Set'))).toEqual([]);
});
