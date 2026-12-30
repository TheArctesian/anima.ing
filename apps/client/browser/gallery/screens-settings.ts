import { HUB_ORIGIN } from '../synthetic/access';
import { expect, type Page } from '@playwright/test';
import type { Screen } from './shots';
import { openDevices, openedDialog, openSettings, section } from './steps';
import { POOL_ANSWER } from '../../src/lib/hosted/usage/usage.fixture.ts';

// The Updates section is desktop only (UPD-001), so the web client the gallery drives never shows it.

const SECTIONS = ['Account', 'Appearance', 'Notifications', 'Default check settings', 'Data retention', 'API keys', 'VPN'] as const;

async function openPopulatedSection(page: Page, name: (typeof SECTIONS)[number]): Promise<void> {
  await openSettings(page, name);
  if (name === 'VPN') await expect(section(page, name).getByText('router-lab').first()).toBeVisible();
}

function sectionScreen(name: (typeof SECTIONS)[number]): Screen {
  return {
    name: `settings-${name.toLowerCase().replaceAll(' ', '-')}`,
    open: (page) => openPopulatedSection(page, name),
    target: (page) => section(page, name),
  };
}

function channelDialog(slug: string, channel: string): Screen {
  return {
    name: `settings-edit-channel-${slug}`,
    open: async (page) => {
      await openSettings(page, 'Notifications');
      await page.getByRole('button', { name: `Edit ${channel}`, exact: true }).click();
      await openedDialog(page);
    },
    target: (page) => page.getByRole('dialog'),
  };
}

/** The nav bar's meter of the monthly usage, with a sample of each category (HM-T72). */
function usageMeter(name: string, collapsed: boolean): Screen {
  return {
    name,
    open: async (page) => {
      const parts = [{ part: 'hub', hub: 'h2', always_on: true, percent: 24 }, { part: 'compute', always_on: false, percent: 13 }, { part: 'vpn_exit', always_on: false, percent: 5 }];
      await page.addInitScript((origin) => { localStorage.setItem('anima.hostedHub', origin); }, HUB_ORIGIN);
      await page.route('**/_door/usage', (route) => route.fulfill({ json: { ...POOL_ANSWER, budget: { ...POOL_ANSWER.budget, parts } } }));
      await openDevices(page);
      if (collapsed) await page.getByRole('button', { name: 'Collapse sidebar' }).click();
      await page.getByRole('button', { name: 'Monthly usage: 42% used' }).hover();
      await expect(page.getByRole('group', { name: 'Monthly usage' })).toBeVisible();
    },
    windowOnly: true,
  };
}

/** A hosted hub (HM-T68): the mark of the hosted hub, and the door answers with the sample figures of the fixture (R-434). */
const planAndBilling: Screen = {
  name: 'settings-plan-and-billing',
  open: async (page) => {
    await page.addInitScript((origin) => { localStorage.setItem('anima.hostedHub', origin); }, HUB_ORIGIN);
    await page.route('**/_door/usage', (route) => route.fulfill({ json: { ...POOL_ANSWER, owes: false } }));
    await page.goto(`${HUB_ORIGIN}/settings`);
    await page.getByRole('link', { name: 'Plan and billing', exact: true }).click();
    await expect(page.getByText('Hobby', { exact: true })).toBeVisible();
  },
  target: (page) => section(page, 'Plan and billing'),
};

export const SETTINGS_SCREENS: readonly Screen[] = [
  {
    name: 'extensions-list',
    open: async (page) => {
      await page.goto(`${HUB_ORIGIN}/extensions`);
      await page.getByText('Projects', { exact: true }).waitFor();
    },
  },
  {
    name: 'extensions-grid',
    open: async (page) => {
      await page.goto(`${HUB_ORIGIN}/extensions`);
      await page.getByRole('radio', { name: 'Grid' }).click();
      await page.getByText('Projects', { exact: true }).waitFor();
    },
  },
  { name: 'settings-page', open: openSettings },
  ...SECTIONS.map(sectionScreen),
  planAndBilling,
  usageMeter('nav-usage-meter', false),
  usageMeter('nav-usage-meter-rail', true),
  {
    name: 'settings-scrolled-to-end',
    open: async (page) => {
      await openPopulatedSection(page, 'VPN');
      await section(page, 'VPN').scrollIntoViewIfNeeded();
      await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
    },
    windowOnly: true,
  },
  {
    name: 'settings-scrolled-to-notifications',
    open: async (page) => {
      await openSettings(page, 'Notifications');
      await section(page, 'Notifications').scrollIntoViewIfNeeded();
    },
    windowOnly: true,
  },
  {
    name: 'settings-add-channel',
    open: async (page) => {
      await openSettings(page, 'Notifications');
      await page.getByRole('button', { name: 'Add channel' }).click();
      await openedDialog(page);
    },
    target: (page) => page.getByRole('dialog'),
  },
  channelDialog('webhook', 'ops-webhook'),
  channelDialog('email', 'ops-email'),
  channelDialog('ntfy', 'phone-ntfy'),
  channelDialog('apprise', 'apprise-bridge'),
  {
    name: 'settings-delete-channel-confirm',
    open: async (page) => {
      await openSettings(page, 'Notifications');
      await page.getByRole('button', { name: 'Delete ops-webhook' }).click();
      await openedDialog(page);
    },
    windowOnly: true,
  },
  {
    name: 'settings-scoped-application-history',
    open: async (page) => {
      await openSettings(page, 'API keys');
      await page.getByRole('button', { name: 'Create API key' }).click();
      const dialog = await openedDialog(page, 'Create API key');
      await dialog.getByLabel('Name', { exact: true }).fill('charts-history');
      await dialog.getByRole('radio', { name: /^Write/ }).check();
      await dialog.getByRole('radio', { name: 'An AI agent' }).check();
      await dialog.getByRole('checkbox', { name: 'Grant scoped history' }).check();
      await dialog.getByLabel('Application UUID').fill('a2000000-0000-4000-8000-000000000001');
      await dialog.getByLabel('Machine UUID').fill('a2000000-0000-4000-8000-000000000002');
      await dialog.getByLabel('Grant expiry in local time').fill('2027-01-20T18:00');
      await expect(dialog.getByRole('button', { name: 'Add a pair' })).toBeVisible();
    },
    target: (page) => page.getByRole('dialog', { name: 'Create API key' }),
  },
  {
    name: 'settings-revoke-key-confirm',
    open: async (page) => {
      await openSettings(page, 'API keys');
      await page.getByRole('button', { name: 'Revoke metrics-scrape' }).click();
      await openedDialog(page);
    },
    windowOnly: true,
  },
  {
    name: 'settings-retention-invalid',
    open: async (page) => {
      await openSettings(page, 'Data retention');
      const field = page.getByRole('spinbutton', { name: 'Events' });
      await field.fill('1');
      await page.getByRole('button', { name: 'Save Events' }).click();
      await expect(field).toBeVisible();
    },
    target: (page) => section(page, 'Data retention'),
  },
];
