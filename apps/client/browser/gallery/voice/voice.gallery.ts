import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import type { VoiceStatus } from '../../../src/lib/desktop/voice/shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings, type Mode } from '../shots';
import { DEVICE_IDS, openDevice, openSettings, section } from '../steps';
import { NEW, ON, READY, prepareVoice, speech, type Copy } from './fixture';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/voice/', import.meta.url));
async function prepare(page: Page, mode: Mode, status: VoiceStatus, copy: Copy): Promise<void> {
  await page.context().addInitScript((settings) => {
    for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
  }, storedSettings(mode));
  const hub = await installSyntheticHub(page.context());
  await prepareVoice(page, status, copy);
  await hub.signIn();
}

const PANELS: readonly (readonly [string, VoiceStatus, Copy])[] = [
  ['01-setup-new', NEW, null],
  ['02-setup-downloading', NEW, speech({ state: 'DOWNLOADING', progress: { bytes: 302, totalBytes: 672, bytesPerSecond: 20, secondsLeft: 18 } })],
  ['03-setup-microphone-off', { ...NEW, microphone: 'denied' }, READY],
  ['04-setup-ready', { ...NEW, microphone: 'allowed' }, READY],
  ['05-panel', ON, READY],
];

const BARS = [
  ['06-bar-listening', { kind: 'live', text: 'Listening', detail: '' }],
  ['07-bar-reading', { kind: 'work', text: 'Reading your words', detail: '' }],
  ['08-bar-words', { kind: 'heard', text: 'Press save in the text editor.', detail: 'Anima cannot press controls yet.' }],
  ['09-bar-problem', { kind: 'bad', text: 'The microphone is off for Anima. Allow it in Settings.', detail: '' }],
] as const;

for (const mode of MODES.filter((entry) => !entry.dyslexic && entry.width === 1280)) {
  test.describe(`voice-${mode.folder}`, () => {
    test.setTimeout(20_000);
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    for (const [name, status, copy] of PANELS) {
      test(name, async ({ page }) => {
        await prepare(page, mode, status, copy);
        await openDevice(page, DEVICE_IDS.macMini, 'mac-mini');
        await page.getByRole('button', { name: status.talk ? 'Talk to this Mac' : 'Set up voice on this Mac' }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/${name}.png` });
      });
    }

    test('settings', async ({ page }) => {
      await prepare(page, mode, ON, READY);
      await openSettings(page, 'Voice control');
      await expect(section(page, 'Voice control').getByRole('switch')).toBeChecked();
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/10-settings.png` });
    });

    test('bar', async ({ page }) => {
      await prepare(page, mode, ON, READY);
      await page.setViewportSize({ width: 620, height: 58 });
      await page.goto(`${HUB_ORIGIN}/voice-bar/index.html`);
      for (const [name, line] of BARS) {
        await page.evaluate((next) => { (Reflect.get(window, 'show') as (line: unknown) => void)(next); }, line);
        await expect(page.getByText(line.text)).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/${name}.png` });
      }
    });
  });
}
