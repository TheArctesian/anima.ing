import { expect, test } from '../../test-hub';
import { DEVICE_IDS, openDevice, openSettings, section } from '../../gallery/steps';
import { NEW, ON, READY, prepareVoice, speech } from '../../gallery/voice/fixture';

test.use({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15', signedIn: true, viewport: { width: 1060, height: 680 } });

test('VOC-046: keyboard opens the Mac voice dialog and Escape restores its trigger', async ({ page, watch }) => {
  await prepareVoice(page, ON, READY);
  await openDevice(page, DEVICE_IDS.macMini, 'mac-mini');
  const trigger = page.getByRole('button', { name: 'Talk to this Mac' });
  const dialog = page.getByRole('dialog', { name: 'Talk to this Mac' });
  await trigger.press('Enter');
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Close' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('button', { name: 'Voice settings' })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  await trigger.press('Space');
  await dialog.getByRole('button', { name: 'Voice settings' }).click();
  await expect(section(page, 'Voice control').getByRole('switch', { name: 'Talk from this Mac' })).toBeChecked();
  await expect(page.getByLabel('Key to hold')).toHaveValue('option_space');
  expect(watch.pageErrors).toEqual([]);
});

test('VOC-046: leaving the nonmodal voice panel with Tab closes it without taking focus back', async ({ page, watch }) => {
  await prepareVoice(page, ON, READY);
  await openDevice(page, DEVICE_IDS.macMini, 'mac-mini');
  const trigger = page.getByRole('button', { name: 'Talk to this Mac' });
  await trigger.click();
  const dialog = page.getByRole('dialog', { name: 'Talk to this Mac' });
  await dialog.getByRole('button', { name: 'Voice settings' }).press('Tab');
  await expect(dialog).toBeHidden();
  await expect(trigger).not.toBeFocused();
  expect(await page.evaluate(() => document.activeElement !== document.body)).toBe(true);
  await page.setViewportSize({ width: 1000, height: 600 });
  await trigger.click();
  await expect(dialog).toBeVisible();
  await page.getByRole('heading', { level: 1, name: 'mac-mini' }).click();
  await expect(dialog).toBeHidden();
  expect(watch.pageErrors).toEqual([]);
});

test('VOC-046: the download status and microphone step fit a short window with large text', async ({ page, watch }) => {
  await prepareVoice(page, NEW, speech({ state: 'DOWNLOADING', progress: { bytes: 302, totalBytes: 672, bytesPerSecond: 20, secondsLeft: 18 } }));
  await openDevice(page, DEVICE_IDS.macMini, 'mac-mini');
  const trigger = page.getByRole('button', { name: 'Set up voice on this Mac' });
  await trigger.click();
  const dialog = page.getByRole('dialog', { name: 'Set up voice on this Mac' });
  await expect(dialog.getByRole('status')).toHaveText('Downloading, 44%');
  await page.setViewportSize({ width: 860, height: 420 });
  await page.evaluate(async () => { document.documentElement.style.fontSize = '200%'; await document.fonts.ready; });
  await expect(dialog.getByRole('button', { name: 'Turn on' })).toBeDisabled();
  await expect(dialog).toBeInViewport({ ratio: 0.99 });
  expect(await dialog.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  const allow = dialog.getByRole('button', { name: 'Allow microphone' });
  // Finish the opening transform before Playwright tries to center the click target.
  await dialog.evaluate(async node => {
    const panel = node.closest('[popover]');
    await Promise.all((panel?.getAnimations() ?? []).map(animation => animation.finished));
  });
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await dialog.getByRole('button', { name: 'Close' }).press(tab);
  await expect(allow).toBeFocused();
  const step = dialog.getByRole('listitem').filter({ hasText: 'Let Anima use the microphone' });
  await expect(step.locator('.number')).toBeInViewport({ ratio: 1 });
  await expect(step.locator('strong')).toBeInViewport({ ratio: 1 });
  await expect(allow).toBeInViewport({ ratio: 1 });
  // A geometrically visible control may still be behind the navigation rail.
  await allow.click({ trial: true, timeout: 3000 });
  await expect(step.locator('.number')).toBeInViewport({ ratio: 1 });
  await expect(allow).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('voice-setup.png'), animations: 'disabled' });
  await page.keyboard.press('Escape');
  await expect(trigger).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});

test('VOC-046: the voice indicator follows motion changes and keeps long text inside the bar', async ({ page, watch }) => {
  await page.setViewportSize({ width: 620, height: 58 });
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.goto('/voice-bar/index.html');
  await page.waitForFunction(() => typeof Reflect.get(window, 'show') === 'function');
  await expect(page.getByRole('main')).toHaveCount(0);
  const show = (kind: string, text: string) => page.evaluate(line => {
    const display = Reflect.get(window, 'show') as (value: typeof line) => void;
    display(line);
  }, { kind, text, detail: '' });
  await show('live', 'Listening');
  const bar = page.getByRole('main');
  await expect(bar).toHaveAttribute('aria-live', 'polite');
  await expect(bar.getByRole('button', { name: /Stop/ })).toBeVisible();
  const animations = () => bar.evaluate(root => root.getAnimations({ subtree: true }).filter(a => a.playState === 'running').length);
  await expect.poll(animations).toBeGreaterThan(0);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect.poll(animations).toBe(0);
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await expect.poll(animations).toBeGreaterThan(0);
  await show('heard', 'Synthetic words '.repeat(30));
  await expect(bar.getByRole('button', { name: 'Dismiss' })).toBeInViewport({ ratio: 1 });
  await expect.poll(animations).toBe(0);
  expect(await bar.evaluate(root => root.scrollWidth <= root.clientWidth)).toBe(true);
  expect(watch.pageErrors).toEqual([]);
});

test('VOC-046: a failed model and restricted microphone keep activation unavailable', async ({ page, watch }) => {
  await prepareVoice(page, { ...NEW, microphone: 'restricted' }, speech({ state: 'FAILED', reason: 'The speech model is incomplete.' }));
  await openDevice(page, DEVICE_IDS.macMini, 'mac-mini');
  await page.getByRole('button', { name: 'Set up voice on this Mac' }).press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Set up voice on this Mac' });
  await expect(dialog.getByRole('alert')).toHaveText('The speech model is incomplete.');
  await expect(dialog.getByRole('button', { name: 'Download' })).toBeEnabled();
  await expect(dialog.getByRole('button', { name: 'Open System Settings' })).toBeEnabled();
  await expect(dialog.getByRole('button', { name: 'Turn on' })).toBeDisabled();
  await dialog.getByRole('button', { name: 'Close' }).press('Enter');
  await expect(dialog).toBeHidden();
  expect(watch.pageErrors).toEqual([]);
});

test('VOC-046: queued download in Settings announces the wait before voice is available', async ({ page, watch }) => {
  await prepareVoice(page, NEW, speech({ state: 'QUEUED' }));
  await openSettings(page, 'Voice control');
  const voice = section(page, 'Voice control');
  await expect(voice.getByRole('status').filter({ hasText: 'Waiting to download' })).toBeVisible();
  await expect(voice.getByRole('switch', { name: 'Talk from this Mac' })).toBeDisabled();
  await expect(voice.getByRole('button', { name: 'Allow microphone' })).toBeEnabled();
  expect(watch.pageErrors).toEqual([]);
});

test('VOC-046: a microphone interruption is explained on this Mac and a different device has no voice button', async ({ page, watch }) => {
  await prepareVoice(page, { ...ON, microphone: 'denied' }, READY);
  await openDevice(page, DEVICE_IDS.macMini, 'mac-mini');
  const trigger = page.getByRole('button', { name: 'Talk to this Mac' });
  await trigger.click();
  await expect(page.getByRole('dialog').getByRole('status')).toHaveText('The microphone is off for Anima.');
  await openDevice(page, DEVICE_IDS.gpuBox, 'gpu-box');
  await expect(trigger).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Set up voice on this Mac' })).toHaveCount(0);
  expect(watch.pageErrors).toEqual([]);
});
