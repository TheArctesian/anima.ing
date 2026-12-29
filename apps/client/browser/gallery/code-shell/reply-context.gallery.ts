import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installDesktopShell } from '../threads/desktop-shell';
import { addWorkspaceEvidence, CHILD, PARENT, quoteChildReply, sendChildEvidence } from './reply-workspace';
import { BEFORE, scenario, select, connectFixture } from './replies/reply-fixture';

async function verifyCrop(page: Page): Promise<void> {
  const exact = await page.evaluate(async (original) => {
    interface AttachmentCall { call: string; bytes?: string }
    const seen = Reflect.get(window, '__replyAttachmentCalls') as AttachmentCall[];
    const upload = seen.find((call) => call.call === 'attach');
    if (upload?.bytes === undefined) return false;
    const source = new Image();
    const cropped = new Image();
    source.src = original;
    cropped.src = 'data:image/png;base64,' + upload.bytes;
    await Promise.all([source.decode(), cropped.decode()]);
    const canvas = document.createElement('canvas');
    canvas.width = source.naturalWidth;
    canvas.height = source.naturalHeight;
    const paint = canvas.getContext('2d');
    if (paint === null || cropped.naturalWidth !== 19 || cropped.naturalHeight !== 11) return false;
    paint.drawImage(source, 0, 0);
    const target = paint.getImageData(9, 7, 19, 11).data;
    paint.clearRect(0, 0, canvas.width, canvas.height);
    paint.drawImage(cropped, 0, 0);
    const actual = paint.getImageData(0, 0, 19, 11).data;
    return target.every((value, i) => value === actual[i]);
  }, BEFORE);
  expect(exact).toBe(true);
}

async function cropBefore(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'Enlarge before image' }).press('Enter');
  const inspector = page.getByRole('region', { name: 'Image comparison inspector' });
  await inspector.getByRole('button', { name: 'Select region' }).press('Enter');
  const crop = inspector.getByRole('region', { name: 'Select image region' });
  for (const [label, value] of [['X', '9'], ['Y', '7'], ['Width', '19'], ['Height', '11']] as const) {
    await crop.getByRole('spinbutton', { name: label, exact: true }).fill(value);
  }
  await crop.getByRole('button', { name: 'Add region to chat' }).press('Enter');
}

async function addChart(page: Page): Promise<void> {
  const open = page.getByRole('button', { name: 'Open chart', exact: true });
  await open.press('Enter');
  const inspector = page.getByRole('region', { name: 'Chart inspector' });
  await expect(inspector.getByRole('heading', { name: 'Chart' })).toBeFocused();
  const chart = inspector.getByRole('figure', { name: 'Editor timings' });
  await chart.getByRole('button', { name: 'Select series Before' }).press('Enter');
  await chart.getByRole('button', { name: 'Add selected points to chat' }).press('Enter');
  await inspector.getByRole('button', { name: 'Close chart' }).press('Enter');
  await expect(open).toBeFocused();
}

async function checkDiagram(page: Page): Promise<void> {
  const open = page.getByRole('button', { name: 'Open diagram', exact: true });
  await open.press('Enter');
  const inspector = page.getByRole('region', { name: 'Diagram inspector' });
  await expect(inspector.getByRole('heading', { name: 'Diagram' })).toBeFocused();
  await expect(inspector.getByRole('img', { name: 'Dependency diagram' })).toHaveAccessibleDescription(/Syntax cache leads to Parser/);
  const zoom = inspector.getByRole('button', { name: 'Zoom in' });
  await zoom.press('Enter');
  await expect(inspector.getByRole('button', { name: 'Reset zoom' })).toHaveText('125%');
  await page.screenshot({ path: test.info().outputPath('zoomed-diagram.png') });
  await zoom.press('Escape');
  await expect(open).toBeFocused();
  await expect(page.getByLabel('Mermaid diagram source', { exact: true })).toHaveText('flowchart LR\nA --> B\nB --> A');
}

