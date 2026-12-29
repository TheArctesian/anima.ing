import { IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../../synthetic/access';
import { expect, test } from '../../../../test-hub';

test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce', userAgent: IPHONE });

for (const width of [320, 390]) {
  test('DS-14: opening Snoozed reveals the first conversation above navigation at ' + String(width) + 'px', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 700 : 844 });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    const now = Date.now();
    const marks = { settledAt: null, unsettledAt: null, snoozedAt: new Date(now).toISOString(),
      snoozedUntil: new Date(now + 3600000).toISOString(), wokeAt: null };
    const nodes = [
      ...Array.from({ length: width === 320 ? 4 : 1 }, (_, i) => ({ ...THREAD.summary, id: 'active-' + String(i) })),
      { ...THREAD.summary, id: 'audit', title: 'Read the audit', marks },
      { ...THREAD.summary, id: 'logs', title: 'Check the logs', marks: { ...marks, snoozedUntil: new Date(now + 7200000).toISOString() } },
    ];
    await page.route(HUB_ORIGIN + '/graphql', route => {
      const { query } = route.request().postDataJSON() as { query: string };
      if (!query.includes('MobileThreadInbox')) return route.fallback();
      return route.fulfill({ json: { data: { agentThreads: { nodes, pageInfo: { hasNextPage: false, endCursor: null } } } } });
    });
    await page.goto('/code');
    const toggle = page.getByRole('button', { name: /^Snoozed/ });
    await expect(toggle).toBeVisible();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.evaluate(() => document.fonts.ready);
    // Enlarging text remounts the inbox. Reach the closed shelf before testing the expansion.
    if (width === 320) {
      await expect(async () => {
        await toggle.scrollIntoViewIfNeeded();
        await expect(toggle).toBeInViewport({ ratio: 1, timeout: 1000 });
      }).toPass({ timeout: 10000 });
    }
    // Measure the closed shelf only once the populated inbox is ready to receive a tap.
    if (width === 390) await expect(page.getByText('release-notes', { exact: true })).toBeVisible();
    await toggle.tap({ trial: true });
    await expect(toggle).toBeInViewport({ ratio: 1 });
    const start = await toggle.evaluate(button => button.getBoundingClientRect().top);
    if (width === 390) expect(start).toBeGreaterThan(0);
    await toggle.tap();
    const row = page.getByRole('list', { name: 'Snoozed' }).getByRole('link', { name: /Read the audit/ });
    const nav = page.getByRole('navigation', { name: 'Main' });
    await expect(row).toBeVisible();
    await page.screenshot({ path: info.outputPath('snoozed.png'), scale: 'css' });
    await expect(row).toBeInViewport({ ratio: 1 });
    expect(await row.locator('strong').evaluate(title => title.scrollWidth <= title.clientWidth)).toBe(true);
    const bar = await nav.evaluate(element => element.getBoundingClientRect().top);
    expect(await row.evaluate(link => link.getBoundingClientRect().bottom)).toBeLessThanOrEqual(bar);
    if (width === 390) expect(await toggle.evaluate(button => button.getBoundingClientRect().top)).toBe(start);
    await toggle.tap();
    await expect(row).toHaveCount(0);
    await toggle.focus();
    await toggle.press('Enter');
    await expect(toggle).toBeFocused();
    await expect(toggle).toBeInViewport({ ratio: 1 });
    await expect(row).toBeInViewport({ ratio: 1 });
    expect(await row.evaluate(link => link.getBoundingClientRect().bottom)).toBeLessThanOrEqual(bar);
    expect(watch.pageErrors).toEqual([]);
  });
}
