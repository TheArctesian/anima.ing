import { expect, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import type { Screen } from '../shots';
import { section } from '../steps';

const main = (page: Page) => page.getByRole('navigation', { name: 'Main', exact: true });
const hosting = (page: Page) => page.getByRole('navigation', { name: 'Hosting sections' });
const withExtensions: NonNullable<Screen['fixtures']> = (loaded) => ({ ...loaded, extensionsOn: ['library', 'projects'] });
const desktop = { layout: 'desktop', fixtures: withExtensions, windowOnly: true } as const;
const phone = { layout: 'phone', fixtures: withExtensions, windowOnly: true } as const;

async function appearance(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/settings#settings-appearance`);
  await expect(section(page, 'Appearance')).toBeVisible();
  await expect(main(page).getByRole('link', { name: 'Settings' })).toHaveAttribute('aria-current', 'page');
}

async function sidebar(page: Page): Promise<void> {
  await appearance(page);
  for (const name of ['Library', 'Projects']) await expect(main(page).getByRole('link', { name })).toBeVisible();
  await expect(main(page).getByRole('button', { name: 'Collapse sidebar' })).toHaveAttribute('aria-expanded', 'true');
}

async function hostingSidebar(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/hosting`);
  await expect(main(page).getByRole('button', { name: 'Expand sidebar' })).toHaveAttribute('aria-expanded', 'false');
  await expect(hosting(page).getByRole('button', { name: 'Collapse Hosting sidebar' })).toHaveAttribute('aria-expanded', 'true');
}

async function phoneBar(page: Page): Promise<void> {
  await appearance(page);
  await expect(main(page).getByRole('link')).toHaveCount(5);
}

export const NAVIGATION_SCREENS: readonly Screen[] = [
  { ...desktop, name: 'navigation-settings', open: sidebar },
  { ...desktop, name: 'navigation-sidebar', open: sidebar, target: main },
  {
    ...desktop, name: 'navigation-sessions',
    open: async (page) => {
      await sidebar(page);
      const toggle = main(page).getByRole('button', { name: /^Live sessions,/ });
      await toggle.click();
      const panel = page.getByRole('group', { name: 'Live sessions' });
      await expect(panel).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(panel).toBeHidden();
      await toggle.click();
      await expect(panel).toBeVisible();
    },
  },
  {
    ...desktop, name: 'navigation-compact',
    open: async (page) => {
      await sidebar(page);
      await main(page).getByRole('button', { name: 'Collapse sidebar' }).click();
      await expect(main(page).getByRole('button', { name: 'Expand sidebar' })).toHaveAttribute('aria-expanded', 'false');
    },
  },
  { ...desktop, name: 'navigation-hosting', open: hostingSidebar },
  {
    ...desktop, name: 'navigation-rail',
    open: async (page) => {
      await hostingSidebar(page);
      await hosting(page).getByRole('button', { name: 'Collapse Hosting sidebar' }).click();
      await expect(hosting(page).getByRole('button', { name: 'Expand Hosting sidebar' })).toHaveAttribute('aria-expanded', 'false');
    },
  },
  { ...phone, name: 'navigation-phone-settings', open: phoneBar },
  {
    ...phone, name: 'navigation-phone-hosting',
    open: async (page) => {
      await phoneBar(page);
      const link = main(page).getByRole('link', { name: 'Hosting' });
      await link.tap();
      await expect(link).toHaveAttribute('aria-current', 'page');
      await expect(hosting(page).getByRole('combobox', { name: 'Hosting section' })).toBeVisible();
    },
  },
];
