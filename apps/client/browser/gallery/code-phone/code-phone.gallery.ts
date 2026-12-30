import { expectPhoneFrame, IPHONE } from './phone-frame';
import { hubScreens } from './hub-screens';
import { reconnect, savedProject, largeProject, managedProject, customLocation } from './project-layout';
import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { storedSettings, type ThemeName } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';
import { installCodeAnswers, THREAD } from './answers';

// The Code screens of TH223 and TH225 at the width of a phone and of a narrow window (TH226). Runs with `GALLERY_CODE_PHONE=1`.

const DESKTOP = fileURLToPath(new URL('../../../gallery-shots/code-narrow-desktop/', import.meta.url));
const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-phone/', import.meta.url));
const SIZES = [{ width: 390, height: 844 }, { width: 720, height: 900 }] as const;
const THEMES: readonly ThemeName[] = ['dark', 'light'];

async function openCode(page: Page, theme: ThemeName, width: number): Promise<void> {
  await page.context().addInitScript((stored) => {
    for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
  }, storedSettings({ theme, width, dyslexic: false, folder: '' }));
  await installDesktopShell(page.context(), EVERY_STATE);
  const hub = await installSyntheticHub(page.context(), {});
  await installCodeAnswers(page.context());
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await expect(page.getByRole('button', { name: /Toggle the thread list/ }).or(page.getByRole('button', { name: 'New bot' })).first()).toBeVisible();
}

/** At a narrow width the list is a sheet: open it when the button of the list is there. */
async function showList(page: Page): Promise<void> {
  const bots = page.getByRole('button', { name: 'New bot' });
  if (await bots.isVisible()) return;
  await page.getByRole('button', { name: /Toggle the thread list/ }).click();
  await expect(bots).toBeVisible();
}

async function plusMenu(page: Page): Promise<void> {
  await showList(page);
  await page.getByRole('button', { name: 'New bot' }).click();
  await expect(page.getByRole('menuitem', { name: 'Start from scratch' })).toBeVisible();
}

const SCREENS: readonly { readonly name: string; readonly open: (page: Page) => Promise<void> }[] = [
  { name: 'list', open: showList },
  { name: 'plus-menu', open: plusMenu },
  {
    name: 'new-bot',
    open: async (page) => {
      await plusMenu(page);
      await page.getByRole('menuitem', { name: 'Start from scratch' }).click();
      await expect(page.getByRole('dialog', { name: 'New bot' })).toBeVisible();
    },
  },
  {
    name: 'import-apps',
    open: async (page) => {
      await plusMenu(page);
      await page.getByRole('menuitem', { name: 'Import from another app…' }).click();
      await expect(page.getByRole('dialog', { name: 'Import bots' })).toBeVisible();
    },
  },
  {
    name: 'import-review',
    open: async (page) => {
      await plusMenu(page);
      await page.getByRole('menuitem', { name: 'From a link…' }).click();
      const dialog = page.getByRole('dialog', { name: 'Import bots' });
      await dialog.getByRole('textbox', { name: 'Link' }).fill('https://github.com/acme/anima/tree/main/.claude/agents');
      await dialog.getByRole('button', { name: /Read|Preview|Find|Continue/ }).last().click();
      await expect(page.getByRole('dialog', { name: 'Review the bots' })).toBeVisible();
    },
  },
  {
    name: 'session-start',
    open: async (page) => {
      await showList(page);
      await page.getByRole('button', { name: 'Start a session' }).click();
      await expect(page.getByRole('heading', { name: /What should we build on/ })).toBeVisible();
    },
  },
  {
    name: 'session-warning-open',
    open: async (page) => {
      await showList(page);
      await page.getByRole('button', { name: 'Start a session' }).click();
      await page.getByRole('button', { name: 'A session on the hub can make the hub slow.' }).click();
      await expect(page.getByText(/uses the processor and the memory of the hub/)).toBeVisible();
    },
  },
  {
    name: 'session-runs-on',
    open: async (page) => {
      await showList(page);
      await page.getByRole('button', { name: 'Start a session' }).click();
      await page.getByRole('button', { name: /^Runs on:/ }).click();
      await expect(page.getByRole('option', { name: /studio-mac/ })).toBeVisible();
    },
  },
];

