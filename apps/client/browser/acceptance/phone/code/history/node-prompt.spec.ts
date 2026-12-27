import type { Locator } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../../synthetic/access';

const android = 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36';
const row = { workspace: '0190a000-0000-7000-8002-000000000003', generation: 1, ready: true, enabled: true };
test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce' });

function keyboard(open: boolean) {
  const area = window.visualViewport;
  if (!area) throw new Error('Missing visual viewport');
  Object.defineProperties(area, {
    offsetTop: { configurable: true, value: open ? 24 : 0 },
    height: { configurable: true, value: open ? 344 : innerHeight },
  });
  area.dispatchEvent(new Event('resize'));
}

async function visible(control: Locator) {
  await expect.poll(() => control.evaluate(el => {
    const { top, bottom, x, width, height } = el.getBoundingClientRect();
    const area = window.visualViewport;
    const bar = document.getElementById('main-nav');
    const start = area?.offsetTop ?? 0;
    const end = Math.min(start + (area?.height ?? innerHeight), bar?.offsetHeight ? bar.getBoundingClientRect().top : innerHeight);
    if (top < start || bottom > end) return { top, bottom, start, end };
    return width >= 44 && height >= 44 && [top + 2, (top + bottom) / 2, bottom - 2].every(y =>
      el.contains(document.elementFromPoint(x + width / 2, y)));
  }), { timeout: 3000 }).toBe(true);
}

async function tabControls(node: Locator, field: Locator, submit: Locator, engine: string) {
  const tab = engine === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  const controls = [
    node.getByRole('button', { name: 'Add attachment' }),
    node.getByRole('combobox', { name: 'Agent program' }),
    node.getByRole('combobox', { name: 'Agent permissions' }),
    submit,
  ];
  for (const control of controls) {
    await node.page().keyboard.press(tab);
    await expect(control).toBeFocused();
    await visible(control);
  }
  for (const control of controls.slice(0, -1).reverse().concat(field)) {
    await node.page().keyboard.press('Shift+' + tab);
    await expect(control).toBeFocused();
    await visible(control);
  }
}

for (const [width, scale, userAgent] of [[360, 100, android], [320, 200, IPHONE]] as const) {
  test.describe('Managed workspace at ' + String(width) + 'px', () => {
    test.use({ userAgent, viewport: { width, height: 800 } });
    for (const ready of [false, true]) {
      test(ready ? 'enter a task with the phone keyboard' : 'reach the disabled task controls', async ({ page, context, watch }, info) => {
        await installDesktopShell(context, EVERY_STATE);
        await installCodeAnswers(context);
        await context.route(`${HUB_ORIGIN}/graphql`, async route => {
          if (route.request().postData()?.includes('CodeNodeWorkspaces')) {
            await route.fulfill({ json: { data: { managedCodeWorkspaces: ready ? [row] : [] } } });
          } else await route.fallback();
        });
        await page.goto('/code?new');
        await page.getByRole('button', { name: 'History', exact: true }).tap();
        await page.getByRole('button', { name: 'Code on a node' }).tap();
        const node = page.getByRole('region', { name: 'Code on a node' });
        const field = node.getByRole('textbox', { name: 'Describe the coding task' });
        const submit = node.getByRole('button', { name: 'Start', exact: true });
        if (ready) await expect(field).toBeEnabled();
        else await expect(node.getByText('This node has no coding workspace yet.')).toBeVisible();
        await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
        await page.evaluate(() => document.fonts.ready);
        const shot = async (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
        await shot('entry');
        await expect(submit).toBeDisabled();
        if (width === 360) {
          await visible(field);
          await visible(submit);
        }
        if (ready) {
          await field.tap();
          await expect(field).toBeFocused();
          await page.evaluate(keyboard, true);
          await page.keyboard.type('Review the cart');
          await expect(field).toHaveValue('Review the cart');
          await expect(submit).toBeEnabled();
          await visible(field);
          await shot('keyboard');
          await tabControls(node, field, submit, info.project.name);
          if (width === 360) await visible(submit);
          await page.evaluate(keyboard, false);
          await expect(field).toBeFocused();
          await expect(field).toHaveValue('Review the cart');
        } else {
          await expect(field).toBeDisabled();
          await field.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
        }
        await visible(field);
        await submit.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
        await visible(submit);
        await shot('actions');
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}
