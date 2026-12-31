import type { Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { attachmentTransport } from './attachment-transport';
import { followUps } from '../follow-up-receipts';

test.use({ signedIn: true, userAgent: IPHONE, hasTouch: true, reducedMotion: 'reduce' });

async function attachNote(page: Page) {
  const actions = page.getByRole('region', { name: 'Thread actions' });
  await actions.getByRole('button', { name: 'Add attachment' }).tap();
  await actions.locator('input[type=file]:not([accept])').setInputFiles({
    name: 'note.txt', mimeType: 'text/plain', buffer: Buffer.from('Note'),
  });
  await expect(actions.getByRole('button', { name: 'Remove note.txt' })).toBeVisible();
}

test('retry a lost receipt with the original attachment batch and command', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const state = await followUps(page, true);
  const { parts } = await attachmentTransport(page);
  await page.goto('/code?thread=attention');
  await page.getByRole('textbox', { name: 'Follow-up' }).fill('Review my note.');
  await attachNote(page);
  await page.getByRole('button', { name: 'Send follow-up' }).tap();
  const retry = page.getByRole('button', { name: 'Retry same follow-up' });
  await expect(retry).toBeVisible();
  await expect(page.getByRole('button', { name: 'Remove note.txt' })).toBeDisabled();
  await page.screenshot({ path: info.outputPath('attached-retry.png'), scale: 'css', animations: 'disabled' });
  await retry.tap();
  await expect.poll(() => state.sent.length).toBe(2);
  expect(state.sent[0]).toMatchObject({ files: parts[0]?.batch, command: expect.any(String) });
  expect(state.sent[1]).toEqual(state.sent[0]);
  expect(parts).toHaveLength(1);
  await expect(page.getByRole('region', { name: 'Thread actions' })).toContainText('Waiting for its result');
  state.recorded = true;
  await page.evaluate(() => window.dispatchEvent(new Event('online')));
  await expect(page.getByRole('textbox', { name: 'Follow-up' })).toHaveValue('');
  await expect(page.getByRole('button', { name: 'Remove note.txt' })).toHaveCount(0);
  expect(state.sent).toHaveLength(2);
  expect(watch.pageErrors).toEqual([]);
});
