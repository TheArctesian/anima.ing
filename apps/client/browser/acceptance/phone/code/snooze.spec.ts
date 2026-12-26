import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { serveThreads } from '../../../gallery/code-phone/marked-threads';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

async function preparePhone(page: Page, width: number) {
  const context = page.context();
  if (width === 390) await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.setViewportSize({ width, height: width === 390 ? 844 : 700 });
  await context.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 390 ? 'light' : 'dark');
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await serveThreads(page);
}

async function closeSheet(dialog: Locator) {
  await expect(dialog).toHaveCSS('opacity', '1');
  const events = await dialog.evaluateHandle(node => {
    const trace: string[] = [];
    for (const type of ['outrostart', 'outroend']) {
      node.addEventListener(type, () => { if (node.isConnected) trace.push(type); }, { once: true });
    }
    return trace;
  });
  await dialog.getByRole('button', { name: 'Close', exact: true }).tap();
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => events.jsonValue()).toEqual(['outrostart', 'outroend']);
  await events.dispose();
}

async function checkNewSchedule(schedule: Locator, later: number) {
  await expect(schedule.getByRole('radio', { name: 'Date and time' })).toBeChecked();
  const wake = await schedule.evaluate(form => {
    const date = form.querySelector<HTMLInputElement>('input[type=date]')?.value ?? '';
    const time = form.querySelector<HTMLInputElement>('input[type=time]')?.value ?? '';
    return new Date(date + 'T' + time).getTime();
  });
  expect(wake).toBeGreaterThan(later);
}

for (const width of [390, 320]) {
  test('DS-14: touching Close or the backdrop returns Snooze to its own row at ' + String(width) + 'px', async ({ page, watch }, info) => {
    await preparePhone(page, width);
    const writes: string[] = [];
    page.on('request', request => {
      if (request.postData()?.includes('MobileMarkThread')) writes.push(request.method());
    });
    const opened = Date.now();
    await page.clock.setFixedTime(opened);
    await page.goto('/code');
    const dialog = page.getByRole('dialog', { name: 'Snooze', exact: true });
    const audit = 'Read the audit';
    const tidy = 'Tidy the order summary';
    const trigger = (name: string) => page.getByRole('button', { name: 'Snooze ' + name, exact: true });
    await expect(trigger(audit)).toBeAttached();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    for (const [name, action] of [[audit, 'close'], [tidy, 'backdrop'], [audit, 'custom']] as const) {
      const source = trigger(name);
      await source.evaluate(el => { el.scrollIntoView({ inline: 'start', block: 'center' }); });
      await expect(source).toBeInViewport({ ratio: 0.99 });
      await source.tap();
      await expect(dialog).toBeVisible();
      await expect.poll(() => dialog.evaluate(el => el.contains(document.activeElement))).toBe(true);
      if (action === 'close') {
        await closeSheet(dialog);
      } else if (action === 'backdrop') {
        const outside = await dialog.evaluate(el => el.getBoundingClientRect().left / 2);
        expect(outside).toBeGreaterThan(0);
        await page.touchscreen.tap(outside, 250);
      } else {
        await dialog.getByRole('button', { name: /Custom/ }).tap();
        const custom = page.getByRole('dialog', { name: 'Custom snooze' });
        await expect(custom).toBeVisible();
        if (width === 390) await custom.getByRole('radio', { name: 'Duration' }).tap();
        await page.keyboard.press('Escape');
        await expect(custom).toHaveCount(0);
      }
      await expect(dialog).toHaveCount(0);
      await expect(source).toBeFocused();
      await expect(source).toBeInViewport({ ratio: 0.99 });
      await expect(page).toHaveURL(/\/code$/u);
      await page.screenshot({ path: info.outputPath(action + '.png'), animations: 'disabled', scale: 'css' });
      expect(writes).toEqual([]);
    }
    // An idle phone may keep the inbox mounted overnight. A cancelled draft must
    // not bring back yesterday's time or an old duration when the sheet reopens.
    const later = opened + 86_400_000;
    await page.clock.setFixedTime(later);
    await trigger(audit).press('Enter');
    await dialog.getByRole('button', { name: /Custom/ }).tap();
    const schedule = page.getByRole('dialog', { name: 'Custom snooze' });
    await expect(schedule).toHaveCSS('opacity', '1');
    await page.screenshot({ path: info.outputPath('reopened.png'), animations: 'disabled', scale: 'css' });
    await checkNewSchedule(schedule, later);
    await checkActionLabels(schedule);
    await schedule.getByRole('button', { name: 'Cancel' }).tap();
    await expect(schedule).toHaveCount(0);
    await expect(trigger(audit)).toBeFocused();
    expect(writes).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}

async function checkActionLabels(schedule: Locator) {
  for (const name of ['Cancel', 'Snooze']) {
    const action = schedule.getByRole('button', { name });
    await expect(action).toBeInViewport({ ratio: 0.99 });
    expect(await action.evaluate(button => {
      const range = document.createRange();
      // Firefox also reports empty fragment boxes for the template around the label.
      const text = Array.from(button.childNodes).find(node => node.nodeType === Node.TEXT_NODE && node.textContent?.trim());
      if (!text) throw new Error('Missing action label');
      range.selectNodeContents(text);
      return new Set(Array.from(range.getClientRects(), rect => Math.round(rect.top))).size;
    })).toBe(1);
  }
}
