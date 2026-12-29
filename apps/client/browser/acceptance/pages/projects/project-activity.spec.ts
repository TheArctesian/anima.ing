import { expect, test, type Locator, type TestInfo } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

const now = new Date('2026-02-28T12:00:00Z');

async function checkHeading(card: Locator) {
  const name = card.getByRole('link', { name: 'anima', exact: true });
  await name.evaluate(el => el.scrollIntoView({ block: 'center' }));
  const heading = await name.boundingBox();
  const status = await card.locator('.top .state').boundingBox();
  if (!heading || !status) throw new Error('Project heading or state is missing');
  expect(status.x >= heading.x + heading.width || status.y >= heading.y + heading.height).toBe(true);
  expect(await name.evaluate(el => el.clientHeight <= Math.ceil(parseFloat(getComputedStyle(el).lineHeight)))).toBe(true);
}

async function captureDetails(card: Locator, graph: Locator, info: TestInfo, width: number) {
  const bars = graph.locator('.bar');
  await expect(bars).toHaveCount(28);
  expect(await bars.evaluateAll(nodes => nodes.every(el => el.getBoundingClientRect().width >= 1))).toBe(true);
  const repositories = card.locator('.repositories');
  const activity = card.locator('.activity');
  await activity.evaluate(el => el.scrollIntoView({ block: 'center' }));
  await expect(graph).toBeInViewport({ ratio: 1 });
  const plot = await activity.boundingBox();
  const rows = await repositories.boundingBox();
  if (!plot || !rows) throw new Error('Missing activity or repository row');
  expect(plot.y + plot.height).toBeLessThanOrEqual(rows.y);
  await card.page().screenshot({ path: info.outputPath('activity-' + String(width) + '.png'), scale: 'css', animations: 'disabled' });
}

for (const state of ['zero', 'one', 'partial', 'unavailable'] as const) {
  test('PRO-071: project graph distinguishes ' + state, async ({ page }, info) => {
    const hub = await installSyntheticHub(page.context(), { fixtures: loaded => ({ ...loaded, extensionsOn: ['projects'] }) });
    await hub.signIn();
    await page.clock.setFixedTime(now);
    const days = Array.from({ length: 28 }, (_, i) => ({
      date: new Date(Date.UTC(2026, 1, i + 1)).toISOString().slice(0, 10),
      count: state === 'one' && i === 12 ? 1 : 0,
    }));
    await onOperations(page, ['ProjectActivity'], route => {
      if (state === 'unavailable') return route.fulfill({ json: { data: null, errors: [
        { message: 'Activity unavailable', extensions: { code: 'INTERNAL' } },
      ] } });
      const connection = { activity: { partial: state === 'partial', days }, edges: [], pageInfo: { hasNextPage: false }, read: { at: now.toISOString(), stale: false } };
      return route.fulfill({ json: { data: { a: connection, b: connection, c: connection, d: connection } } });
    });
    await page.goto('/projects');
    const card = page.locator('.tile').filter({ has: page.getByRole('link', { name: 'anima', exact: true }) });
    const graph = card.getByRole('img', { name: /^2026-02-01/ });
    const capture = async () => {
      for (const width of [1280, 390, 320]) {
        await page.setViewportSize({ width, height: 844 });
        await page.evaluate(async size => {
          document.documentElement.style.fontSize = String(size) + '%';
          await document.fonts.ready;
        }, width === 320 ? 200 : 100);
        await checkHeading(card);
        await page.screenshot({ path: info.outputPath('grid-' + String(width) + '.png'), scale: 'css', animations: 'disabled' });
        if (state !== 'unavailable') await captureDetails(card, graph, info, width);
        expect(await card.evaluate(el => el.scrollWidth <= el.clientWidth + 1 && el.getBoundingClientRect().right <= innerWidth)).toBe(true);
      }
    };
    if (state === 'unavailable') {
      await expect(card).toContainText('Git activity unavailable');
      await expect(graph).toHaveCount(0);
      await expect(card).not.toContainText('No commits');
      await capture();
      return;
    }
    await expect(graph).toHaveAccessibleName(days.map(day => day.date + ' · ' + String(day.count)).join(', '));
    const bars = graph.locator('.bar');
    await expect(bars).toHaveCount(28);
    const heights = await bars.evaluateAll(nodes => nodes.map(node => node.getBoundingClientRect().height));
    expect(heights.map(height => height > 0)).toEqual(days.map(day => day.count > 0));
    if (state === 'one') await expect(card).toContainText('1 commit · 28 days UTC');
    if (state === 'partial') {
      await expect(graph).toHaveAccessibleDescription('No commits in available data');
      await expect(card).toContainText('No commits in available data');
      await expect(card).toContainText('28 days UTC · Partial');
    }
    if (state === 'zero') {
      await expect(graph).toHaveAccessibleDescription('No commits recorded');
      await expect(card).toContainText('No commits recorded');
      await expect(card).toContainText('28 days UTC · Today so far');
    }
    await capture();
  });
}
