import { expect, test } from '../../../test-hub';
import { readings } from '../fixtures/readings';

const modes = [
  ['wide desktop dark', 1440, 'dark'],
  ['wide desktop light', 1440, 'light'],
  ['compact desktop', 800, 'dark'],
  ['phone portrait touch', 390, 'light'],
  ['200% text', 320, 'dark'],
  ['reduced motion', 1280, 'light'],
] as const;

for (const [mode, width, theme] of modes) {
  test.describe('HSE-024 inspector ' + mode, () => {
    const phone = width < 768;
    test.use({
      signedIn: true, hasTouch: phone, viewport: { width, height: 844 },
      reducedMotion: mode === 'reduced motion' ? 'reduce' : 'no-preference',
    });

    for (const sample of ['missing', 'older', 'limits'] as const) {
      test('inspect ' + sample + ' readings', async ({ page, watch }, info) => {
        const count = await readings(page, sample);
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/hosting');
        const usage = page.getByRole('button', { name: 'Resource use', exact: true });
        const select = page.getByRole('button', { name: 'mosaic on atlas', exact: true });
        await expect(select).toBeVisible();
        if (mode === '200% text') await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        if (mode === '200% text') {
          await page.evaluate(() => document.fonts.ready);
          const list = page.getByRole('radiogroup', { name: 'List', exact: true });
          const apps = list.getByRole('radio', { name: 'Applications' });
          const containers = list.getByRole('radio', { name: 'Containers' });
          const deploy = page.getByRole('button', { name: 'Deploy Compose', exact: true });
          for (const action of [apps, containers, deploy]) {
            await expect(action).toBeVisible();
            expect(await action.evaluate(node => {
              const rect = node.getBoundingClientRect();
              return rect.left >= 0 && rect.right <= innerWidth && node.scrollWidth <= node.clientWidth;
            })).toBe(true);
          }
          expect(await apps.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(
            await containers.evaluate(node => node.getBoundingClientRect().top));
          if (sample === 'limits') await page.screenshot({ path: info.outputPath('header.png'), scale: 'css' });
        }
        if (phone) await usage.tap();
        else await usage.press('Space');
        await expect.poll(count).toBe(1);
        if (phone) await select.tap();
        else await select.press('Enter');

        const summary = page.locator('.facts section').filter({ has: page.getByRole('heading', { name: 'Resource use' }) });
        await expect(summary).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
        let focus = summary.locator('.usage');
        if (sample === 'missing') {
          await expect(summary).toContainText('No current reading');
          await expect(summary.locator('dd, time')).toHaveCount(0);
        } else if (sample === 'older') {
          await expect(summary).toContainText('Different sample times');
          await expect(summary.locator('dd')).toHaveText(['2 of 2 readings', '2 of 2 readings']);
          await expect(summary.locator('time')).toHaveCount(0);
        } else {
          await expect(summary.locator('dd')).toHaveText(['127.5 %', '1.0 GiB']);
          const web = page.getByRole('rowheader', { name: /^mosaic-web/ });
          const db = page.getByRole('rowheader', { name: /^mosaic-db/ });
          await expect(web.getByRole('meter')).toHaveAttribute('aria-valuetext', '512.0 MiB of 1.0 GiB');
          await expect(db).toContainText('of 256.0 MiB');
          await expect(db.getByRole('meter')).toHaveCount(0);
          const port = web.locator('code');
          await expect(port).toHaveText('[2001:db8:ab:cd::1]:18080->8080/tcp');
          focus = port;
          expect(await port.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
          expect(await port.evaluate(node => [...node.querySelectorAll('span')].map(part => {
            const range = document.createRange();
            range.selectNodeContents(part);
            return [part.textContent, new Set([...range.getClientRects()].map(rect => rect.top)).size];
          }))).toEqual([['18080', 1], ['->8080/tcp', 1]]);
        }
        await expect(summary.getByRole('meter')).toHaveCount(0);
        await focus.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
        await expect(focus).toBeInViewport({ ratio: 1 });
        await expect.poll(() => focus.evaluate(node => node.getBoundingClientRect().bottom < innerHeight - 32)).toBe(true);
        await expect.poll(() => summary.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
        await page.screenshot({ path: info.outputPath('inspector.png'), animations: 'disabled', scale: 'css' });
        expect(count()).toBe(1);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}
