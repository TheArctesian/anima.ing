import type { Locator } from '@playwright/test';
import { HUB_ORIGIN } from '../../../../synthetic/access';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

const android = 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36';
const desktop = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36';
test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce', viewport: { width: 360, height: 800 } });

async function touch(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  const target = await control.evaluate(el => {
    const { x, y, width, height } = el.getBoundingClientRect();
    return { width, height, hit: el.contains(document.elementFromPoint(x + width / 2, y + height / 2)) };
  });
  expect(target.width).toBeGreaterThanOrEqual(44);
  expect(target.height).toBeGreaterThanOrEqual(44);
  expect(target.hit).toBe(true);
}

async function checkSummary(summary: Locator, expanded: boolean) {
  await expect(summary).toHaveCSS('list-style-type', 'none');
  await expect(summary).toHaveCSS('display', 'flex');
  const icon = summary.locator('svg[aria-hidden="true"]');
  await expect(icon).toBeVisible();
  expect(await icon.evaluate(el => {
    const row = el.closest('summary')?.getBoundingClientRect();
    if (!row) return false;
    const rect = el.getBoundingClientRect();
    return rect.left > row.x + row.width / 2 && rect.right <= row.right + 1;
  })).toBe(true);
  const rotation = await icon.evaluate(el => {
    const { transform } = getComputedStyle(el);
    return transform === 'none' ? 1 : new DOMMatrix(transform).a;
  });
  expect(rotation).toBeCloseTo(expanded ? -1 : 1);
}

async function disclosures(node: Locator) {
  const inventory = node.locator('summary', { hasText: 'Mobile device inventory' });
  const delivery = node.locator('summary', { hasText: 'Command delivery' });
  const empty = node.getByText('This node has not reported mobile tools.');
  const heading = node.getByRole('heading', { name: 'Work on your node' });
  await checkSummary(inventory, false);
  await inventory.tap();
  await expect(empty).toBeVisible();
  await checkSummary(inventory, true);
  await inventory.tap();
  await expect(empty).toBeHidden();
  await checkSummary(inventory, false);
  await checkSummary(delivery, true);
  await delivery.tap();
  await expect(heading).toBeHidden();
  await checkSummary(delivery, false);
  await delivery.tap();
  await expect(heading).toBeVisible();
  await checkSummary(delivery, true);
}

async function checkChevron(field: Locator) {
  const style = await field.evaluate(element => {
    const css = getComputedStyle(element);
    return { image: css.backgroundImage, room: parseFloat(css.paddingInlineEnd), inset: parseFloat(css.paddingInlineStart) };
  });
  expect(style.image).not.toBe('none');
  expect(style.room).toBeGreaterThan(style.inset);
}

async function selectedLabel(field: Locator, label: string) {
  await expect(field.locator('option:checked')).toHaveText(label);
  expect(await field.evaluate((select: HTMLSelectElement) => {
    const style = getComputedStyle(select);
    const text = document.createElement('canvas').getContext('2d');
    const option = select.selectedOptions[0];
    if (!text || !option) return false;
    text.font = style.fontSize + ' ' + style.fontFamily;
    const available = select.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    return text.measureText(option.text).width <= available;
  })).toBe(true);
}

