import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

const phone = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148';
const tablet = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15) AppleWebKit/605.1.15 Version/18.0 Safari/605.1.15';

// WebKit has no Touch constructor. Dispatch to the element a finger would actually reach.
async function swipe(workspace: Locator, gesture: 'edge' | 'outside' | 'interior' | 'vertical' | 'cancel') {
  return workspace.evaluate((root, kind) => {
    const box = root.getBoundingClientRect();
    const x = box.left + (kind === 'outside' ? -4 : kind === 'interior' ? 64 : 8);
    const y = Math.max(box.top, 0) + 80;
    // An overflowing child can receive a touch in the gutter outside the workspace.
    const overhang = document.createElement('span');
    if (kind === 'outside') {
      overhang.style.cssText = `position:fixed;left:${x - 2}px;top:${y - 2}px;width:4px;height:4px;`;
      root.append(overhang);
    }
    const target = document.elementFromPoint(x, y);
    if (!target || !root.contains(target)) throw new Error('Workspace is obscured at the gesture start');
    const first = { clientX: x, clientY: y, identifier: 4 };
    const last = { ...first, clientX: x + 110, clientY: y + (kind === 'vertical' ? 140 : 2) };
    function dispatch(name: string, touches: object[], changedTouches: object[]) {
      const event = new Event(name, { bubbles: true, cancelable: true });
      return target?.dispatchEvent(Object.assign(event, { touches, changedTouches }));
    }
    dispatch('touchstart', [first], [first]);
    const canScroll = dispatch('touchmove', [last], [last]);
    if (kind === 'cancel') dispatch('touchcancel', [], [last]);
    dispatch('touchend', [], [last]);
    overhang.remove();
    return canScroll;
  }, gesture);
}

for (const [width, height, inset, userAgent] of [[390, 844, 0, phone], [667, 375, 44, phone], [1024, 768, 0, tablet]] as const) {
  test.describe(`Mobile Code workspace at ${width}px`, () => {
    test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });
    test('Use the visible edge for History and project Back without stealing scroll', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(() => Object.defineProperty(navigator, 'maxTouchPoints', { value: 5 }));
      for (const path of ['/code?thread=attention', '/code?new&project']) {
        await page.goto(path);
        await page.addStyleTag({ content: `:root { --safe-inline-start: ${inset}px; --safe-inline-end: ${inset}px; --safe-block-end: 20px; }` });
        const workspace = page.getByRole('group', { name: 'Code workspace' });
        const history = page.getByRole('dialog', { name: 'History' });
        const project = path.includes('project');
        await expect(workspace.getByRole('button', { name: project ? 'Back to Code' : 'History', exact: true })).toBeVisible();
        await expect(page.locator('html[data-titlebar], [role="group"][aria-label="Window"]')).toHaveCount(0);
        await page.evaluate(() => document.fonts.ready);
        expect(await workspace.evaluate(node => node.getBoundingClientRect().left)).toBeGreaterThanOrEqual(inset);
        await swipe(workspace, 'outside');
        await expect(history).toHaveCount(0);
        await swipe(workspace, 'interior');
        expect(await swipe(workspace, 'vertical')).toBe(true);
        await swipe(workspace, 'cancel');
        await expect(history).toHaveCount(0);
        await expect(page).toHaveURL(new RegExp(path.replace('?', '\\?') + '$'));
        await swipe(workspace, 'edge');
        if (project) {
          await expect(page).toHaveURL(/\/code$/);
          await expect(history).toHaveCount(0);
        } else {
          await expect(history).toBeVisible();
          await expect(history.getByRole('link', { name: /Review checkout/ })).toBeVisible();
        }
        await page.screenshot({ path: info.outputPath(project ? 'back.png' : 'history.png'), animations: 'disabled', scale: 'css' });
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
