import type { Locator, Page } from '@playwright/test';
import { installCodeAnswers } from '../../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../../gallery/threads/scenario';
import { expect, test } from '../../../../../test-hub';

const webview = 'Mozilla/5.0 (Linux; Android 16; Pixel 9 Build/BP2A; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/145.0.0.0 Mobile Safari/537.36';

// Reinstalled before app scripts on each load. Keep short-lived insertions even if
// the desktop strip was removed before the thread finished loading.
function observeFrame(theme: string) {
  localStorage.setItem('anima.theme', theme);
  const evidence = { sawToolbar: false, violations: new Set<string>() };
  const toolbar = 'nav[aria-label="Code thread"]';
  const desktop = ['html[data-titlebar]', '[data-tauri-drag-region]', '[role="group"][aria-label="Window"]', '.handles > [data-direction]'];
  function inspect(node: Node) {
    if (!(node instanceof Element)) return;
    if (node.matches(toolbar) || node.querySelector(toolbar)) evidence.sawToolbar = true;
    for (const selector of desktop) {
      if (node.matches(selector) || node.querySelector(selector)) evidence.violations.add(selector);
    }
  }
  const observer = new MutationObserver(records => {
    for (const record of records) {
      if (record.attributeName === 'data-titlebar' && record.target === document.documentElement) evidence.violations.add('data-titlebar');
      if (record.attributeName === 'data-tauri-drag-region') evidence.violations.add('data-tauri-drag-region');
      if (record.type === 'attributes') inspect(record.target);
      record.addedNodes.forEach(inspect);
    }
  });
  observer.observe(document, {
    subtree: true, childList: true,
    attributeFilter: ['data-titlebar', 'data-tauri-drag-region', 'role', 'aria-label', 'data-direction'],
  });
  if (document.documentElement) inspect(document.documentElement);
  Reflect.set(window, 'phoneFrameEvidence', evidence);
}

async function checkFrame(page: Page, name: string) {
  await expectPhoneFrame(page);
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
  expect(await page.evaluate(() => {
    const host = window as Window & { isTauri?: boolean; phoneFrameEvidence?: { sawToolbar: boolean; violations: Set<string> } };
    if (!host.phoneFrameEvidence) throw new Error('Missing phone frame observer');
    const { sawToolbar, violations } = host.phoneFrameEvidence;
    return { shell: host.isTauri, sawToolbar, violations: [...violations] };
  })).toEqual({ shell: true, sawToolbar: true, violations: [] });
}

async function reachable(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    return box.width >= 44 && box.height >= 44 && node.contains(hit);
  })).toBe(true);
}

for (const [device, height, theme, userAgent] of [['Android', 360, 'dark', webview], ['iPhone', 390, 'light', IPHONE]] as const) {
  test.describe(device + ' landscape Code startup', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width: 844, height } });
    test('DS-14: open and reload a landscape thread without desktop chrome before rotating into History', async ({ page, context, watch }) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(observeFrame, theme);
      const toolbar = page.getByRole('navigation', { name: 'Code thread', exact: true });
      const history = toolbar.getByRole('button', { name: 'History', exact: true });
      await page.goto('/code?thread=attention');
      for (const phase of ['cold', 'reloaded']) {
        if (phase === 'reloaded') await page.reload();
        if (device === 'Android') await expect(page.locator('html')).toHaveAttribute('data-os', 'android');
        await expect(page.getByRole('list', { name: 'Recent messages', exact: true })).toBeVisible();
        await expect(page.getByRole('textbox', { name: 'Follow-up', exact: true })).toBeVisible();
        await reachable(history);
        await reachable(toolbar.getByRole('link', { name: 'New thread', exact: true }));
        await checkFrame(page, phase);
      }
      await page.setViewportSize({ width: height, height: 844 });
      await reachable(history);
      await history.tap();
      const drawer = page.getByRole('dialog', { name: 'History', exact: true });
      await expect(drawer).toHaveCSS('opacity', '1');
      await expect(drawer.getByRole('link', { name: /Review checkout changes/ })).toBeVisible();
      await checkFrame(page, 'portrait-history');
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
