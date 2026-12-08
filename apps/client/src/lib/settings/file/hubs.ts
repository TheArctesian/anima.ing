import type { NotificationSettingsInput } from '$lib/notifications/api';
import { checkThresholds } from '$lib/notifications/settings/days';
import { templateFine, templateProblems } from '$lib/notifications/template/template';
import type { RetentionPeriod, RetentionSubject } from '$lib/retention/api';
import { checkDays, SUBJECTS } from '$lib/retention/periods';

export interface HubSettingsFile {
  notifications?: NotificationSettingsInput;
  retention?: Partial<Record<RetentionSubject, number>>;
}

function object(value: unknown, name: string): Record<string, unknown> {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) throw new Error(`${name} must be an object.`);
  return value as Record<string, unknown>;
}

function keys(value: Record<string, unknown>, allowed: readonly string[]): void {
  if (Object.keys(value).some((key) => !allowed.includes(key))) throw new Error('Unknown hub setting. Check the documented settings file format.');
}

function notifications(value: unknown, placeholders: readonly string[]): NotificationSettingsInput {
  const input = object(value, 'notifications');
  keys(input, ['certificateDays', 'template']);
  if (!Array.isArray(input.certificateDays) || !input.certificateDays.every((day: unknown) => typeof day === 'number' && Number.isInteger(day))) {
    throw new Error('certificateDays must be an array of whole numbers.');
  }
  const days = checkThresholds(input.certificateDays.join(','));
  if (!days.ok) throw new Error(days.message);
  const template = object(input.template, 'template');
  keys(template, ['title', 'body']);
  if (typeof template.title !== 'string' || typeof template.body !== 'string') throw new Error('Template title and body must be text.');
  const draft = { title: template.title, body: template.body };
  const problems = templateProblems(draft, placeholders);
  if (!templateFine(problems)) throw new Error(`Invalid notification template: ${problems.title} ${problems.body}`);
  return { certificateDays: days.days, template: draft };
}

function retention(value: unknown, periods: readonly RetentionPeriod[]): Partial<Record<RetentionSubject, number>> {
  const input = object(value, 'retention');
  keys(input, SUBJECTS.map(({ subject }) => subject));
  const result: Partial<Record<RetentionSubject, number>> = {};
  for (const { subject } of SUBJECTS) {
    if (!(subject in input)) continue;
    const days = input[subject];
    const period = periods.find((candidate) => candidate.subject === subject);
    if (typeof days !== 'number' || !Number.isInteger(days) || !period) throw new Error(`Invalid retention period for ${subject}.`);
    const checked = checkDays(String(days), period);
    if (!checked.ok) throw new Error(`${subject}: ${checked.message}`);
    result[subject] = days;
  }
  return result;
}

export function parseHubSettings(value: unknown, periods: readonly RetentionPeriod[], placeholders: readonly string[]): HubSettingsFile {
  const input = object(value, 'Hub settings');
  keys(input, ['notifications', 'retention']);
  if (Object.keys(input).length === 0) throw new Error('This hub has no settings to apply. Export its settings first.');
  const parsed = {
    ...(input.notifications === undefined ? {} : { notifications: notifications(input.notifications, placeholders) }),
    ...(input.retention === undefined ? {} : { retention: retention(input.retention, periods) }),
  };
  if (!parsed.notifications && Object.keys(parsed.retention ?? {}).length === 0) throw new Error('This hub has no settings to apply.');
  return parsed;
}
