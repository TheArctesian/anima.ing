import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../synthetic/access';

const prompt = 'How do I preview the website?';
const reply = ['1. Install dependencies.', '~~~sh', 'bun install', '~~~', '2. Start the preview.', '3. Check the homepage.', '', '4. Stop the server.', '- Keep the terminal open until step 4.'].join('\n');

for (const phone of [true, false]) {
  test.describe(phone ? 'Phone Code' : 'Chat', () => {
    test.use({ signedIn: true, reducedMotion: 'reduce', ...(phone ? { userAgent: IPHONE, hasTouch: true } : {}) });
    test('continue numbered steps after a shell command and a paragraph break', async ({ page, context, watch }, info) => {
      await page.setViewportSize({ width: phone ? 390 : 1280, height: 844 });
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'light' : 'dark');
      await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'local-model', prompt, reply } });
      if (phone) {
        await installCodeAnswers(context);
        const thread = {
          ...THREAD, summary: { ...THREAD.summary, title: 'Preview the website' },
          entries: [
            { sequence: '1', content: { change: 'prompt', text: prompt } },
            { sequence: '2', content: { change: 'said', event: { kind: 'message', text: reply } } },
          ], lastSequence: '2',
        };
        await page.route(HUB_ORIGIN + '/graphql', async route => {
          if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(route.request().postData() ?? '')) return route.fallback();
          await route.fulfill({ json: { data: { agentThread: thread } } });
        });
        await page.goto('/code?thread=attention');
        await expectPhoneFrame(page);
      } else {
        await page.goto('/code');
        await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
        const editor = page.getByRole('textbox', { name: 'Message' });
        await editor.fill(prompt);
        await editor.press('Enter');
      }
      const messages = phone ? page.getByRole('list', { name: 'Recent messages' }) : page.getByRole('article');
      await expect(messages.locator('pre code')).toHaveText('bun install');
      const lists = messages.locator('ol');
      await expect(lists).toHaveCount(3);
      expect(await lists.evaluateAll(nodes => nodes.map(node => [node instanceof HTMLOListElement ? node.start : null, node.children.length]))).toEqual([[1, 1], [2, 2], [4, 1]]);
      const bullets = messages.locator('ul').filter({ hasText: 'Keep the terminal' });
      await expect(bullets).toBeVisible();
      await expect(bullets).not.toHaveAttribute('start');
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: info.outputPath('steps.png'), scale: 'css', animations: 'disabled' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
