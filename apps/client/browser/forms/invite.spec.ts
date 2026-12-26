import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../test-hub';
import { HUB_ORIGIN } from '../synthetic/access';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

async function inviteResponses(page: Page) {
  const names: string[] = [];
  const value = 'synthetic-invite-only-' + 'x'.repeat(90);
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const body = route.request().postDataJSON() as { query: string; variables: { name: string } };
    if (!body.query.includes('mutation CreateLinkInvite')) return route.fallback();
    names.push(body.variables.name);
    if (names.length === 1) return route.fulfill({ json: { errors: [{ message: 'Synthetic private diagnostic', extensions: { code: 'VALIDATION' } }] } });
    const expiresAt = await page.evaluate(() => new Date(Date.now() + 60_000).toISOString());
    return route.fulfill({ json: { data: { createLinkInvite: { invite: value, expiresAt } } } });
  });
  return { names, value };
}

async function setScale(page: Page, scale: number) {
  await page.evaluate(async size => {
    document.documentElement.style.fontSize = String(size) + '%';
    await document.fonts.ready;
  }, scale);
}

async function checkActions(dialog: Locator) {
  for (const name of ['Copy', 'Make another', 'Back']) {
    const target = dialog.getByRole('button', { name, exact: true });
    const box = await target.boundingBox();
    expect(box?.width).toBeGreaterThanOrEqual(44);
    expect(box?.height).toBeGreaterThanOrEqual(44);
  }
}

for (const [width, scale, theme] of [[320, 200, 'dark'], [390, 100, 'light'], [568, 150, 'dark'], [1280, 100, 'dark']] as const) {
  test('LNK-003: validation, retry and expiry at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: width === 568 ? 320 : 844 });
    await page.clock.install();
    await page.addInitScript(mode => {
      localStorage.setItem('anima.theme', mode);
      Object.defineProperty(navigator, 'clipboard', { value: { writeText: () => Promise.reject(new Error('Synthetic refusal')) } });
    }, theme);
    const { names, value } = await inviteResponses(page);
    await page.goto('/devices');
    await page.getByRole('button', { name: 'Add device', exact: true }).tap();
    await page.getByRole('button', { name: 'Enroll another device' }).tap();
    const dialog = page.getByRole('dialog', { name: 'Enroll another device' });
    const field = dialog.getByLabel('Device name (optional)');
    await expect(field).toBeVisible();
    await setScale(page, scale);
    await field.fill('bad name');
    const make = dialog.getByRole('button', { name: 'Make invite', exact: true });
    if (width < 768) expect((await make.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    await make.tap();
    await expect(dialog).toContainText('Use 1 to 64 visible characters for the name.');
    await expect(dialog).not.toContainText('Synthetic private diagnostic');
    await expect(field).toHaveValue('bad name');
    const name = 'edge-' + 'a'.repeat(51);
    await field.fill('  ' + name + '  ');
    await make.tap();
    const qr = dialog.getByRole('img', { name: 'Invite for ' + name });
    await expect(qr).toBeVisible();
    expect(await qr.evaluate(el => el.getBoundingClientRect().width % (el as SVGSVGElement).viewBox.baseVal.width)).toBe(0);
    await expect(qr).toBeInViewport({ ratio: 1 });
    expect(names).toEqual(['bad name', name]);
    const group = dialog.getByRole('group', { name: 'Invite', exact: true });
    await expect(group.locator('code')).toHaveText(value);
    const copy = group.getByRole('button', { name: 'Copy' });
    if (width < 768) await checkActions(dialog);
    await copy.tap();
    await expect(group.getByRole('status')).toHaveText('Could not copy. Select the text and copy it.');
    await expect(group.locator('code')).toHaveText(value);
    expect(await dialog.evaluate((node, text) => Array.from(node.querySelectorAll('*')).some(el =>
      Array.from(el.attributes).some(attr => attr.value.includes(text)) ||
      (el.matches('[aria-live], [role="status"], [role="alert"]') && el.textContent.includes(text))), value)).toBe(false);
    await qr.evaluate(el => el.scrollIntoView({ block: 'start' }));
    await page.screenshot({ path: test.info().outputPath('invite.png'), scale: 'css' });
    await expect(qr).toBeInViewport({ ratio: 1 });
    await expect(dialog.getByRole('region', { name: 'Instructions' })).toHaveCSS('mask-image', 'none');
    const overflow = await dialog.evaluate(node => Array.from(node.querySelectorAll('div, p, code')).filter(el => el.clientWidth > 0 && el.scrollWidth > el.clientWidth + 1).map(el => el.tagName + ':' + String(el.scrollWidth - el.clientWidth)));
    await page.clock.fastForward(61_000);
    await expect(dialog).toContainText('Expired. Make another.');
    await expect(qr).toHaveCount(0);
    await expect(group).toHaveCount(0);
    await expect(dialog).not.toContainText(value);
    await dialog.getByRole('button', { name: 'Make another' }).tap();
    await expect(field).toHaveValue('');
    await make.tap();
    await expect(dialog.getByRole('img', { name: 'Device enrollment invite' })).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: test.info().outputPath('renewed.png'), scale: 'css' });
    expect(names).toEqual(['bad name', name, '']);
    expect(watch.pageErrors).toEqual([]);
    expect(overflow).toEqual([]);
  });
}
test('LNK-003: Settings keeps keyboard focus through renewal and expiry', async ({ page, watch }) => {
  await page.clock.install();
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (query.includes('query LinkDevices')) return route.fulfill({ json: { data: { linkDevices: [] } } });
    if (!query.includes('mutation CreateLinkInvite')) return route.fallback();
    const expiresAt = await page.evaluate(() => new Date(Date.now() + 60_000).toISOString());
    return route.fulfill({ json: { data: { createLinkInvite: { invite: 'synthetic-invite-only', expiresAt } } } });
  });
  await page.goto('/settings#settings-link-devices');
  const opener = page.getByRole('button', { name: 'Invite device', exact: true });
  await opener.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Invite device' });
  const field = dialog.getByLabel('Device name (optional)');
  await field.fill('Lab machine');
  await field.press('Enter');
  const copy = dialog.getByRole('button', { name: 'Copy', exact: true });
  await expect(copy).toBeVisible();
  await expect(copy).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('button', { name: 'Make another' })).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(copy).toBeFocused();
  await page.clock.fastForward(61_000);
  const another = dialog.getByRole('button', { name: 'Make another' });
  await expect(copy).toHaveCount(0);
  await expect(another).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(field).toBeFocused();
  await expect(field).toHaveValue('');
  await page.keyboard.press('Escape');
  await expect(opener).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});
