import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

const plainChat = {
  model: 'local-model-with-a-long-display-name',
  prompt: 'Review the latest report.',
  reply: 'The report is ready.',
};

// Sample the expansion itself. At rest the two labels can be separate even when one slides over the other.
function watchExpansion(summary: Locator) {
  return summary.evaluateHandle(control => {
    const model = control.closest('article')?.querySelector('.model');
    if (!model) throw new Error('Missing reply model');
    const result = { frames: 0, overlap: 0 };
    function sample() {
      if (!model || !control.closest('details[open]')) return;
      const a = control.getBoundingClientRect();
      const b = model.getBoundingClientRect();
      const across = Math.min(a.right, b.right) - Math.max(a.left, b.left);
      const down = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
      result.overlap = Math.max(result.overlap, Math.min(across, down));
      if (++result.frames < 90) requestAnimationFrame(sample);
    }
    control.addEventListener('click', () => requestAnimationFrame(sample), { once: true });
    return result;
  });
}

test.use({ signedIn: true, viewport: { width: 1280, height: 820 } });

for (const theme of ['dark', 'light'] as const) {
  test('review Chat reply statistics by keyboard at double text size in ' + theme, async ({ page, context, watch, browserName }, info) => {
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await context.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ colorScheme: theme, reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode' }).press('Enter');
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message' });
    await expect(form.getByRole('button', { name: 'Model, ' + plainChat.model })).toBeVisible();
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.evaluate(() => document.fonts.ready);
    await message.fill(plainChat.prompt);
    await page.keyboard.press('Enter');
    const article = page.getByRole('article', { name: 'Reply from ' + plainChat.model });
    const summary = article.locator('summary');
    const copy = article.getByRole('button', { name: 'Copy reply' });
    const metrics = article.getByText('Estimated 5 output tokens at 4 characters per token');
    await expect(article.getByText(plainChat.reply)).toBeVisible();
    await expect(form).toHaveCSS('translate', 'none');
    await expect(page.locator('.chat .exchange')).toHaveCSS('translate', 'none');
    await message.fill('Keep the next question here.');
    await copy.focus();
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await page.keyboard.press(tab);
    await expect(summary).toBeFocused();
    await expect(summary).toHaveAccessibleName('Reply details');
    await page.screenshot({ path: info.outputPath('closed.png'), animations: 'disabled', scale: 'css' });
    const movement = await watchExpansion(summary);
    await page.keyboard.press('Enter');
    await expect(summary).toHaveAccessibleName(/First text in .* total/);
    await expect(metrics).toBeVisible();
    await expect(article.getByText(plainChat.model, { exact: true })).toBeVisible();
    await expect(summary).toBeFocused();
    await expect(article.locator('details .region')).toHaveCSS('opacity', '1');
    await page.screenshot({ path: info.outputPath('opened.png'), animations: 'disabled', scale: 'css' });
    await expect(summary).toBeInViewport({ ratio: 1 });
    await expect(metrics).toBeInViewport({ ratio: 1 });
    const result = await movement.jsonValue();
    expect(result.frames).toBeGreaterThan(0);
    expect(result.overlap).toBe(0);
    await expect(article.locator('details')).toHaveCSS('translate', 'none');
    await page.keyboard.press('Space');
    await expect(metrics).toBeHidden();
    await expect(summary).toBeFocused();
    await expect(summary).toBeInViewport({ ratio: 1 });
    await page.keyboard.press('Shift+' + tab);
    await expect(copy).toBeFocused();
    await expect(message).toHaveText('Keep the next question here.');
    expect(watch.pageErrors).toEqual([]);
  });
}
