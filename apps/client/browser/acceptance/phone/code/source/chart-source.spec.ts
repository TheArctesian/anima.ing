import type { Locator } from '@playwright/test';
import { contrastRatio } from '../../../../../../../design/src/contrast';
import { sampleInk } from '../../../chat/draft/source-paint';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../../synthetic/access';

// TH151 descriptors are desktop-only. Phone transcripts preserve the original source (THR-019).
const valid = JSON.stringify({
  title: 'Editor timings', unit: 'ms', categories: ['Open', 'Search'],
  series: [{ label: 'Before', values: [215, 82] }, { label: 'After', values: [144, 76] }],
  fallback: 'The editor got faster.',
});
const broken = '{"title":"Incomplete chart","fallback":"<button>Send results</button>","series":[';
const text = [valid, broken].map(source => ['```anima-chart-v1', source, '```'].join('\n')).join('\n\n');

async function checkColours(block: Locator, source: string) {
  const samples = await sampleInk(block.locator('.syntax:has(> span)'), 'tokens');
  expect(samples.map(sample => sample.text).join('')).toBe(source);
  expect(new Set(samples.map(sample => sample.foreground.hex)).size).toBeGreaterThan(1);
  for (const { foreground, background, opacity } of samples) {
    expect(opacity).toBe(1);
    expect(background.alpha).toBe(255);
    expect(contrastRatio(foreground.hex, background.hex)).toBeGreaterThanOrEqual(4.5);
  }
}

for (const [userAgent, width, theme] of [[ANDROID, 320, 'dark'], [IPHONE, 390, 'light']] as const) {
  test.describe('Phone chart source at ' + width + 'px', () => {
    test.use({ userAgent, viewport: { width, height: 844 }, hasTouch: true, signedIn: true, reducedMotion: 'reduce' });
    test('valid and broken chart fences stay readable and inert while drafting', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const actions: string[] = [];
      await page.route(HUB_ORIGIN + '/graphql', route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (/mutation\s+MobileRemote/.test(query)) actions.push(query);
        if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(query)) return route.fallback();
        const agentThread = {
          ...THREAD, summary: { ...THREAD.summary, title: 'Editor timings' },
          entries: [{ sequence: '1', content: { change: 'said', event: { kind: 'message', text } } }],
          lastSequence: '1',
        };
        return route.fulfill({ json: { data: { agentThread } } });
      });
      await page.goto('/code?thread=attention');
      const messages = page.getByRole('list', { name: 'Recent messages' });
      const blocks = messages.getByRole('group', { name: 'Code', exact: true });
      await expect(blocks).toHaveCount(2);
      await expectPhoneFrame(page);
      const first = blocks.first();
      const second = blocks.last();
      await expect(first).toHaveAccessibleDescription('Block 1, anima-chart-v1');
      await expect(second).toHaveAccessibleDescription('Block 2, anima-chart-v1');
      await expect(blocks.locator('.syntax')).toHaveCount(2);
      await checkColours(first, valid);
      await checkColours(second, broken);
      expect(await blocks.allTextContents()).toEqual([valid, broken]);
      await expect(messages.locator('button, a, figure, table, summary')).toHaveCount(0);
      const draft = page.getByRole('textbox', { name: 'Follow-up' });
      await draft.tap();
      await draft.fill('Check the timings.');
      await page.evaluate(() => document.fonts.ready);
      await first.tap();
      await first.press('ArrowRight');
      const offset = await first.evaluate(node => node.scrollLeft);
      expect(offset).toBeGreaterThan(0);
      expect(await second.evaluate(node => node.scrollLeft)).toBe(0);
      await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
      await expect(second).toBeFocused();
      await expect(second).toBeInViewport({ ratio: 1 });
      await page.keyboard.press('ArrowRight');
      expect(await second.evaluate(node => node.scrollLeft)).toBeGreaterThan(0);
      expect(await first.evaluate(node => node.scrollLeft)).toBe(offset);
      await page.keyboard.press('ArrowLeft');
      expect(await second.evaluate(node => node.scrollLeft)).toBe(0);
      await page.keyboard.press('Enter');
      await expect(page.getByRole('region', { name: 'Chart inspector' })).toHaveCount(0);
      await expect(draft).toHaveValue('Check the timings.');
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
      await page.screenshot({ path: info.outputPath('chart-source.png'), animations: 'disabled', scale: 'css' });
      expect(actions).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