for (const theme of THEMES) {
  for (const size of SIZES) {
    const folder = `${theme}-narrow-desktop-${String(size.width)}`;
    test.describe(`code-${folder}`, () => {
      test.skip(process.env['GALLERY_CODE_PHONE'] !== '1', 'The narrow desktop pictures of Code are made only when asked.');
      test.use({ viewport: size, colorScheme: theme, hasTouch: true });
      test.beforeAll(() => mkdirSync(`${DESKTOP}${folder}`, { recursive: true }));
      SCREENS.forEach((screen, index) => {
        const file = `${String(index + 1).padStart(2, '0')}-${screen.name}.png`;
        test(file, async ({ page }) => {
          await openCode(page, theme, size.width);
          await screen.open(page);
          await page.evaluate(() => document.fonts.ready);
          await page.waitForTimeout(400);
          await page.screenshot({ path: `${DESKTOP}${folder}/${file}` });
        });
      });
    });
  }
}

const PHONE_SCREENS: readonly { readonly name: string; readonly open: (page: Page) => Promise<void> }[] = [
  { name: 'phone-managed', open: managedProject },
  {
    name: 'phone-large', open: largeProject,
  },
  {
    name: 'phone-create', open: customLocation,
  },
  {
    name: 'phone-projects',
    open: async (page) => {
      await page.getByRole('button', { name: 'New thread' }).click();
      await page.getByRole('button', { name: 'Choose project' }).click();
      await expect(page.getByRole('searchbox', { name: 'Find a project' })).toBeVisible();
      await page.getByRole('button', { name: /srv\/work/ }).click();
      await expect(page.getByRole('combobox', { name: 'Requested access' })).toHaveValue('');
    },
  },
  {
    name: 'phone-new-bot',
    open: async (page) => {
      await page.getByRole('button', { name: 'New bot' }).click();
      await expect(page.getByRole('dialog', { name: 'New bot' })).toBeVisible();
    },
  },
  {
    name: 'phone-edit-bot',
    open: async (page) => {
      await page.getByRole('list', { name: 'Bots' }).getByRole('button', { name: /triage/ }).click();
      await page.getByRole('button', { name: 'Edit bot' }).click();
      await expect(page.getByRole('dialog', { name: 'Change triage' })).toBeVisible();
    },
  },
  {
    name: 'phone-workspace',
    open: async (page) => {
      await page.getByRole('button', { name: 'New thread' }).click();
      await page.getByRole('button', { name: 'Choose project' }).click();
      await page.getByRole('button', { name: /Anima-Workspaces/ }).click();
      await page.getByText('Import from GitHub', { exact: true }).click();
      await page.getByPlaceholder('owner/repository').fill('acme/anima');
      const review = page.getByRole('button', { name: 'Review supervised prompt' });
      await review.scrollIntoViewIfNeeded();
      await expect(review).toBeEnabled();
      const dialog = page.getByRole('dialog', { name: 'Project & agent' });
      expect(await dialog.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
    },
  },
  {
    name: 'phone-connect',
    open: async (page) => {
      await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
        if (route.request().postData()?.includes('MobileRemoteTargets') !== true) return route.fallback();
        await route.fulfill({ json: { data: { agentThreadStartTargets: [] } } });
      });
      await page.getByRole('button', { name: 'New thread' }).click();
      await expect(page.getByRole('heading', { name: 'Where should we work?' })).toBeVisible();
      await expect(page.getByRole('button', { name: 'Start thread' })).toBeDisabled();
    },
  },
  { name: 'phone-code-tab', open: async (page) => { await expect(page.getByRole('list', { name: 'Bots' })).toBeVisible(); } },
  {
    name: 'phone-bot-home',
    open: async (page) => {
      await page.getByRole('list', { name: 'Bots' }).getByRole('button', { name: /triage/ }).click();
      await expect(page.getByRole('dialog', { name: 'triage' })).toBeVisible();
    },
  },
  {
    name: 'phone-conversation',
    open: async (page) => {
      await page.goto(`${HUB_ORIGIN}/code?thread=attention`);
      await expect(page.getByRole('list', { name: 'Recent messages' }).getByRole('listitem')).toHaveCount(4);
      const details = page.locator('.conversation-heading summary');
      await details.click();
      await expect(page.getByText('studio-mac · storefront', { exact: true })).toBeVisible();
      await details.click();
      await page.getByRole('button', { name: 'Run tests', exact: true }).click();
      const draft = page.getByRole('textbox', { name: 'Follow-up' });
      await expect(draft).toHaveValue('Run tests');
      const paperclip = page.getByLabel('Add attachment');
      const send = page.getByRole('button', { name: 'Send follow-up' });
      expect((await paperclip.boundingBox())?.y).toEqual((await send.boundingBox())?.y);
      await paperclip.click();
      for (const name of ['Photos', 'Camera', 'Files']) {
        await expect(page.getByRole('button', { name, exact: true })).toBeInViewport({ ratio: 0.98 });
      }
      await paperclip.click();
      await draft.fill('');
      await draft.blur();
      await expect(page.getByRole('button', { name: 'Send follow-up' })).toBeDisabled();
    },
  },
  {
    name: 'phone-schedule',
    open: async (page) => {
      await page.getByRole('list', { name: 'Bots' }).getByRole('button', { name: /triage/ }).click();
      await page.getByRole('button', { name: 'Edit bot' }).click();
      const days = page.getByRole('group', { name: 'Days', exact: true });
      await days.scrollIntoViewIfNeeded();
      const buttons = days.getByRole('button');
      await expect(buttons).toHaveCount(7);
      await expect(buttons.last()).toBeInViewport({ ratio: 1 });
      expect(await days.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
      await buttons.last().click();
      await expect(buttons.last()).toHaveAttribute('aria-pressed', 'true');
    },
  },
  {
    name: 'phone-history-jump',
    open: async (page) => {
      const entries = Array.from({ length: 24 }, (_, i) => ({ ...THREAD.entries[i % 4], sequence: String(i + 1) }));
      await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
        if (!route.request().postData()?.includes('MobileThreadSnapshot')) return route.fallback();
        await route.fulfill({ json: { data: { agentThread: { ...THREAD, entries, lastSequence: '24' } } } });
      });
      await page.goto(`${HUB_ORIGIN}/code?thread=attention`);
      const list = page.getByRole('list', { name: 'Recent messages' });
      await expect(list.getByRole('listitem')).toHaveCount(entries.length);
      const jump = page.getByRole('button', { name: /Jump to latest message/ });
      // The mobile shell can remount the transcript when the layout settles.
      const scrollBack = async () => {
        await list.getByRole('listitem').first().scrollIntoViewIfNeeded();
        expect(await jump.isVisible()).toBe(true);
      };
      await expect(scrollBack).toPass({ timeout: 15_000 });
      await jump.click();
      await expect(list.getByRole('listitem').last()).toBeInViewport();
      await expect(jump).toBeHidden();
      await expect(scrollBack).toPass({ timeout: 15_000 });
      await expect(jump).toBeVisible();
      const bottom = await jump.evaluate((node) => node.getBoundingClientRect().bottom);
      expect(bottom).toBeLessThanOrEqual(await list.evaluate((node) => node.getBoundingClientRect().top));
    },
  },
  ...hubScreens,
  { name: 'phone-saved', open: savedProject },
  { name: 'phone-reconnect', open: reconnect },
  { name: 'phone-refusal', open: (page) => customLocation(page, true) },
  {
    name: 'phone-inspect',
    open: async (page) => {
      await page.goto(`${HUB_ORIGIN}/code?thread=attention`);
      await page.locator('.conversation-heading summary').click();
      for (const name of ['SSH terminal', 'View RDP', 'Control RDP', 'View VNC', 'Control VNC']) {
        await expect(page.getByRole('button', { name, exact: true })).toBeInViewport();
      }
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    },
  },
];

