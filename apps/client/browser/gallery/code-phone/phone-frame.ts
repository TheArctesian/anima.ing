import { expect, type Page } from '@playwright/test';

export const ANDROID = 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36';
export const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148';

export async function expectPhoneFrame(page: Page): Promise<void> {
  await expect(page.locator('html[data-titlebar], [role="group"][aria-label="Window"]')).toHaveCount(0);
  await expect(page.locator('[data-tauri-drag-region], .handles > [data-direction]')).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^(Minimi[sz]e|Maximi[sz]e|Restore|Close) window$/ })).toHaveCount(0);
}
