import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../shots';
import { card, ON_TITLE } from '../code-shell/draft';
import { outsideMarked } from '../code-shell/outside';
import { installDesktopShell, type Scenario } from './desktop-shell';
import { EVERY_STATE, HOOKED_FOLDER, OLDER_HOLDER, RUNNER_DOWN, STARTS } from './scenario';

// Only the desktop application shows the page Code (THR-011 to THR-017), so the gallery stands in for its shell: the inbox
// of threads, the open thread and the new-thread draft of each state that the person meets, at each width of the passes.

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/threads/', import.meta.url));
const SETTLE_MS = 400;
/** At this width and below the thread stands under the list, so the picture is the whole page (60rem). */
const NARROW = 960;

interface ThreadsScreen {
  readonly name: string;
  readonly scenario: Scenario;
  readonly open: (page: Page, inbox: Locator) => Promise<void>;
  readonly windowOnly?: true;
}

/** The inbox lists only the threads that the runner started (TH46): here, each thread of the scenario. */
const listed = (scenario: Scenario): Scenario => outsideMarked(scenario, [...scenario.rows, ...scenario.running].map((row) => String(row['id'])));

async function openCode(page: Page): Promise<Locator> {
  await page.goto(`${HUB_ORIGIN}/code`);
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  await expect(inbox.getByLabel('Search threads')).toBeVisible();
  return inbox;
}

/** The shelf Working is shut until the person opens it; its threads are the ones whose program works. */
async function openWorking(inbox: Locator): Promise<void> {
  await inbox.getByRole('button', { name: /^Working/ }).click();
}

/** A new thread in `project`, sent: the draft reads the folder on the first send (THR-046). */
async function startIn(page: Page, inbox: Locator, project: string): Promise<void> {
  await inbox.getByRole('button', { name: 'New thread' }).click();
  await expect(page.getByRole('heading', { name: 'What should we work on?' })).toBeVisible();
  await page.getByRole('group', { name: 'Project and computer' }).getByRole('button').first().click();
  await page.getByRole('option', { name: project, exact: true }).click();
  await page.getByRole('textbox', { name: /^Message/ }).fill('Make the needs-you count of the bar match the list.');
  await page.keyboard.press('Enter');
}

