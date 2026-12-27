import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true, viewport: { width: 900, height: 780 }, reducedMotion: 'reduce' });

test('AIS-020: an inactive source has seven zero days and no model rows', async ({ page }, info) => {
  await page.goto(`${HUB_ORIGIN}/agents/usage?days=7&source=GROK&count=sessions`);
  const usage = page.getByRole('dialog', { name: 'Agent usage' });
  await expect(usage.getByText('No use in these days')).toBeVisible();
  const days = usage.getByRole('list', { name: 'Sessions for each day (UTC)' }).getByRole('listitem');
  await expect(days).toHaveCount(7);
  await expect(days.locator('.sr')).toHaveText(Array<RegExp>(7).fill(/: 0 sessions$/u));
  await expect(usage.getByRole('table', { name: 'By model' })).toHaveCount(0);
  const labels = usage.locator('.day-chart .values span');
  await expect(labels).toHaveText(['0', '', '', '', '1']);
  await usage.screenshot({ path: info.outputPath('inactive.png') });
});

test('AIS-021: unpriced local usage retains its token count when switching units', async ({ page }, info) => {
  await page.goto(`${HUB_ORIGIN}/agents/usage?repository=github.com%2Fexample%2Fscratch`);
  const usage = page.getByRole('dialog', { name: 'Agent usage' });
  const lead = usage.getByRole('region', { name: 'Totals' }).locator('.lead');
  await expect(lead.locator('.value')).toHaveText('No price');
  await expect(lead).toContainText('1.5M tokens have no known price');
  const program = usage.getByRole('list', { name: 'By program' }).getByRole('listitem');
  await expect(program.locator('.amount')).toHaveText('No price');
  await expect(program).not.toContainText('%');
  const active = usage.getByRole('list', { name: 'Estimated cost for each day (UTC)' }).getByRole('listitem').nth(-4);
  await expect(active.locator('.sr')).toHaveText(/: No price$/u);
  await active.hover();
  await expect(active.locator('.tip .sum')).toBeVisible();
  await expect(active.locator('.tip .sum')).toHaveText('No price');
  await usage.screenshot({ path: info.outputPath('no-price.png') });
  await usage.getByRole('radio', { name: 'Tokens' }).click();
  await expect(lead.locator('.value')).toHaveText('1.5M');
  await expect(program.locator('.share')).toHaveText('100%');
  await expect(usage.getByRole('table', { name: 'By model' })).toContainText('local-llama-7b');
});

test('AIS-020: ninety days of tokens keep both endpoint labels inside the dialog', async ({ page }, info) => {
  await page.goto(`${HUB_ORIGIN}/agents/usage?days=90&count=tokens`);
  const usage = page.getByRole('dialog', { name: 'Agent usage' });
  const totals = usage.getByRole('region', { name: 'Totals' });
  await expect(totals.locator('.lead .value')).toHaveText('14.2M');
  const days = totals.getByRole('list', { name: 'Tokens for each day (UTC)' }).getByRole('listitem');
  await expect(days).toHaveCount(90);
  await expect(days.first().locator('.sr')).toHaveText(/: 0 tokens$/u);
  await expect(days.last().locator('.sr')).toHaveText(/: 3\.0M tokens$/u);
  for (const edge of ['start', 'end'] as const) {
    const day = edge === 'start' ? days.first() : days.last();
    await day.hover();
    const tip = day.locator('.tip');
    await expect(tip).toHaveCSS('opacity', '1');
    await expect(tip).toBeInViewport({ ratio: 1 });
    const bounds = await usage.boundingBox();
    const box = await tip.boundingBox();
    if (!bounds || !box) throw new Error('Missing usage chart geometry');
    expect(box.x).toBeGreaterThanOrEqual(bounds.x);
    expect(box.x + box.width).toBeLessThanOrEqual(bounds.x + bounds.width);
    await usage.screenshot({ path: info.outputPath(edge + '.png') });
  }
});