// The shell reads the device from the user agent. A narrow desktop also fits these viewports.
const phones = [
  ...[...SIZES, { width: 320, height: 568 }].map(viewport => ({ viewport, userAgent: IPHONE, label: 'phone' })),
  { viewport: { width: 360, height: 800 }, userAgent: 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36', label: 'android' },
];
for (const { viewport, userAgent, label } of phones) for (const theme of THEMES) {
  const folder = `${theme}-${label}-${String(viewport.width)}`;
  test.describe(`code-phone-${folder}`, () => {
    test.skip(process.env['GALLERY_CODE_PHONE'] !== '1', 'The phone pictures of the Code page are made only when asked.');
    test.use({ viewport, colorScheme: theme, hasTouch: true, isMobile: false, userAgent });
    test.beforeAll(() => mkdirSync(`${FOLDER}${folder}`, { recursive: true }));
    PHONE_SCREENS.forEach((screen, index) => {
      const file = `${String(index + 1).padStart(2, '0')}-${screen.name}.png`;
      test(file, async ({ page }) => {
        await page.context().addInitScript((stored) => {
          for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
        }, storedSettings({ theme, width: viewport.width, dyslexic: false, folder: '' }));
        await installDesktopShell(page.context(), EVERY_STATE);
        const hub = await installSyntheticHub(page.context(), {});
        await installCodeAnswers(page.context(), screen.name === 'phone-large');
        await hub.signIn();
        await page.goto(`${HUB_ORIGIN}/code`);
        await expect(page.getByRole('group', { name: 'Code workspace', exact: true })).toBeVisible();
        await screen.open(page);
        await expectPhoneFrame(page);
        await page.evaluate(() => document.fonts.ready);
        await page.waitForTimeout(400);
        await page.screenshot({ path: `${FOLDER}${folder}/${file}` });
      });
    });
  });
}
