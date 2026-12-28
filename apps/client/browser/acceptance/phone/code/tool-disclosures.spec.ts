import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';

test.use({
  signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width: 360, height: 800 },
  userAgent: 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36',
});

async function offerTools(page: Page) {
  const devices = [
    { id: 'dev-3', name: 'studio', status: 'UP', os: 'LINUX', metricsSource: 'DAEMON' },
    { id: 'dev-4', name: 'lab', status: 'DOWN', os: 'LINUX', metricsSource: 'DAEMON' },
  ];
  const requests: string[] = [];
  const sha256 = 'a'.repeat(64);
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const body = route.request().postData() ?? '';
    if (body.includes('CodeInboxNodes')) {
      const edges = devices.map(node => ({ node }));
      return route.fulfill({ json: { data: { devices: { edges, pageInfo: { hasNextPage: false, endCursor: null } } } } });
    }
    if (body.includes('PhoneCodeTools')) {
      requests.push(body);
      const tool = { name: 'codex', version: '1.0', source: 'https://example.test/tool.tgz', sha256 };
      return route.fulfill({ json: { data: { agentThreadTools: [tool] } } });
    }
    return route.fallback();
  });
  return { requests, sha256 };
}

test('Android Code keeps offline, computer and package disclosures independent', async ({ context, page, watch }, info) => {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const { requests, sha256 } = await offerTools(page);
  await page.goto('/code');
  await page.getByRole('button', { name: 'New thread', exact: true }).tap();
  await expectPhoneFrame(page);
  const summary = (label: string) => page.locator('summary').filter({ has: page.getByText(label, { exact: true }) });
  async function check(label: string, open: boolean) {
    const control = summary(label);
    await expect(control).toHaveCSS('list-style-type', 'none');
    expect(await control.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    const icon = control.locator('svg[aria-hidden="true"]');
    await expect(icon).toBeVisible();
    await expect.poll(() => icon.evaluate(node => new DOMMatrix(getComputedStyle(node).transform).a)).toBe(open ? -1 : 1);
  }
  const offline = 'Offline computers (1)';
  await check(offline, false);
  await summary(offline).tap();
  await check(offline, true);
  await expect(page.getByText('lab · Offline')).toBeVisible();
  await summary(offline).press('Enter');
  await expect(summary(offline)).toBeFocused();
  await check(offline, false);
  await page.getByRole('button', { name: 'Choose project', exact: true }).tap();
  const computers = 'Computers';
  const tools = 'Install Code tools';
  const details = 'Package details';
  await summary(computers).tap();
  await check(tools, false);
  await summary(tools).tap();
  await check(details, false);
  await check(tools, true);
  await page.getByRole('link', { name: 'Provider terms' }).press('Tab');
  await expect(summary(details)).toBeFocused();
  await page.keyboard.press('Space');
  await check(details, true);
  await expect(summary(details)).toBeFocused();
  expect(await summary(details).evaluate(node => Number.parseFloat(getComputedStyle(node).outlineOffset))).toBeLessThan(0);
  const hash = page.getByText('SHA-256 ' + sha256);
  await hash.scrollIntoViewIfNeeded();
  await expect(hash).toBeInViewport({ ratio: 1 });
  expect(await hash.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  await page.screenshot({ path: info.outputPath('package.png'), scale: 'css', animations: 'disabled' });
  await summary(details).press('Enter');
  await expect(summary(details)).toBeFocused();
  await expect(hash).toBeHidden();
  await check(details, false);
  await check(tools, true);
  await check(computers, true);
  expect(requests).toHaveLength(1);
  expect(watch.pageErrors).toEqual([]);
});
