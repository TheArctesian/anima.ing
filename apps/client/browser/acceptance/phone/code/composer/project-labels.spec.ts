import type { Locator } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { onOperations } from '../../../../gallery/steps';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';

test.use({
  signedIn: true, hasTouch: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

const machine = 'ProjectVerificationComputerForNorthAmericaWorkspace';
const folder = 'StorefrontReleaseVerificationForNorthAmericaWorkspace';
const draft = 'Summarise this change';

async function checkLabel(button: Locator) {
  await button.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(button).toBeInViewport({ ratio: 1 });
  const bounds = await button.evaluate(el => {
    const box = el.getBoundingClientRect();
    const range = document.createRange();
    const text = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    const rows = new Set<number>();
    let fits = true;
    for (let label = text.nextNode(); label; label = text.nextNode()) {
      if (!label.textContent?.trim()) continue;
      range.selectNodeContents(label);
      for (const line of range.getClientRects()) {
        if (!line.width) continue;
        rows.add(Math.round(line.top));
        fits &&= line.left >= box.left && line.right <= box.right && line.top >= box.top && line.bottom <= box.bottom;
        fits &&= el.contains(document.elementFromPoint(line.right - 2, line.top + line.height / 2));
      }
    }
    return { fits, lines: rows.size, size: Math.min(box.height, box.width) };
  });
  expect(bounds.size).toBeGreaterThanOrEqual(44);
  expect(bounds.lines).toBeGreaterThan(0);
  expect(bounds.fits).toBe(true);
  return bounds.lines;
}

for (const [width, scale] of [[320, 200], [390, 100]] as const) {
  test('Read and change long launch targets at ' + width + 'px and ' + scale + '% text', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 640 : 844 });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    const devices = { edges: [{ node: { id: 'dev-1', name: machine, os: 'MACOS', status: 'UP' } }], pageInfo: { hasNextPage: false, endCursor: null } };
    await onOperations(page, ['DeviceHosts'], route => route.fulfill({ json: { data: { devices } } }));
    const target = { device: 'dev-1', project: 'github.com/acme/storefront', folder: '/srv/work/' + folder, program: 'claude_code', expiresAt: new Date(Date.now() + 3_600_000).toISOString() };
    const root = { ...target, project: 'p2', folder: '/Users/you/Anima-Workspaces', program: 'codex' };
    await onOperations(page, ['MobileRemoteTargets'], route => route.fulfill({ json: { data: { agentThreadStartTargets: [target, root] } } }));
    await page.goto('/code?new');
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const computer = button('Project and access');
    const project = button('Choose project');
    const create = button('New project');
    const dialog = page.getByRole('dialog', { name: 'Project & agent' });
    await page.evaluate(async size => {
      document.documentElement.style.fontSize = String(size) + '%';
      await document.fonts.ready;
    }, scale);
    await expect(create).toBeEnabled();
    expect(await checkLabel(create)).toBeLessThanOrEqual(2);
    await project.tap();
    await dialog.getByRole('button', { name: /srv\/work\/Storefront/ }).tap();
    await dialog.getByLabel('Requested access').selectOption('ask');
    await button('Done').tap();
    await expect(dialog).toHaveCount(0);
    await page.getByLabel('First prompt').fill(draft);
    await expect(computer).toHaveText(machine);
    await expect(project).toHaveText(folder);
    await expect(computer).toHaveAccessibleDescription(machine);
    await expect(project).toHaveAccessibleDescription(folder);
    await computer.evaluate(el => el.scrollIntoView({ block: 'start' }));
    await page.screenshot({ path: info.outputPath('targets.png'), animations: 'disabled', scale: 'css' });
    expect(await checkLabel(computer)).toBeGreaterThan(1);
    expect(await checkLabel(project)).toBeGreaterThan(1);
    await project.tap();
    await expect(dialog.getByRole('button', { name: /srv\/work\/Storefront/ })).toHaveAttribute('aria-pressed', 'true');
    await button('Done').tap();
    await expect(dialog).toHaveCount(0);
    await expect(page.getByLabel('First prompt')).toHaveValue(draft);
    expect(await checkLabel(create)).toBeLessThanOrEqual(2);
    await create.tap();
    await expect(page.getByRole('heading', { name: 'New project', exact: true })).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
}
