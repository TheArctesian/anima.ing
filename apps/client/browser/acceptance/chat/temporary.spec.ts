import { expect, test, type Locator, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const saved = 'Review local maintenance tasks';
const prompt = 'List temporary maintenance windows';
const warning = 'This chat is temporary because the signed-in account could not be verified.';
const plainChat = {
  model: 'local-model', prompt,
  reply: 'root = Table("Maintenance windows", [["Service","Time"],["Reporting","Saturday 08:00"]])',
};

async function activate(button: Locator, touch: boolean): Promise<void> {
  if (touch) await button.tap();
  else await button.press('Enter');
}

/** Read only the disposable synthetic conversation records, excluding unrelated session data. */
async function records(page: Page): Promise<string[]> {
  return page.evaluate(() => Object.keys(localStorage)
    .filter(key => key.startsWith('anima.plain-chat.conversation.v1:'))
    .sort().map(key => localStorage.getItem(key) ?? ''));
}

async function openUnverified(page: Page, touch: boolean): Promise<void> {
  let release = (): void => undefined;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as { query: string };
    if (getOperationAST(parse(body.query))?.name?.value !== 'Me') return route.fallback();
    await waiting;
    await route.fulfill({ json: { data: { me: null }, errors: [{ message: 'Account unavailable' }] } });
  });
  try {
    await activate(page.getByRole('button', { name: 'Chat mode', exact: true }), touch);
    await expect(page.getByText('Opening local chat…')).toBeInViewport();
    await expect(page.getByRole('textbox', { name: 'Message' })).toHaveCount(0);
    await expect(page.getByText(saved)).toHaveCount(0);
  } finally {
    release();
  }
  await expect(page.getByText(warning)).toBeInViewport({ ratio: 1 });
  await page.unroute('**/graphql');
}

function observeReply(): void {
  const gaps: number[] = [];
  Reflect.set(window, '__replyGaps', gaps);
  function measure(): void {
    const bubble = document.querySelector('.chat .bubble');
    const table = document.querySelector('.chat .exchange table');
    if (bubble && table) gaps.push(table.getBoundingClientRect().top - bubble.getBoundingClientRect().bottom);
    requestAnimationFrame(measure);
  }
  requestAnimationFrame(measure);
}

async function temporaryReply(page: Page, touch: boolean): Promise<void> {
  const composer = page.getByRole('form', { name: 'Chat composer' });
  const message = composer.getByRole('textbox', { name: 'Message' });
  await expect(page.getByRole('button', { name: 'Toggle the chat list' })).toHaveCount(0);
  await expect(message).toBeEmpty();
  await expect(composer.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
  await message.fill(prompt);
  await page.evaluate(observeReply);
  if (touch) await composer.getByRole('button', { name: 'Send', exact: true }).tap();
  else await message.press('Enter');
  const table = page.getByRole('table', { name: 'Maintenance windows' });
  await expect(table.getByRole('columnheader')).toHaveText(['Service', 'Time']);
  await expect(table.getByRole('cell')).toHaveText(['Reporting', 'Saturday 08:00']);
  await expect(page.locator('.chat .bubble')).toHaveCSS('translate', 'none');
  await expect(page.locator('.chat .exchange')).toHaveCSS('translate', 'none');
  await expect.poll(() => page.evaluate(() => (Reflect.get(window, '__replyGaps') as number[]).length)).toBeGreaterThan(0);
  const gaps = await page.evaluate(() => Reflect.get(window, '__replyGaps') as number[]);
  expect(Math.min(...gaps)).toBeGreaterThanOrEqual(0);
  await expect(table).toBeInViewport({ ratio: 1 });
  await expect(page.getByText(warning)).toBeInViewport({ ratio: 1 });
  await expect(message).toBeInViewport({ ratio: 1 });
}

for (const viewport of [{ width: 1280, height: 800 }, { width: 390, height: 844 }, { width: 320, height: 680 }]) {
  const touch = viewport.width < 640;
  test.describe(`Chat verification at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`keep the saved draft isolated through a temporary chat in ${theme}`, async ({ page, context }, info) => {
        await installDesktopShell(context, { ...EVERY_STATE, plainChat });
        await (await installSyntheticHub(context)).signIn();
        await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await page.goto(`${HUB_ORIGIN}/code`);
        const message = page.getByRole('textbox', { name: 'Message' });
        await activate(page.getByRole('button', { name: 'Chat mode', exact: true }), touch);
        await message.fill(saved);
        await expect.poll(async () => (await records(page)).some(record => record.includes(saved))).toBe(true);
        await activate(page.getByRole('button', { name: 'Code mode', exact: true }), touch);
        await page.reload();
        await expect(page.getByRole('button', { name: 'Code mode', exact: true })).toHaveAttribute('aria-pressed', 'true');
        const before = await records(page);
        await openUnverified(page, touch);
        await temporaryReply(page, touch);
        await page.screenshot({ path: info.outputPath('temporary.png'), animations: 'disabled' });
        expect(await records(page)).toEqual(before);
        await page.reload();
        await expect(message).toHaveText(saved);
        await expect(page.getByText(warning)).toHaveCount(0);
        await expect(page.getByRole('table', { name: 'Maintenance windows' })).toHaveCount(0);
        const list = page.getByRole('button', { name: 'Toggle the chat list' });
        await expect(list).toHaveAttribute('aria-pressed', String(!touch));
        await page.screenshot({ path: info.outputPath('verified.png'), animations: 'disabled' });
      });
    }
  });
}
