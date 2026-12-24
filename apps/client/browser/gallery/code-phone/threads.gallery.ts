import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page, type Route } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { storedSettings } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';
import { installCodeAnswers } from './answers';

// The threads of other computers on a phone: settle and snooze from the row and in the thread, and earlier turns by scrolling. Runs with `GALLERY_CODE_PHONE=1`.

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-phone/threads/', import.meta.url));
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148';
const NONE = { settledAt: null, unsettledAt: null, snoozedAt: null, snoozedUntil: null, wokeAt: null };
const LAST = 120;

const ago = (minutes: number): string => new Date(Date.now() - minutes * 60_000).toISOString();

function entry(sequence: number) {
  const content = sequence % 2 === 1
    ? { change: 'prompt', text: `Question ${String(sequence)}` }
    : { change: 'said', event: { kind: 'message', text: `Answer ${String(sequence)}. The change is in the working tree and the checks pass on both sizes.` } };
  return { sequence: String(sequence), content };
}
const range = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, index) => entry(from + index));

/** The hub keeps the marks that the phone sends, as the real one does. */
async function serveThreads(page: Page): Promise<void> {
  const row = (id: string, title: string, state: string, program: string) => ({
    id, deviceId: 'dev-2', onHub: false, program, state, title, activityAt: ago(5), promptedAt: ago(9), repository: 'storefront', question: null, marks: { ...NONE } as Record<string, string | null | undefined>,
  });
  const rows = [row('grok-1', 'Tidy the order summary', 'idle', 'grok'), row('codex-1', 'Run integration tests', 'working', 'codex'), row('claude-1', 'Read the audit', 'idle', 'claude_code')];
  const answers: Record<string, (variables: Record<string, unknown>) => unknown> = {
    MobileThreadInbox: () => ({ agentThreads: { nodes: rows, pageInfo: { hasNextPage: false, endCursor: null } } }),
    MobileThreadSnapshot: ({ id }) => ({ agentThread: { summary: rows.find((each) => each.id === id), entries: range(LAST - 63, LAST), lastSequence: String(LAST) } }),
    MobileThreadSummaryRefresh: ({ id }) => ({ agentThread: { summary: rows.find((each) => each.id === id), lastSequence: String(LAST) } }),
    MobileThreadHistory: ({ beforeSequence }) => ({ agentThreadHistory: range(Math.max(1, Number(beforeSequence) - 30), Number(beforeSequence) - 1) }),
    MobileMarkThread: ({ thread, change }) => {
      const found = rows.find((each) => each.id === thread);
      const { kind, until } = change as { kind: string; until?: string };
      const marks = { SETTLE: { settledAt: ago(0) }, UNSETTLE: { unsettledAt: ago(0) }, SNOOZE: { snoozedAt: ago(0), snoozedUntil: until }, WAKE: { wokeAt: ago(0) } }[kind];
      if (found) found.marks = { ...NONE, ...marks };
      return { markAgentThread: found };
    },
  };
  await page.route(`${HUB_ORIGIN}/graphql`, async (route: Route) => {
    const body = route.request().postDataJSON() as { query: string; variables: Record<string, unknown> };
    const answer = answers[/^\s*(?:query|mutation) (\w+)/u.exec(body.query)?.[1] ?? ''];
    await (answer === undefined ? route.fallback() : route.fulfill({ json: { data: answer(body.variables) } }));
  });
}

test.skip(process.env['GALLERY_CODE_PHONE'] !== '1', 'The phone pictures of the Code page are made only when asked.');
test.use({ viewport: { width: 390, height: 844 }, userAgent: IPHONE, hasTouch: true, isMobile: false, colorScheme: 'dark' });
test.beforeAll(() => mkdirSync(FOLDER, { recursive: true }));

test.beforeEach(async ({ page }) => {
  await page.context().addInitScript((stored) => {
    for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
  }, storedSettings({ theme: 'dark', width: 390, dyslexic: false, folder: '' }));
  await installDesktopShell(page.context(), EVERY_STATE);
  const hub = await installSyntheticHub(page.context(), {});
  await installCodeAnswers(page.context());
  await hub.signIn();
  await serveThreads(page);
});

const shot = (page: Page, name: string) => page.screenshot({ path: `${FOLDER}${name}.png` });

test('a thread settles and snoozes from its row', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/code`);
  const settle = page.getByRole('button', { name: 'Settle Tidy the order summary' });
  await expect(settle).toBeAttached();
  await shot(page, 'inbox');
  await settle.scrollIntoViewIfNeeded();
  await page.waitForTimeout(400);
  await shot(page, 'row-actions');
  const box = await settle.boundingBox();
  expect(Math.min(box?.width ?? 0, box?.height ?? 0)).toBeGreaterThanOrEqual(44);
  await settle.click();
  await expect(settle).toHaveCount(0);
  await page.getByRole('button', { name: 'Snooze Read the audit' }).click();
  await expect(page.getByRole('dialog', { name: 'Snooze' })).toBeVisible();
  await page.waitForTimeout(400);
  await shot(page, 'snooze');
  await page.getByRole('dialog', { name: 'Snooze' }).getByRole('button').filter({ hasText: /hour|Tomorrow/u }).first().click();
  await expect(page.getByRole('button', { name: 'Snooze Read the audit' })).toHaveCount(0);
  await shot(page, 'marked');
});

test('a thread opens at its end, loads earlier turns by scrolling and settles in place', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/code?thread=grok-1`);
  await expect(page.getByText(`Answer ${String(LAST)}.`, { exact: false })).toBeInViewport();
  await page.waitForTimeout(400);
  await shot(page, 'conversation');
  await expect(page.getByText('Question 55', { exact: true })).toHaveCount(0);
  const anchor = await page.getByText('Question 57', { exact: true }).elementHandle();
  if (anchor === null) throw new Error('Missing first question');
  await anchor.evaluate((node) => { node.scrollIntoView({ block: 'center' }); });
  const oldTop = await anchor.evaluate((node) => node.getBoundingClientRect().top);
  await expect(page.getByText('Question 27', { exact: true })).toBeAttached();
  await page.waitForTimeout(300);
  expect(Math.abs(await anchor.evaluate((node) => node.getBoundingClientRect().top) - oldTop)).toBeLessThan(2);
  await expect(page.getByRole('button', { name: 'Jump to latest message', exact: true })).toBeVisible();
  await shot(page, 'earlier');
  await page.getByRole('button', { name: 'Settle Tidy the order summary' }).first().click();
  await expect(page.getByRole('button', { name: 'Un-settle Tidy the order summary' }).first()).toBeVisible();
  await page.locator('.conversation-heading summary').click();
  await page.waitForTimeout(400);
  await shot(page, 'details');
});
