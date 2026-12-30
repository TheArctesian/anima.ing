import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

async function checkVoiceControls(page: Page) {
  // The recording fixtures are independent snapshots. Never activate the microphone.
  const name = 'Start voice input';
  const mic = page.locator('[data-kit="new-thread"]').getByRole('button', { name });
  await expect(page.locator('[data-kit="real-idle"]').getByRole('button', { name })).toHaveCount(0);
  await expect(mic).toBeEnabled();
  await mic.hover();
  const tip = page.getByRole('tooltip').filter({ hasText: name });
  await expect(tip).toBeVisible();
  await mic.press('Escape');
  await expect(tip).toBeHidden();
  await expect(mic).toBeFocused();
  const voice = page.locator('[data-kit="voice"]');
  const phases = voice.getByRole('group', { name: 'Voice input' });
  await expect(phases.getByRole('status')).toHaveText(['Starting…', 'Recording', 'Transcribing…']);
  const finish = { name: 'Finish voice input' };
  await expect(phases.nth(0).getByRole('button', finish)).toBeDisabled();
  await expect(phases.nth(1).getByRole('button', finish)).toBeEnabled();
  await expect(phases.nth(2).getByRole('button', finish)).toHaveCount(0);
  await expect(phases.nth(0)).toContainText('0:00');
  await expect(phases.nth(1)).toContainText('0:42');
  for (const phase of await phases.all()) {
    await expect(phase.getByRole('button', { name: 'Cancel voice input' })).toBeEnabled();
    expect(await phase.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  }
  return voice;
}

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['light', 'dark'] as const) {
    test.describe('Composer controls in ' + theme, () => {
      test.beforeEach(async ({ page }) => {
        await page.emulateMedia({ colorScheme: theme });
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/code-kit/composer');
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await expect(page.locator('[data-kit="new-thread"]').getByRole('textbox')).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
      });

      test('DS-10: change effort via tools and insert one skill without sending', async ({ page, watch, hub }, info) => {
        const lane = page.locator('[data-kit="new-thread"]');
        const draft = lane.getByRole('textbox');
        await draft.click();
        await page.keyboard.type('Check release');
        const add = lane.getByRole('button', { name: 'Add to message' });
        const menu = lane.getByRole('dialog', { name: 'Add to message' });
        const tools = menu.getByRole('region', { name: 'Tools' });
        await add.press('Enter');
        await expect(tools.getByRole('button', { name: '/clear' })).toHaveCount(0);
        await tools.getByRole('button', { name: '/model', exact: true }).press('Enter');
        await expect(menu).toBeHidden();
        const picker = lane.getByRole('dialog', { name: 'Model', exact: true });
        await expect(picker.getByRole('combobox')).toBeFocused();
        await expect(picker.getByRole('radio', { name: /^High/ })).toBeChecked();
        const low = picker.getByRole('radio', { name: 'Low', exact: true });
        await low.press('Space');
        await expect(low).toBeChecked();
        await page.keyboard.press('Escape');
        await expect(picker).toBeHidden();
        await expect(draft).toBeFocused();
        await expect(draft).toHaveText('Check release');
        await expect(lane.getByRole('button', { name: 'Opus 5, Low · Thinking' })).toBeVisible();

        await add.press('Enter');
        const audit = tools.getByRole('button', { name: 'Test audit', exact: true });
        await audit.focus();
        await page.keyboard.press('Escape');
        await expect(add).toBeFocused();
        await expect(draft).toHaveText('Check release');
        await add.press('Enter');
        await audit.press('Enter');
        await expect(draft).toBeFocused();
        const chip = draft.getByRole('img', { name: 'Skill test-audit' });
        await expect(chip).toHaveAttribute('data-source', '$test-audit');
        await expect(chip).toHaveAttribute('contenteditable', 'false');
        await page.keyboard.type('before tagging');
        await expect(draft).toHaveText('Check release Test audit before tagging');
        await expect(chip).toHaveCount(1);
        await lane.screenshot({ path: info.outputPath('skill-draft.png'), animations: 'disabled', scale: 'css' });
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-10: check microphone availability and the three simulated voice phases', async ({ page, watch, hub }, info) => {
        const voice = await checkVoiceControls(page);
        await voice.screenshot({ path: info.outputPath('voice-phases.png'), animations: 'disabled', scale: 'css' });
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });
    });
  }
}
