import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const width of [960, 1280]) {
  test('TH180: hovering the middle of a pinned thread keeps the click on its title at ' + width + 'px', async ({ page, context, watch }, info) => {
    const id = '0190f000-0000-7000-8000-000000000071';
    const title = 'Review the checkout changes';
    await page.setViewportSize({ width, height: 860 });
    await installDesktopShell(context, {
      rows: [], threads: {},
      running: [{ id, title, program: 'codex', folder: '/work/checkout', mode: 'ask', started: '@-1', open: [], state: 'working' }],
      listings: [{ thread: id, title, started_by_anima: true, pinned: true }],
      updates: [{ thread: id, seq: 1, change: 'prompt', text: 'Check the total', source: 'person' }],
    });
    await page.goto('/code');
    const toggle = page.getByRole('button', { name: /Toggle the thread list/u });
    if (await toggle.getAttribute('aria-pressed') !== 'true') await toggle.click();
    const thread = page.getByRole('button', { name: /^Codex Pinned\. Review the checkout changes /u });
    await expect(thread).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    const point = await thread.evaluate(node => {
      const box = node.getBoundingClientRect();
      return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    });
    const overThread = () => thread.evaluate((node, at) => node.contains(document.elementFromPoint(at.x, at.y)), point);
    expect(await overThread()).toBe(true);
    await page.mouse.move(point.x, point.y);
    await page.screenshot({ path: info.outputPath('hover.png'), animations: 'disabled', scale: 'css' });
    expect(await overThread()).toBe(true);
    await page.mouse.click(point.x, point.y);
    await expect(page.getByText('Check the total', { exact: true })).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
}
