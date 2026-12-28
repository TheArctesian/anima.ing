import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const [width, theme] of [[390, 'light'], [1280, 'dark']] as const) {
  test('Chat preserves syntax, diff colors and copied source with fence titles at ' + String(width), async ({ context, page, watch }, info) => {
    const prompt = 'Show the greeting and the patch.';
    const source = 'const text = "Welcome back";';
    const patch = ['--- a/title.ts', '+++ b/title.ts', '@@ -1 +1 @@', '-const text = "Hi";', '+' + source].join('\n');
    const reply = ['```ts title="title.ts"', source, '```', '~~~diff title="title.ts" {1,2}', patch, '~~~'].join('\n');
    await page.setViewportSize({ width, height: 850 });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'local-model', prompt, reply } });
    await page.addInitScript(value => {
      localStorage.setItem('anima.theme', value);
      Object.defineProperty(navigator, 'clipboard', { value: {
        writeText: (text: string) => { sessionStorage.setItem('copied-code', text); return Promise.resolve(); },
      } });
    }, theme);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const editor = page.getByRole('textbox', { name: 'Message' });
    await editor.fill(prompt);
    await editor.press('Enter');
    const blocks = page.getByRole('article').locator('pre code');
    await expect(blocks).toHaveCount(2);
    await expect(blocks.first().locator('.syntax')).toBeVisible();
    expect(await blocks.allTextContents()).toEqual([source, patch]);
    const diff = blocks.last();
    expect(await diff.locator('.file').allTextContents()).toEqual(['--- a/title.ts', '+++ b/title.ts']);
    for (const [kind, main, other] of [['removed', 0, 1], ['added', 1, 0]] as const) {
      const rgb = await diff.locator('.' + kind).evaluate(line => getComputedStyle(line).color.match(/\d+/gu)?.map(Number));
      expect(rgb?.[main]).toBeGreaterThan(rgb?.[other] ?? 255);
    }
    const actions = page.getByRole('group', { name: 'Code block actions' }).last();
    const wrap = actions.getByRole('button', { name: 'Wrap lines' });
    await wrap.press('Enter');
    await expect(wrap).toHaveAttribute('aria-pressed', 'true');
    await actions.getByRole('button', { name: 'Copy code' }).click();
    await expect.poll(() => page.evaluate(() => sessionStorage.getItem('copied-code'))).toBe(patch);
    await page.evaluate(() => document.fonts.ready);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    await page.screenshot({ path: info.outputPath('fenced.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}