for (const { width, id, chosen, other } of [
  { width: 1280, id: PARENT, chosen: /Source comparison/, other: /Side comparison/ },
  { width: 720, id: CHILD, chosen: /Side comparison/, other: /Source comparison/ },
]) {
  test(`reply image region goes only to its selected Code draft at ${String(width)}px`, async ({ page, context }) => {
    await page.setViewportSize({ width, height: 900 });
    await installDesktopShell(context, scenario());
    await context.addInitScript(() => Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined }));
    await (await installSyntheticHub(context)).signIn();
    await page.route(new RegExp(`^blob:${HUB_ORIGIN}/`), (route) => route.continue());
    await page.goto(`${HUB_ORIGIN}/code`);
    await select(page, chosen);
    await connectFixture(page, id);
    await cropBefore(page);
    const inspector = page.getByRole('region', { name: 'Image comparison inspector' });
    const tile = page.getByRole('button', { name: 'Preview Reply region.png' });
    await expect(tile).toBeVisible();
    await verifyCrop(page);
    await page.screenshot({ path: test.info().outputPath('attached-region.png') });
    await inspector.getByRole('button', { name: 'Close comparison' }).press('Enter');

    await addChart(page);
    const cards = page.getByRole('list', { name: 'Draft context' });
    await expect(cards.getByText('Reply excerpt', { exact: true })).toBeVisible();

    const calls = () => page.evaluate(() => Reflect.get(window, '__replyAttachmentCalls') as { call: string; thread: string; attachments?: string[]; text?: string }[]);
    expect((await calls()).map((call) => call.call)).toEqual(['attach']);
    await select(page, other);
    await expect(tile).toHaveCount(0);
    await expect(cards).toHaveCount(0);
    await select(page, chosen);
    await expect(tile).toBeVisible();
    await expect(cards).toBeVisible();
    await page.getByRole('textbox', { name: /^Message/ }).press('Enter');
    await expect.poll(async () => (await calls()).map((call) => [call.call, call.thread])).toEqual([['attach', id], ['send', id]]);
    const sent = (await calls()).at(-1);
    expect(sent?.attachments).toEqual(['fixture-crop']);
    expect(sent?.text).toContain('"value": 215');
    expect(sent?.text).not.toContain('data:image/png');
    await select(page, /Stored comparison/);
    await checkDiagram(page);
    await page.getByRole('button', { name: 'Open chart', exact: true }).press('Enter');
    const chart = page.getByRole('region', { name: 'Chart inspector' });
    await expect(chart.getByRole('button', { name: 'Add selected points to chat' })).toHaveCount(0);
    await chart.getByRole('button', { name: 'Close chart' }).press('Enter');
    await page.getByRole('button', { name: 'Enlarge before image' }).press('Enter');
    await expect(inspector).toBeVisible();
    await expect(inspector.getByRole('button', { name: 'Add image to draft' })).toHaveCount(0);
    await expect(inspector.getByRole('button', { name: 'Select region' })).toHaveCount(0);
  });
}

for (const width of [720, 1280]) {
  test(`parent visual context reaches the still-mounted Side Chat draft at ${String(width)}px`, async ({ page, context }) => {
    await page.setViewportSize({ width, height: 900 });
    await installDesktopShell(context, scenario(true));
    await context.addInitScript(() => Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined }));
    await (await installSyntheticHub(context)).signIn();
    await page.route(new RegExp(`^blob:${HUB_ORIGIN}/`), (route) => route.continue());
    await page.goto(`${HUB_ORIGIN}/code`);
    await select(page, /Source comparison/);
    await connectFixture(page, PARENT, true);

    const main = page.locator('.canvas').first();
    const parentDraft = main.getByRole('textbox', { name: /^Message/ });
    await parentDraft.fill('Unsent parent draft');
    await expect(main.getByText('Parent is still streaming.')).toBeVisible();
    await main.getByRole('button', { name: 'Side Chat from this turn', exact: true }).press('Enter');
    const child = page.getByRole('region', { name: 'Side Chat pane' });
    const childDraft = child.getByRole('textbox', { name: /^Message/ });
    await expect(childDraft).toBeEditable();
    await childDraft.fill('Unsent child draft');
    const route = child.getByRole('checkbox', { name: 'Use this draft for parent selections' });
    await expect(route).not.toBeChecked();
    await route.press('Space');
    await expect(route).toBeChecked();

    await checkDiagram(page);
    await cropBefore(page);
    const inspector = page.getByRole('region', { name: 'Image comparison inspector' });
    const tile = child.getByRole('button', { name: 'Preview Reply region.png' });
    await expect(tile).toBeVisible();
    await expect(main.getByRole('button', { name: 'Preview Reply region.png' })).toHaveCount(0);
    await verifyCrop(page);
    await inspector.getByRole('button', { name: 'Close comparison' }).press('Enter');
    await addChart(page);

    const cards = child.getByRole('list', { name: 'Draft context' });
    const excerpt = cards.getByText('Reply excerpt', { exact: true });
    await excerpt.press('Enter');
    await expect(cards.locator('pre')).toContainText('"value": 215');
    await page.screenshot({ path: test.info().outputPath('inspected-chart.png') });
    await excerpt.press('Enter');
    await addWorkspaceEvidence(page, child, cards);
    await childDraft.focus();
    await expect(main.getByRole('list', { name: 'Draft context' })).toHaveCount(0);
    await expect(parentDraft).toHaveText('Unsent parent draft');
    await expect(childDraft).toHaveText('Unsent child draft');
    await expect(parentDraft).toBeInViewport();
    await expect(childDraft).toBeInViewport();
    await page.screenshot({ path: test.info().outputPath('both-drafts.png') });

    const calls = await sendChildEvidence(page, childDraft);
    await expect(parentDraft).toHaveText('Unsent parent draft');
    await expect(main.getByText('Parent is still streaming.')).toBeVisible();
    await quoteChildReply(page, main, child, parentDraft);
    expect(await calls()).toHaveLength(3);
  });
}
