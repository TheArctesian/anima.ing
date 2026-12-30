import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';

// Only SceneEngine implements this specimen's choice. No runner permissions are changed.
test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });

async function expectKeyboardRing(row: Locator) {
  await expect.poll(() => row.evaluate(node => {
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.color = 'var(--focus-ring)';
    probe.style.outline = 'var(--border-focus) solid var(--focus-ring)';
    node.append(probe);
    const expected = getComputedStyle(probe);
    const actual = getComputedStyle(node);
    const result = {
      focused: document.activeElement === node,
      solid: actual.outlineStyle === 'solid',
      width: parseFloat(actual.outlineWidth) > 0 && actual.outlineWidth === expected.outlineWidth,
      color: actual.outlineColor === expected.color,
    };
    probe.remove();
    return result;
  })).toEqual({ focused: true, solid: true, width: true, color: true });
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['dark', 'light'] as const) {
    test('DS-10: dismiss and change new-thread specimen permissions in ' + theme, async ({ page, watch, hub }, info) => {
      await page.emulateMedia({ colorScheme: theme });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/code-kit/composer');
      const lane = page.locator('[data-kit="new-thread"]');
      const strip = lane.locator('[data-slot="composer-context-strip"]');
      const trigger = strip.getByRole('button', { name: /^Permissions:/ });
      const menu = strip.getByRole('dialog', { name: 'Permissions' });
      const selected = menu.getByRole('radio', { name: 'Supervised' });
      const full = menu.getByRole('radio', { name: 'Full access' });
      const draft = lane.getByRole('textbox');
      await expect(trigger).toHaveAccessibleName('Permissions: Supervised');
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      await expect(page.locator('[data-kit="running-empty"] [data-slot="composer-context-strip"]')).toHaveCount(0);
      await page.evaluate(() => document.fonts.ready);
      await lane.evaluate(el => el.scrollIntoView({ block: 'center' }));
      await draft.focus();
      await page.keyboard.type('Keep this draft');
      await trigger.press('Enter');
      await expect(trigger).toHaveAttribute('aria-expanded', 'true');
      await expect(selected).toBeChecked();
      await expect(selected).toBeFocused();
      await expectKeyboardRing(selected);
      await expect(menu).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('permissions.png'), animations: 'disabled', scale: 'css' });
      await page.keyboard.press('ArrowRight');
      await expect(selected).toBeChecked();
      await expect(selected).not.toBeFocused();
      await expectKeyboardRing(menu.getByRole('radio', { name: 'Auto-accept edits' }));
      await page.keyboard.press('Escape');
      await expect(menu).toBeHidden();
      await expect(trigger).toBeFocused();
      await expect(trigger).toHaveAccessibleName('Permissions: Supervised');

      await trigger.click();
      await expect(selected).toBeFocused();
      await draft.click({ position: { x: 12, y: 8 } });
      await expect(menu).toBeHidden();
      await expect(trigger).toHaveAttribute('aria-expanded', 'false');
      await expect(draft).toBeFocused();

      await trigger.press('Enter');
      await expect(selected).toBeChecked();
      await full.click();
      await expect(menu).toBeHidden();
      await expect(trigger).toBeFocused();
      await expect(trigger).toHaveAccessibleName('Permissions: Full access');
      await expect(draft).toHaveText('Keep this draft');
      await page.screenshot({ path: info.outputPath('changed.png'), animations: 'disabled', scale: 'css' });
      await trigger.press('Enter');
      await expect(full).toBeChecked();
      await expect(full).toBeFocused();
      await expectKeyboardRing(full);
      await page.keyboard.press('Escape');
      await expect(trigger).toBeFocused();
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  }
}
