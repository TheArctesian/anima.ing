import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, viewport: { width: 800, height: 900 } });

for (const reducedMotion of ['no-preference', 'reduce'] as const) {
  test.describe('Log count header with motion ' + reducedMotion, () => {
    test.use({ reducedMotion });

    test('LOG-011: the disclosure fits throughout both transitions at 200% text', async ({ page, watch }, info) => {
      await page.addInitScript(() => {
        localStorage.setItem('anima.typeface.ui', 'opendyslexic');
        localStorage.setItem('anima.theme', 'dark');
      });
      await page.goto('/devices');
      const logs = page.getByRole('region', { name: 'Logs', exact: true });
      await expect(logs.getByRole('button', { name: '1 warning', exact: true })).toBeVisible();
      await page.evaluate(async () => {
        document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      });
      const toggle = logs.getByRole('button', { name: /^(Expand|Collapse)$/ });
      const transitions = [];
      for (const open of [true, false]) {
        await expect(toggle).toBeInViewport({ ratio: 1 });
        const sample = await toggle.evaluate(async node => {
          const icon = node.querySelector('.turn');
          if (!(node instanceof HTMLButtonElement) || !icon) throw new Error('Missing disclosure icon');
          // Start and sample in the same task so a busy worker cannot skip an intermediate frame.
          icon.getBoundingClientRect();
          node.click();
          await Promise.resolve();
          const animations = icon.getAnimations();
          const overflow: number[] = [];
          const outside: number[] = [];
          for (const animation of animations) animation.pause();
          for (let frame = 0; frame <= 10; frame++) {
            for (const animation of animations) animation.currentTime = Number(animation.effect?.getTiming().duration) * frame / 10;
            await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
            const iconBox = icon.getBoundingClientRect();
            const box = node.getBoundingClientRect();
            outside.push(Math.max(box.left - iconBox.left, iconBox.right - box.right));
            overflow.push(node.scrollWidth - node.clientWidth);
          }
          for (const animation of animations) animation.finish();
          return { transitions: animations.length, overflow, outside };
        });
        transitions.push(sample);
        await expect(toggle).toHaveAttribute('aria-expanded', String(open));
      }
      await page.screenshot({ path: info.outputPath('collapsed.png'), scale: 'css', animations: 'disabled' });
      for (const sample of transitions) {
        expect(Math.max(...sample.overflow), JSON.stringify(sample)).toBeLessThanOrEqual(1);
        expect(Math.max(...sample.outside), JSON.stringify(sample)).toBeLessThanOrEqual(1);
        expect(sample.transitions).toBe(reducedMotion === 'reduce' ? 0 : 1);
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
