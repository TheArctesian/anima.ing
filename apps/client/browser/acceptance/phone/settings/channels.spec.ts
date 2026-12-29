import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ANDROID, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';

test.use({
  signedIn: true, reducedMotion: 'reduce', hasTouch: true,
  userAgent: ANDROID, viewport: { width: 320, height: 740 },
});

async function position(control: Locator) {
  return control.evaluate(async node => {
    await document.fonts.ready;
    await new Promise(requestAnimationFrame);
    const box = node.getBoundingClientRect();
    return [Math.round(box.left + scrollX), Math.round(box.top + scrollY)];
  });
}

async function reachable(control: Locator) {
  await expect(control).toBeFocused();
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const ring = Math.max(0, parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset));
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    return {
      fits: nav && box.left >= ring && box.top >= ring && box.right + ring <= innerWidth && box.bottom + ring <= nav.top,
      hit: node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2)),
      touch: Math.min(box.width, box.height) >= 44,
    };
  })).toEqual({ fits: true, hit: true, touch: true });
}

async function checkAddContent(add: Locator) {
  const content = await add.evaluate(node => {
    const button = node.getBoundingClientRect();
    const icon = node.querySelector('svg');
    const label = node.querySelector('span');
    if (!icon || !label) throw new Error('Missing Add channel icon or label');
    const range = document.createRange();
    range.selectNodeContents(label);
    const lines = Array.from(range.getClientRects());
    const outside = [icon.getBoundingClientRect(), ...lines].filter(rect =>
      rect.left < button.left || rect.right > button.right || rect.top < button.top || rect.bottom > button.bottom);
    return { lines: lines.length, outside: outside.map(rect => rect.toJSON()) };
  });
  expect(content.lines).toBeGreaterThan(0);
  expect(content.outside).toEqual([]);
}

async function revealLabels(add: Locator, first: Locator) {
  const page = add.page();
  const heading = first.locator('.head');
  const clearance = () => heading.evaluate(node => {
    const nav = document.querySelector('#main-nav');
    if (!nav) throw new Error('Phone navigation missing');
    return nav.getBoundingClientRect().top - node.getBoundingClientRect().bottom;
  });
  // WebKit can center Add channel against the entire screen, including the fixed bar.
  for (let step = 0; step < 4; step++) {
    const gap = await clearance();
    if (gap >= 0) break;
    await expect(add).toBeFocused();
    await page.keyboard.press('ArrowDown');
    await expect.poll(clearance).toBeGreaterThan(gap);
  }
  await expect.poll(clearance).toBeGreaterThanOrEqual(0);
  await reachable(add);
  const name = await checkLabel(first.getByText('ops-webhook', { exact: true }));
  const kind = await checkLabel(first.getByText('Webhook', { exact: true }));
  expect(name.length).toBeLessThanOrEqual(2);
  expect(Math.min(...kind.map(line => line.top))).toBeGreaterThanOrEqual(Math.max(...name.map(line => line.bottom)));
}

async function checkLabel(label: Locator) {
  await expect(label).toBeInViewport({ ratio: 1 });
  const lines = await label.evaluate(node => {
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    const text = document.createRange();
    text.selectNodeContents(node);
    return Array.from(text.getClientRects(), line => {
      const hit = document.elementFromPoint(line.left + line.width / 2, line.top + line.height / 2);
      const visible = node.contains(hit) && nav !== undefined && line.bottom <= nav.top;
      return { visible, top: line.top, bottom: line.bottom, navTop: nav?.top, bounds: line.toJSON(), hit: hit?.tagName, style: hit?.className };
    });
  });
  expect(lines.length).toBeGreaterThan(0);
  expect(lines.filter(line => !line.visible)).toEqual([]);
  return lines;
}

test('R-096: phone Channels stay in place and keep focus when the list arrives at double text', async ({ page, watch }, info) => {
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  let requested = false;
  await onOperations(page, ['NotificationChannels'], async route => {
    requested = true;
    await pending;
    await route.fallback();
  });
  const channels = page.getByRole('heading', { name: 'Channels', exact: true });
  const add = page.getByRole('button', { name: 'Add channel', exact: true });
  const list = page.locator('.channels .stack[aria-busy]');
  const skeleton = list.locator('.skeleton');
  const expiry = page.getByText('Expiry and default template', { exact: true });
  const send = page.getByRole('button', { name: /^Send test through / }).first();
  let before: number[][];
  try {
    await page.goto('/settings#settings-notifications');
    await expect.poll(() => requested).toBe(true);
    await expect(channels).toBeVisible();
    await page.evaluate(async () => {
      document.documentElement.style.fontSize = '200%';
      document.body.getBoundingClientRect();
      await document.fonts.ready;
    });
    await expect(list).toHaveAttribute('aria-busy', 'true');
    await expect(expiry).toHaveCount(1);
    await expect(expiry).toBeHidden();
    await expect(send).toBeHidden();
    await expect(skeleton).toBeVisible();
    await add.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await add.focus();
    before = [await position(channels), await position(add)];
    await page.screenshot({ path: info.outputPath('pending.png'), scale: 'css' });
    await expect(channels).toBeInViewport({ ratio: 1 });
    await reachable(add);
  } finally {
    release();
  }
  await expect(list).toHaveAttribute('aria-busy', 'false');
  await expect(expiry).toBeVisible();
  await expect(send).toBeEnabled();
  // The inert skeleton can still paint over the first row after aria-busy clears.
  // Wait for its minimum display period and outro to end before checking text.
  await expect(skeleton).toHaveCount(0);
  expect([await position(channels), await position(add)]).toEqual(before);
  await reachable(add);
  await page.screenshot({ path: info.outputPath('loaded-before-scroll.png'), scale: 'css' });
  await checkAddContent(add);
  await revealLabels(add, list.getByRole('listitem').first());
  await page.screenshot({ path: info.outputPath('loaded.png'), scale: 'css' });
  const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await page.keyboard.press(tab);
  await expect(send).toBeFocused();
  await page.screenshot({ path: info.outputPath('focused.png'), scale: 'css' });
  await expect(send).toHaveCSS('outline-style', 'solid');
  await reachable(send);
  await expectPhoneFrame(page);
  expect(watch.pageErrors).toEqual([]);
});
