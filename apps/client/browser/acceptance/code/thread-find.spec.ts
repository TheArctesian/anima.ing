import { expect, test, type BrowserContext, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expectClearReturn, expectRestoredEnd } from './scroll-return';

const thread = '0190f000-0000-7000-8000-000000000072';
const title = 'Review release checks';
const prompt = 'Check the API version';
const steps = Array.from({ length: 22 }, (_, index) => `Step ${String(index + 1)}. Review the response headers for the client.`);
const reply = ['**API** version: 2.', ...steps, 'The API version matches.'].join('\n\n');

async function install(context: BrowserContext): Promise<void> {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ id: thread, title, program: 'codex', folder: '/work/release',
      state: 'idle', mode: 'ask', started: '@-1', open: [] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: prompt, source: 'person' },
      { thread, seq: 2, change: 'said', event: { kind: 'message', text: reply, parent: null } },
      { thread, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'review-complete' } },
    ],
  });
  await (await installSyntheticHub(context)).signIn();
}

async function openThread(page: Page, touch: boolean): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  if (touch) await page.getByRole('button', { name: /Toggle the thread list/ }).tap();
  const row = page.getByRole('button', { name: /^Codex Pinned\. Review release checks/ });
  if (touch) {
    await row.tap();
    await expect(row).not.toBeInViewport();
  } else await row.press('Enter');
  await expect(page.getByText(prompt, { exact: true })).toBeVisible();
}

async function visibleHighlight(page: Page): Promise<string> {
  return page.evaluate(() => {
    const current = CSS.highlights.get('code-find-current')?.values().next().value;
    if (!(current instanceof Range)) return '';
    const frame = current.startContainer.parentElement?.closest('[data-code-conversation]')?.getBoundingClientRect();
    const search = document.querySelector('[role="search"][aria-label="Find in thread"]')?.getBoundingClientRect();
    if (!frame || !search) return 'missing search or conversation';
    const rects = [...current.getClientRects()];
    const visible = rects.length > 0 && rects.every(({ left, right, top, bottom }) =>
      left >= frame.left && right <= frame.right && top >= Math.max(frame.top, search.bottom) && bottom <= frame.bottom);
    return visible ? current.toString() : 'obscured';
  });
}

for (const touch of [false, true]) {
  const viewport = touch ? { width: 390, height: 844 } : { width: 1280, height: 800 };
  test.describe(`DS-10: Code thread search at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });

    for (const theme of ['dark', 'light']) {
      test(`find wraps across the prompt and Markdown reply in ${theme}`, async ({ context, page }, info) => {
        await install(context);
        await page.addInitScript(({ theme, palette }) => {
          localStorage.setItem('anima.theme', theme);
          localStorage.setItem('anima.palette', palette);
        }, { theme, palette: touch ? 'nord' : 'graphite' });
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await openThread(page, touch);
        const open = page.getByRole('button', { name: 'Find in thread', exact: true });
        if (touch) await open.tap();
        else await open.press('Enter');

        const panel = page.getByRole('search', { name: 'Find in thread' });
        const field = panel.getByRole('searchbox');
        const next = panel.getByRole('button', { name: 'Next match' });
        const previous = panel.getByRole('button', { name: 'Previous match' });
        await expect(field).toBeFocused();
        await expect(next).toBeDisabled();
        await field.fill('missing phrase');
        await expect(panel).toContainText('0/0');
        await expect(previous).toBeDisabled();
        await expect(next).toBeDisabled();

        await field.fill('api version');
        const match = async (position: number): Promise<void> => {
          await expect(panel).toContainText(`${String(position)}/3`);
          await expect.poll(() => visibleHighlight(page)).toBe('API version');
        };
        await match(1);
        const lane = page.getByRole('region', { name: 'Conversation', exact: true });
        const end = page.getByRole('button', { name: 'Scroll to end' });
        await expectClearReturn(lane, end, touch);
        await page.screenshot({ path: info.outputPath('first.png'), animations: 'disabled' });
        if (touch) await previous.tap();
        else await field.press('Shift+Enter');
        await match(3);
        await page.screenshot({ path: info.outputPath('last.png'), animations: 'disabled' });
        if (touch) await next.tap();
        else await field.press('Enter');
        await match(1);
        if (touch) await next.tap();
        else await field.press('Enter');
        await match(2);
        if (touch) await panel.getByRole('button', { name: 'Close find' }).tap();
        else await field.press('Escape');
        await expect(panel).toBeHidden();
        await expect.poll(() => visibleHighlight(page)).toBe('');
        if (!touch) await expect(open).toBeFocused();
        await expectClearReturn(lane, end, touch);
        if (touch) await end.tap();
        else await end.press('Enter');
        await expect(end).toBeHidden();
        await expectRestoredEnd(lane, touch);
      });
    }
  });
}
