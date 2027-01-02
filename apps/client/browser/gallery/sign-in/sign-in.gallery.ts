import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, type Page, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../shots';
import { installDesktopShell, type Scenario } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

/** The sign-in of GitHub Copilot and OpenCode on this computer (THR-358), with made answers: nothing reaches a vendor. */
const FOLDER = fileURLToPath(new URL('../../../gallery-shots/sign-in/', import.meta.url));
const THREAD = '0190b000-0000-7000-8000-000000000021';
const TITLE = 'Add a test for the empty cart';
const PAGE = 'https://github.com/login/oauth/authorize?client_id=Ov23ctDVkRmgkPke0Mmm&redirect_uri=http%3A%2F%2F127.0.0.1%3A50123%2Fcallback&state=made&code_challenge=made&code_challenge_method=S256';

type Program = 'copilot' | 'opencode';
const SIGNED_OUT = { state: 'failed', signed_out: true };

function scenario(program: Program, signIn: Record<string, unknown> | undefined, status: Record<string, unknown> = SIGNED_OUT): Scenario {
  const row = {
    id: THREAD, program, title: TITLE, folder: '/Users/you/shop', mode: 'ask', model: null, session: null, state: 'stopped', started: '@-1', open: [],
    ended: 'The program is not signed in on this computer.', signed_out: true,
  };
  const answer = { outcome: 'sign_in', ...(signIn === undefined ? {} : { sign_in: { program, with: 'github_copilot', ...signIn } }) };
  return {
    ...EVERY_STATE,
    running: [row],
    updates: [{ thread: THREAD, seq: 1, change: 'prompt', text: TITLE, source: 'person' }],
    answers: {
      sign_in: answer, sign_in_state: answer,
      models: { outcome: 'models', models: [], programs: [{ program: 'copilot', ...status }, { program: 'opencode', ...status }] },
    },
  };
}

const DEVICE = { phase: 'waiting', page: 'https://github.com/login/device', code: 'WDJB-MJHT' };
const SIGNED_IN = { state: 'listed' };

interface Shot { readonly name: string; readonly scenario: Scenario; readonly show: (page: Page) => Promise<void> }

async function thread(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  const row = page.getByText(TITLE).first();
  await expect(row).toBeAttached();
  if (!(await row.isVisible())) await page.getByRole('button', { name: /^Toggle the thread list/ }).click();
  await row.click();
  await expect(page.getByRole('region', { name: /^Sign in to/ })).toBeVisible();
}

const integration = (program: Program) => async (page: Page): Promise<void> => {
  await page.goto(`${HUB_ORIGIN}/settings?integration=agent-${program}#settings-integrations`);
  await expect(page.getByRole('heading', { name: 'On this computer' })).toBeVisible();
  await page.getByRole('heading', { name: 'On this computer' }).scrollIntoViewIfNeeded();
};

const SHOTS: readonly Shot[] = [
  { name: '01-thread-copilot', scenario: scenario('copilot', undefined), show: thread },
  { name: '02-thread-waiting', scenario: scenario('copilot', { phase: 'waiting', page: PAGE }), show: thread },
  {
    name: '03-thread-signed-in', scenario: scenario('copilot', { phase: 'already_signed_in' }),
    show: async (page) => { await thread(page); await page.getByRole('button', { name: 'Sign in with GitHub' }).click(); await expect(page.getByRole('button', { name: 'Send the prompt again' })).toBeVisible(); },
  },
  { name: '04-thread-opencode', scenario: scenario('opencode', undefined), show: thread },
  { name: '05-copilot', scenario: scenario('copilot', undefined), show: integration('copilot') },
  { name: '06-copilot-signed-in', scenario: scenario('copilot', undefined, SIGNED_IN), show: integration('copilot') },
  { name: '07-copilot-missing', scenario: scenario('copilot', undefined, { state: 'missing' }), show: integration('copilot') },
  { name: '08-opencode', scenario: scenario('opencode', undefined), show: integration('opencode') },
  { name: '09-opencode-code', scenario: scenario('opencode', DEVICE), show: integration('opencode') },
  {
    name: '10-opencode-key', scenario: scenario('opencode', undefined),
    show: async (page) => { await integration('opencode')(page); await page.getByRole('button', { name: /^A key of another provider/ }).click(); await expect(page.getByLabel('API key', { exact: true })).toBeFocused(); },
  },
  { name: '11-opencode-signed-in', scenario: scenario('opencode', undefined, SIGNED_IN), show: integration('opencode') },
  {
    name: '12-copilot-refused', scenario: scenario('copilot', { phase: 'refused' }),
    show: async (page) => { await integration('copilot')(page); await page.getByRole('button', { name: 'Sign in with GitHub' }).click(); await expect(page.getByText('GitHub did not approve the sign-in.')).toBeVisible(); },
  },
];

for (const chosen of MODES.filter((mode) => !mode.dyslexic && mode.width === 1280)) {
  for (const width of [1280, 390]) {
    const folder = `${chosen.theme}-${String(width)}`;
    test.describe(`sign-in-${folder}`, () => {
      test.skip(process.env['GALLERY_SIGN_IN'] !== '1', 'The pictures of the sign-in are made only when asked.');
      test.use({ viewport: { width, height: width === 390 ? 844 : HEIGHT }, colorScheme: chosen.theme });
      for (const shot of SHOTS) {
        test(shot.name, async ({ page }) => {
          mkdirSync(`${FOLDER}${folder}`, { recursive: true });
          await page.context().addInitScript((settings) => {
            for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
          }, storedSettings({ ...chosen, width, folder }));
          await installDesktopShell(page.context(), shot.scenario);
          const hub = await installSyntheticHub(page.context(), {});
          await hub.signIn();
          await shot.show(page);
          await page.evaluate(() => document.fonts.ready);
          await page.waitForTimeout(400);
          await page.screenshot({ path: `${FOLDER}${folder}/${shot.name}.png` });
        });
      }
    });
  }
}
