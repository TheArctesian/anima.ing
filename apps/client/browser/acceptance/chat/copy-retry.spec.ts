import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

const plainChat = { model: 'local-model', prompt: 'Check the build.', reply: 'Build **passed**.' };

function deniedFirstCopy() {
  const attempts: string[] = [];
  Reflect.set(window, 'copyAttempts', attempts);
  Object.defineProperty(navigator, 'clipboard', {
    configurable: true,
    value: {
      writeText(text: string) {
        attempts.push(text);
        if (attempts.length > 1) return Promise.resolve();
        return new Promise<void>((_, reject) => {
          Reflect.set(window, 'denyCopy', () => reject(new DOMException('Denied', 'NotAllowedError')));
        });
      },
    },
  });
}

for (const [width, theme] of [[320, 'dark'], [390, 'light']] as const) {
  test('DS-10: retry a denied Chat reply copy without overlapping writes in ' + theme, async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: 844 });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.evaluate(deniedFirstCopy);
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const draft = form.getByRole('textbox', { name: 'Message' });
    await expect(form.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
    await draft.fill(plainChat.prompt);
    await form.getByRole('button', { name: 'Send', exact: true }).tap();
    const answer = page.getByRole('article', { name: 'Reply from local-model' });
    const copy = answer.getByRole('button', { name: 'Copy reply' });
    await expect(copy).toBeVisible();
    await draft.fill('Next question');
    await copy.scrollIntoViewIfNeeded();
    const box = await copy.boundingBox();
    if (!box) throw new Error('The copy action has no touch target.');
    const attempts = () => page.evaluate(() => Reflect.get(window, 'copyAttempts') as string[]);
    await copy.tap();
    await page.touchscreen.tap(box.x + box.width / 2, box.y + box.height / 2);
    expect(await attempts()).toEqual([plainChat.reply]);
    await expect(copy).toHaveAttribute('aria-disabled', 'true');
    await page.evaluate(() => (Reflect.get(window, 'denyCopy') as () => void)());
    const retry = answer.getByRole('button', { name: 'Could not copy' });
    const notice = answer.getByRole('status');
    await expect(notice).toHaveText('Could not copy');
    await expect(notice).toBeInViewport({ ratio: 1 });
    expect(await notice.evaluate(node => node.clientWidth > 1 && node.scrollWidth <= node.clientWidth)).toBe(true);
    await expect(retry).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('denied.png'), scale: 'css', animations: 'disabled' });
    await retry.tap();
    await expect(answer.getByRole('button', { name: 'Copied' })).toBeInViewport({ ratio: 1 });
    await expect(notice).toHaveText('Copied');
    expect(await attempts()).toEqual([plainChat.reply, plainChat.reply]);
    await expect(draft).toHaveText('Next question');
    expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(44);
    expect(watch.pageErrors).toEqual([]);
  });
}
