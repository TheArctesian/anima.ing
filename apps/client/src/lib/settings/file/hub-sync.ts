import type { Hub } from '$lib/hub/hub';
import { notificationsApi } from '$lib/notifications/api';
import { retentionApi } from '$lib/retention/api';
import { SUBJECTS } from '$lib/retention/periods';
import { patchSettingsFile, readSettingsFile } from './bridge';
import { parseHubSettings } from './hubs';

async function current(hub: Hub) {
  const [notifications, retention] = await Promise.all([notificationsApi(hub).settings(), retentionApi(hub).list()]);
  if (!notifications.ok || !retention.ok) throw new Error('Could not read shared hub settings. Check your connection and permissions, then retry.');
  return { notifications: notifications.value, retention: retention.value };
}

export async function exportHubSettings(hub: Hub): Promise<string> {
  const snapshot = await current(hub);
  await patchSettingsFile('hubs', {
    [hub.address.origin]: {
      notifications: { certificateDays: snapshot.notifications.certificateDays, template: { title: snapshot.notifications.template.title, body: snapshot.notifications.template.body } },
      retention: Object.fromEntries(snapshot.retention.map(({ subject, days }) => [subject, days])),
    },
  });
  return 'Current hub settings exported. Edit the file, then apply its hub settings.';
}

export async function applyHubSettings(hub: Hub, refresh: () => void = () => undefined): Promise<string> {
  const document = await readSettingsFile();
  const value = document.hubs?.[hub.address.origin];
  if (value === undefined) throw new Error('No settings for this hub address. Export this hub’s settings first.');
  const snapshot = await current(hub);
  const input = parseHubSettings(value, snapshot.retention, snapshot.notifications.placeholders);
  let applied = 0;
  try {
  if (input.notifications) {
    const result = await notificationsApi(hub).setSettings(input.notifications);
    if (!result.ok) throw new Error('Notification settings were refused. No retention settings were changed. Check your permissions and template.');
    applied++;
  }
  for (const { subject } of SUBJECTS) {
    const days = input.retention?.[subject];
    if (days === undefined) continue;
    const result = await retentionApi(hub).set(subject, days);
    if (!result.ok) throw new Error(`Could not apply ${subject}. ${String(applied)} settings already applied; remaining settings were not changed. Check the hub and retry.`);
    applied++;
  }
  return 'Hub settings applied to all devices. Retention changes take effect at the next daily run.';
  } finally {
    refresh();
  }
}
