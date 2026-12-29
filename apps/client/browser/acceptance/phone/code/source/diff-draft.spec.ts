import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../../synthetic/access';

function patch(key: string, oldValue: string, newValue: string) {
  const prefix = 'checkout.delivery.preferences.businessDays.' + key + ' = ';
  return ['~~~diff', '@@ -1 +1 @@', '-' + prefix + oldValue, '+' + prefix + newValue, '~~~'].join('\n');
}

const text = [
  'Standard', patch('standardShippingDays', '7', '5'),
  'Express', patch('expressShippingDays', '3', '2'),
].join('\n\n');
const thread = {
  ...THREAD, summary: { ...THREAD.summary, title: 'Delivery times' },
  entries: [{ sequence: '1', content: { change: 'said', event: { kind: 'message', text } } }],
  lastSequence: '1',
};

for (const [width, theme, userAgent] of [[320, 'dark', IPHONE], [390, 'light', ANDROID]] as const) {
  test.describe('Phone Code patch review at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent });
    test('Keep both diff positions when correcting a follow-up by keyboard', async ({ page, context, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      let sends = 0;
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (query.includes('MobileRemotePrompt')) {
          sends++;
          return route.abort();
        }
        if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(query)) return route.fallback();
        return route.fulfill({ json: { data: { agentThread: thread } } });
      });
      await page.goto('/code?thread=attention');
      const blocks = page.getByRole('list', { name: 'Recent messages' }).getByRole('group', { name: 'Code', exact: true });
      await expect(blocks).toHaveCount(2);
      await expect(blocks.first()).toHaveAccessibleDescription('Block 1, diff');
      await expect(blocks.last()).toHaveAccessibleDescription('Block 2, diff');
      await expect(blocks.locator('.sign')).toHaveText(['-', '+', '-', '+']);
      await page.evaluate(() => document.fonts.ready);
      const offsets = () => blocks.evaluateAll(nodes => nodes.map(node => node.scrollLeft));
      await blocks.first().press('ArrowRight');
      const [first, second] = await offsets();
      expect(first).toBeGreaterThan(0);
      expect(second).toBe(0);
      await blocks.last().press('ArrowRight');
      await page.keyboard.press('ArrowRight');
      const panned = await offsets();
      expect(panned[0]).toBe(first);
      expect(panned[1]).toBeGreaterThan(first ?? 0);
      await page.screenshot({ path: info.outputPath('compare.png'), scale: 'css' });

      const draft = page.getByRole('textbox', { name: 'Follow-up' });
      await draft.tap();
      await expect(draft).toBeFocused();
      await page.keyboard.insertText('Keep change 1');
      await page.keyboard.press('Shift+ArrowLeft');
      await page.keyboard.insertText('2');
      await expect(draft).toHaveValue('Keep change 2');
      await expect(draft).toBeFocused();
      await expect(draft).toBeInViewport({ ratio: 1 });
      expect(await offsets()).toEqual(panned);
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('corrected.png'), scale: 'css' });
      expect(sends).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