async function exerciseHeader(node: Locator, viaHistory: boolean, workspaceReads: () => number, closedPath: string) {
  const page = node.page();
  const back = node.getByRole('button', { name: 'Close and return to Code' });
  const refresh = node.getByRole('button', { name: 'Refresh nodes' });
  const workspace = node.getByRole('combobox', { name: 'Workspace' });
  await touch(workspace);
  await checkChevron(node.getByRole('combobox', { name: 'Node', exact: true }));
  await checkChevron(workspace);
  await expect(workspace).toBeDisabled();
  await selectedLabel(workspace, 'None');
  await selectedLabel(node.getByRole('combobox', { name: 'Node', exact: true }), 'build-box');
  await touch(back);
  await touch(refresh);
  const settings = node.getByRole('button', { name: 'Close settings' });
  await touch(settings);
  if (!viaHistory) await disclosures(node);
  await expect(settings).toHaveAttribute('aria-expanded', 'true');
  await settings.tap();
  await expect(node.getByRole('complementary', { name: 'Execution location' })).toHaveCount(0);
  await expectPhoneFrame(page);
  const collapsed = node.locator('button.node-settings');
  await expect(collapsed).toHaveAttribute('aria-expanded', 'false');
  await expect(node.locator('[data-tauri-drag-region]')).toHaveCount(0);
  await touch(collapsed);
  await touch(back);
  await touch(refresh);
  const reads = workspaceReads();
  await refresh.tap();
  await expect.poll(workspaceReads).toBeGreaterThan(reads);
  await expect(refresh).toBeEnabled();
  await expect(collapsed).toHaveAttribute('aria-expanded', 'false');
  await page.screenshot({ path: closedPath, scale: 'css', animations: 'disabled' });
  const start = node.getByRole('button', { name: 'Start', exact: true });
  await start.scrollIntoViewIfNeeded();
  await expect(start).toBeInViewport({ ratio: 1 });
  await collapsed.tap();
  await expect(settings).toHaveAttribute('aria-expanded', 'true');
  await expect(workspace).toBeVisible();
  await settings.tap();
  await expect(collapsed).toHaveAttribute('aria-expanded', 'false');
}

for (const [device, userAgent] of [['Android', android], ['iPhone', IPHONE]] as const) {
  test.describe(device + ' mobile Code workspace', () => {
    test.use({ userAgent });
    test('manage nodes from a launch dialog and History without losing the draft', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      let workspaceReads = 0;
      await context.route(`${HUB_ORIGIN}/graphql`, async route => {
        const body = route.request().postDataJSON() as { query?: string };
        if (/^\s*query\s+CodeNodeWorkspaces\b/.test(body.query ?? '')) workspaceReads++;
        if (/^\s*query\s+CodeMobileInventory\b/.test(body.query ?? '')) {
          await route.fulfill({ json: { data: { capabilities: [] } } });
        } else await route.fallback();
      });
      await page.goto('/code?new');
      const input = page.getByRole('textbox', { name: 'First prompt' });
      const draft = 'Review the new workspace.';
      await input.fill(draft);
      const choose = page.getByRole('button', { name: 'Choose project' });
      const history = page.getByRole('button', { name: 'History', exact: true });
      const node = page.getByRole('region', { name: 'Code on a node' });
      const back = node.getByRole('button', { name: 'Close and return to Code' });
      const refresh = node.getByRole('button', { name: 'Refresh nodes' });
      for (const viaHistory of [false, true]) {
        const trigger = viaHistory ? history : choose;
        if (!viaHistory) await trigger.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
        await trigger.tap();
        const dialog = page.getByRole('dialog', { name: viaHistory ? 'History' : 'Project & agent' });
        await expect(dialog).toBeVisible();
        await expectPhoneFrame(page);
        await dialog.getByRole('button', { name: viaHistory ? 'Code on a node' : /^Managed workspace/ }).tap();
        await expect(dialog).toHaveCount(0);
        await expect(node).toBeVisible();
        await expectPhoneFrame(page);
        await expect(refresh).toBeEnabled();
        if (viaHistory) {
          await page.setViewportSize({ width: 320, height: 700 });
          await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        }
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({ path: info.outputPath(viaHistory ? 'history.png' : 'project.png'), scale: 'css', animations: 'disabled' });
        await expect(node.locator('[data-tauri-drag-region]')).toHaveCount(0);
        await exerciseHeader(node, viaHistory, () => workspaceReads, info.outputPath(viaHistory ? 'history-closed.png' : 'project-closed.png'));
        await back.tap();
        await expect(input).toHaveValue(draft);
        await expectPhoneFrame(page);
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('narrow touchscreen desktop', () => {
  test.use({ userAgent: desktop });
  test('retains the desktop window and Code controls at the same width', async ({ page, context, watch }, info) => {
    await installDesktopShell(context, EVERY_STATE);
    await page.goto('/code?new');
    await expect(page.getByRole('group', { name: 'Code and Chat modes' })).toBeVisible();
    const frame = page.getByRole('group', { name: 'Window', exact: true });
    await expect(frame.getByRole('button')).toHaveCount(3);
    await expect(frame.getByRole('button', { name: 'Close window' })).toBeInViewport();
    await page.screenshot({ path: info.outputPath('desktop.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
});
