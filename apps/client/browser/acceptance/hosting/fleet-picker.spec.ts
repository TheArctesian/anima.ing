import { expect, test } from '../../test-hub';
import { activityFixture } from '../../gallery/hosting/applications/fixtures/activity';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

for (const [width, theme] of [[768, 'dark'], [800, 'light'], [820, 'dark']] as const) {
  test(`HSE-021: keep All machines clear of the arrow at ${width}px in OpenDyslexic`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(value => {
      localStorage.setItem('anima.theme', value);
      localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    }, theme);
    await activityFixture(page);
    await page.goto('/hosting');
    const machine = page.getByRole('combobox', { name: 'Machine', exact: true });
    await expect(machine.locator('option:checked')).toHaveText('All machines');
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: info.outputPath('filters.png'), animations: 'disabled', scale: 'css' });
    const sort = page.getByRole('combobox', { name: 'Sort', exact: true });
    if (width >= 800) {
      const top = await machine.evaluate(node => node.getBoundingClientRect().top);
      expect(await sort.evaluate(node => node.getBoundingClientRect().top)).toBeCloseTo(top, 0);
    }
    for (const control of [machine, sort]) {
      await expect(control).toBeInViewport({ ratio: 1 });
      await control.tap({ trial: true });
      const fit = await control.evaluate(node => {
        const canvas = document.createElement('canvas').getContext('2d');
        if (!(node instanceof HTMLSelectElement) || !canvas || !node.selectedOptions[0]) throw new Error('Expected native picker');
        const style = getComputedStyle(node);
        canvas.font = style.fontWeight + ' ' + style.fontSize + ' ' + style.fontFamily;
        const available = node.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
        return { font: style.fontFamily, overflow: canvas.measureText(node.selectedOptions[0].label).width - available };
      });
      expect(fit.font).toContain('OpenDyslexic');
      expect(fit.overflow, control.toString()).toBeLessThanOrEqual(0);
    }
    await machine.selectOption({ label: 'atlas' });
    await expect(machine.locator('option:checked')).toHaveText('atlas');
    await machine.selectOption({ label: 'All machines' });
    await expect(machine).toHaveValue('');
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    expect(watch.pageErrors).toEqual([]);
  });
}
