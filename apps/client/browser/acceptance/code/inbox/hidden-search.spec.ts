import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  signedIn: true,
  userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36',
});

for (const [width, theme] of [[1280, 'dark'], [620, 'light']] as const) {
  test(`DS-10: slash reveals hidden thread search and leaves draft typing alone at ${width}px`, async ({ page, context, watch }, info) => {
    await installDesktopShell(context, EVERY_STATE);
    await page.setViewportSize({ width, height: 720 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    const toggle = page.getByRole('button', { name: /^Toggle the thread list/ });
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await expect(toggle).toHaveAttribute('aria-pressed', String(width === 1280));
    if (width === 1280) await toggle.press('Enter');
    await expect(toggle).toHaveAttribute('aria-pressed', 'false');
    await expect(inbox).toHaveCount(0);
    await toggle.press('/');
    const search = inbox.getByRole('combobox', { name: 'Search threads' });
    await expect(search).toBeFocused();
    await expect(search).toHaveValue('');
    await expect(search).toBeInViewport({ ratio: 1 });
    await expect(toggle).toHaveAttribute('aria-pressed', 'true');
    await page.screenshot({ path: info.outputPath('revealed.png'), animations: 'disabled', scale: 'css' });
    await inbox.getByRole('button', { name: 'New thread' }).press('Enter');
    const draft = page.getByRole('form', { name: 'Composer', exact: true }).getByRole('textbox');
    await draft.fill('Review');
    await draft.press('End');
    await draft.press('/');
    await expect(draft).toBeFocused();
    await expect(draft).toHaveText('Review/');
    await expect(toggle).toHaveAttribute('aria-pressed', String(width === 1280));
    expect(watch.pageErrors).toEqual([]);
  });
}
