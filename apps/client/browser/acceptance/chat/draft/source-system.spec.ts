import { contrastRatio } from '../../../../../../design/src/contrast';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { holdReply, sampleInk } from './source-paint';

const source = '// Keep the greeting\nfunction greet(name: string) {\n  return "Hello " + name;\n}';
const patch = '--- a/greet.ts\n+++ b/greet.ts\n@@ -1 +1 @@\n-  Hello\n+  Welcome';
const reply = ['~~~ts', source, '~~~', '', '~~~diff', patch, '~~~'].join('\n');
test.use({ signedIn: true, reducedMotion: 'reduce', colorScheme: 'dark', viewport: { width: 960, height: 850 } });

for (const palette of ['graphite', 'nord']) {
  test('Chat updates open source and diff contrast with the system in ' + palette, async ({ context, page, watch }, info) => {
    const prompt = 'Show the greeting and its patch.';
    const model = 'local-model';
    await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model, prompt, reply } });
    await page.addInitScript(value => {
      localStorage.setItem('anima.theme', 'system');
      localStorage.setItem('anima.palette', value);
    }, palette);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const editor = page.getByRole('textbox', { name: 'Message' });
    await editor.fill(prompt);
    await page.evaluate(holdReply, reply);
    await editor.press('Enter');
    const answer = page.getByRole('article', { name: 'Reply from ' + model });
    await expect(answer.locator('.patch')).toBeVisible();
    await page.evaluate(() => (Reflect.get(window, 'finishReply') as () => void)());
    const copies = answer.getByRole('button', { name: 'Copy code', exact: true });
    await expect(copies).toHaveCount(2);
    await expect(answer.locator('.syntax')).toBeVisible();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'system');
    await expect(page.locator('html')).toHaveAttribute('data-palette', palette);
    await page.evaluate(() => document.fonts.ready);
    const nodes = answer.locator('.syntax > span, .patch > span');
    const original = await sampleInk(nodes);
    for (const [step, scheme] of (['dark', 'light', 'dark'] as const).entries()) {
      await page.emulateMedia({ colorScheme: scheme });
      await expect.poll(async () => (await sampleInk(nodes))[0]?.ink === original[0]?.ink).toBe(scheme === 'dark');
      const samples = await sampleInk(nodes);
      expect(samples.map(row => row.kind).filter(Boolean)).toEqual(['file', 'file', 'hunk', 'removed', 'added']);
      expect(new Set(samples.filter(row => !row.kind).map(row => row.ink)).size).toBeGreaterThanOrEqual(3);
      const ratios = samples.map(({ foreground, background, kind }) => ({
        kind: kind ?? 'syntax', ratio: contrastRatio(foreground.hex, background.hex),
      }));
      await info.attach(scheme + '-contrast', { body: JSON.stringify(ratios), contentType: 'application/json' });
      for (const row of samples) {
        expect(row.opacity).toBe(1);
        expect(row.background.alpha).toBe(255);
        const ink = row.foreground.hex;
        const red = parseInt(ink.slice(1, 3), 16), green = parseInt(ink.slice(3, 5), 16);
        if (row.kind === 'removed') expect(red).toBeGreaterThan(green);
        if (row.kind === 'added') expect(green).toBeGreaterThan(red);
        expect.soft(contrastRatio(ink, row.background.hex), scheme + ' ' + String(row.text)).toBeGreaterThanOrEqual(4.5);
      }
      expect(await answer.locator('pre code').allTextContents()).toEqual([source, patch]);
      await answer.screenshot({ path: info.outputPath(String(step) + '-' + scheme + '.png'), scale: 'css', animations: 'disabled' });
    }
    await copies.first().press('Enter');
    await copies.last().press('Enter');
    expect(await page.evaluate(() => Reflect.get(window, 'snippetCopies'))).toEqual([source, patch]);
    expect(watch.pageErrors).toEqual([]);
  });
}
