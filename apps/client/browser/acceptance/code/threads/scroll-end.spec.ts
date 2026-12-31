import type { BrowserContext, Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { expectClearReturn, expectRestoredEnd } from '../scroll-return';

const thread = '0190f000-0000-7000-8000-000000000072';
const title = 'Review release checks';
const last = 'All release checks passed.';
const reply = [...Array.from({ length: 24 }, (_, i) => 'Step ' + String(i + 1) + ' · Überprüfung der Konfiguration für den nächsten Standort.'), last].join('\n\n');

async function install(context: BrowserContext) {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ id: thread, title, program: 'codex', folder: '/work/release',
      state: 'idle', mode: 'ask', started: '@-1', open: [] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: 'Review the release.', source: 'person' },
      { thread, seq: 2, change: 'said', event: { kind: 'message', text: reply, parent: null } },
      { thread, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'review-complete' } },
    ],
  });
}

async function checkBoundaryKeys(lane: Locator) {
  // Keep the keyboard on the lane through both boundary keys.
  await lane.press('Home');
  await expect.poll(() => lane.evaluate(node => node.scrollTop)).toBe(0);
  await expect(lane).toBeFocused();
  await lane.press('End');
  await expectRestoredEnd(lane, false);
  await expect(lane).toBeFocused();
}

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

for (const [width, scale, theme] of [[320, 200, 'dark'], [390, 100, 'light']] as const) {
  test('DS-10: return to the latest Code reply by touch and keyboard at ' + String(width) + 'px', async ({ context, page, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 680 : 844 });
    await install(context);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.getByRole('button', { name: /Toggle the thread list/ }).tap();
    await page.getByRole('button', { name: /^Codex Pinned\. Review release checks/ }).tap();
    const lane = page.getByRole('region', { name: 'Conversation', exact: true });
    const end = page.getByRole('button', { name: 'Scroll to end' });
    const draft = page.getByRole('form', { name: 'Composer', exact: true }).getByRole('textbox');
    const finalLine = lane.getByText(last, { exact: true });
    await expect(finalLine).toBeVisible();
    await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
    await page.evaluate(() => document.fonts.ready);
    await draft.fill('Review.');
    await expectRestoredEnd(lane, true);

    for (const touch of [true, false]) {
      await lane.press('Home');
      await expect.poll(() => lane.evaluate(node => node.scrollTop)).toBe(0);
      await expectClearReturn(lane, end, true);
      if (touch) await draft.focus();
      else await end.focus();
      await expect(end).toBeInViewport({ ratio: 1 });
      const clear = await end.evaluate(node => {
        const box = node.getBoundingClientRect();
        return node.scrollWidth <= node.clientWidth && node.scrollHeight <= node.clientHeight &&
          [0.1, 0.5, 0.9].every(part => node.contains(document.elementFromPoint(box.left + box.width * part, box.top + box.height / 2)));
      });
      expect(clear).toBe(true);
      await page.screenshot({ path: info.outputPath(touch ? 'touch.png' : 'keys.png'), scale: 'css', animations: 'disabled' });
      if (touch) await end.tap();
      else await page.keyboard.press('Enter');
      await expect(end).toBeHidden();
      await expectRestoredEnd(lane, touch);
      if (touch) await expect(draft).toBeFocused();
      await page.screenshot({ path: info.outputPath('returned.png'), scale: 'css', animations: 'disabled' });
      await expect(finalLine).toBeInViewport({ ratio: 1 });
      await expect(draft).toHaveText('Review.');
    }
    await checkBoundaryKeys(lane);
    const long = 'Review the latest changes and compare every release check before merging.';
    await draft.fill(long);
    await expect(draft).toHaveText(long);
    // The taller composer resizes the transcript. Verify it still follows before leaving the end.
    await expectRestoredEnd(lane, true);
    await lane.press('Home');
    await expect.poll(() => lane.evaluate(node => node.scrollTop)).toBe(0);
    await expectClearReturn(lane, end, true);
    await draft.focus();
    await page.screenshot({ path: info.outputPath('long.png'), scale: 'css', animations: 'disabled' });
    await end.tap();
    await expect(end).toBeHidden();
    await expectRestoredEnd(lane, true);
    await expect(draft).toBeFocused();
    await expect(draft).toHaveText(long);
    expect(watch.pageErrors).toEqual([]);
  });
}