const SCREENS: readonly ThreadsScreen[] = [
  {
    name: 'list',
    scenario: EVERY_STATE,
    open: async (_page, inbox) => {
      await expect(card(inbox, 'Group the accounts on Agent usage')).toBeVisible();
    },
  },
  {
    name: 'list-shelves-open',
    scenario: EVERY_STATE,
    open: async (_page, inbox) => {
      await openWorking(inbox);
      await inbox.getByRole('button', { name: /^Settled/ }).click();
      await expect(card(inbox, 'Fix the flaky batching test')).toBeVisible();
    },
  },
  {
    name: 'archived',
    scenario: EVERY_STATE,
    open: async (_page, inbox) => {
      await inbox.getByRole('button', { name: 'Archived (2)' }).click();
      await expect(card(inbox, 'Spike: WebGPU charts')).toBeVisible();
    },
  },
  {
    name: 'thread-open',
    scenario: EVERY_STATE,
    windowOnly: true,
    open: async (page, inbox) => {
      await card(inbox, 'Why does the gates run stop at limits?').click(ON_TITLE);
      await expect(page.getByText('So the way out of a failed limit')).toBeVisible();
    },
  },
  {
    name: 'approval-diff',
    scenario: EVERY_STATE,
    windowOnly: true,
    open: async (page, inbox) => {
      await card(inbox, 'Group the accounts on Agent usage').click(ON_TITLE);
      await expect(page.getByRole('group', { name: 'File change approval' }).getByRole('button', { name: 'Approve' })).toBeVisible();
    },
  },
  {
    name: 'working-menu',
    scenario: EVERY_STATE,
    windowOnly: true,
    open: async (page, inbox) => {
      // A thread whose program runs: the menu offers to end it, and it is archived only after.
      await openWorking(inbox);
      await card(inbox, 'Fix the flaky batching test').click({ ...ON_TITLE, button: 'right' });
      const menu = page.getByRole('menu', { name: 'Thread actions' });
      await expect(menu.getByRole('menuitem', { name: 'End the program' })).toBeVisible();
      await expect(menu.getByRole('menuitem', { name: 'Archive thread' })).toBeDisabled();
    },
  },
  {
    name: 'starting',
    scenario: EVERY_STATE,
    windowOnly: true,
    open: async (page, inbox) => {
      // The program is setting up: the row says so, and the composer can stop it before its first answer.
      await openWorking(inbox);
      await expect(card(inbox, 'Explain the merge train')).toHaveAccessibleName(/Setting up/);
      await card(inbox, 'Explain the merge train').click(ON_TITLE);
      await expect(page.getByRole('form', { name: 'Composer' }).getByRole('button', { name: 'Stop generation' })).toBeVisible();
    },
  },
  {
    name: 'new-thread-folder-notice',
    scenario: STARTS,
    windowOnly: true,
    open: async (page, inbox) => {
      await startIn(page, inbox, HOOKED_FOLDER.split('/').at(-1) ?? '');
      await expect(page.getByRole('note', { name: 'What this folder runs by itself' })).toBeVisible();
    },
  },
  {
    name: 'new-thread-refused',
    scenario: STARTS,
    windowOnly: true,
    open: async (page, inbox) => {
      await startIn(page, inbox, 'anima');
      await expect(page.getByText('The program did not answer.')).toBeVisible();
    },
  },
  {
    name: 'rename',
    scenario: EVERY_STATE,
    windowOnly: true,
    open: async (_page, inbox) => {
      await card(inbox, 'Why does the gates run stop at limits?').focus();
      await inbox.page().keyboard.press('F2');
      await expect(inbox.getByLabel('Thread title')).toBeFocused();
    },
  },
  {
    name: 'remove-question',
    scenario: EVERY_STATE,
    windowOnly: true,
    open: async (page, inbox) => {
      await card(inbox, 'Port the battery meter').click({ ...ON_TITLE, button: 'right' });
      await page.getByRole('menu', { name: 'Thread actions' }).getByRole('menuitem', { name: 'Remove from the list' }).click();
      await expect(page.getByRole('alertdialog', { name: 'Remove from the list' })).toBeVisible();
    },
  },
  {
    name: 'holder-older',
    scenario: OLDER_HOLDER,
    open: async (page) => {
      await expect(page.getByText(/thread holder is of an older build/)).toBeVisible();
    },
  },
  {
    name: 'runner-not-running',
    scenario: RUNNER_DOWN,
    open: async (page) => {
      await expect(page.getByText(/thread runner of this computer is not running/)).toBeVisible();
    },
  },
];

const numbered = SCREENS.map((screen, index) => ({ screen, file: `${String(index + 1).padStart(2, '0')}-${screen.name}.png` }));

for (const chosen of MODES.filter((mode) => !mode.dyslexic)) {
  test.describe(`threads-${chosen.folder}`, () => {
    test.skip(process.env['GALLERY_THREADS'] !== '1', 'The pictures of the page Code are made only when asked.');
    test.use({ viewport: { width: chosen.width, height: HEIGHT }, colorScheme: chosen.theme });
    for (const { screen, file } of numbered) {
      test(file, async ({ page, context }) => {
        mkdirSync(`${FOLDER}${chosen.folder}`, { recursive: true });
        await context.addInitScript((settings) => {
          for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
        }, storedSettings(chosen));
        await installDesktopShell(context, listed(screen.scenario));
        const hub = await installSyntheticHub(context, {});
        await hub.signIn();
        await screen.open(page, await openCode(page));
        await page.evaluate(() => document.fonts.ready);
        await page.waitForTimeout(SETTLE_MS);
        await page.screenshot({ path: `${FOLDER}${chosen.folder}/${file}`, fullPage: screen.windowOnly !== true || chosen.width <= NARROW });
      });
    }
  });
}
