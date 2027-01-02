import { expect, test } from '@playwright/test';
import { voiceOrders } from '../../gallery/voice/desktop-voice';
import { ON, READY, prepareVoice } from '../../gallery/voice/fixture';
import { DEVICE_IDS, openDevice, openSettings, section } from '../../gallery/steps';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15', viewport: { width: 1060, height: 680 } });

test('EXT-025: while Voice control is off this Mac stops listening and shows no part of it', async ({ context, page }) => {
  const hub = await installSyntheticHub(context, { fixtures: (loaded) => ({ ...loaded, extensionsOff: ['voice'] }) });
  await prepareVoice(page, ON, READY);
  await hub.signIn();
  await openDevice(page, DEVICE_IDS.macMini, 'mac-mini');
  await expect.poll(() => voiceOrders(page)).toEqual(['voice_off']);
  await expect(page.getByRole('button', { name: 'Talk to this Mac' })).toHaveCount(0);
  await page.goto(`${HUB_ORIGIN}/settings#settings-voice`);
  await expect(page.getByRole('heading', { name: 'Account', exact: true })).toBeVisible();
  await expect(section(page, 'Voice control')).toHaveCount(0);
  await page.goto(`${HUB_ORIGIN}/extensions`);
  await expect(page.locator('#extension-voice')).toHaveAttribute('aria-checked', 'false');
});

test('EXT-024: while Voice control is on the Mac keeps its own switch', async ({ context, page }) => {
  const hub = await installSyntheticHub(context);
  await prepareVoice(page, ON, READY);
  await hub.signIn();
  await openSettings(page, 'Voice control');
  await expect(section(page, 'Voice control').getByRole('switch', { name: 'Talk from this Mac' })).toBeChecked();
  expect(await voiceOrders(page)).not.toContain('voice_off');
});
