import { standInShell } from '../../design/shell';
import { BEARER_TOKEN } from '../../synthetic/access';
import { installSyntheticHub, type SyntheticHub } from '../../synthetic/synthetic-hub';
import { instruction } from '../../synthetic/tunnels';
import { expect, test as base } from '../../test-hub';

const test = base.extend<{ remote: { hub: SyntheticHub; keys: string[] } }>({
  remote: async ({ context }, use) => {
    const keys: string[] = [];
    const hub = await installSyntheticHub(context, { monitors: ['10', '21'], onRemoteKey: frame => keys.push(frame) });
    await hub.signIn();
    await use({ hub, keys });
  },
  hub: async ({ remote }, use) => { await use(remote.hub); },
});

test.use({
  hasTouch: true, reducedMotion: 'reduce', viewport: { width: 320, height: 568 },
  userAgent: 'Mozilla/5.0 (Linux; Android 15) AppleWebKit/537.36 Mobile',
});

test('MOB-021: phone composition keeps preedit local and sends committed keys exactly once', async ({ page, remote, watch }, info) => {
  const { keys } = remote;
  await page.goto('/devices');
  const open = page.getByRole('button', { name: 'VNC to mac-mini' });
  await expect(open).toBeVisible();
  await page.evaluate(standInShell, { origin: new URL(page.url()).origin, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
  await open.tap();
  const field = page.getByRole('textbox', { name: 'Type on remote computer' });
  await field.tap();
  await expect(field).toHaveAttribute('placeholder', 'Typing');
  await field.evaluate((input: HTMLInputElement) => {
    input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
    input.value = 'ni';
    input.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertCompositionText', isComposing: true }));
    for (const key of ['Backspace', 'Enter']) {
      input.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, key, isComposing: true }));
    }
  });
  await expect(field).toHaveValue('ni');
  await expect(page.locator('.typing svg')).toBeHidden();
  await page.screenshot({ path: info.outputPath('preedit.png'), scale: 'css', animations: 'disabled' });
  expect(keys).toEqual([]);
  const blocked = await field.evaluate((input: HTMLInputElement) => {
    const refused = ['insertFromPaste', 'insertFromDrop'].map(inputType =>
      !input.dispatchEvent(new InputEvent('beforeinput', { bubbles: true, cancelable: true, inputType, isComposing: true })),
    );
    input.value = '你😀';
    input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true, data: input.value }));
    input.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertFromComposition', data: input.value }));
    return refused;
  });
  expect(blocked).toEqual([true, true]);
  await expect(field).toHaveValue('');
  await expect(page.locator('.typing svg')).toBeVisible();
  await field.press('Enter');
  await field.press('Backspace');
  const expected = [0x01004f60, 0x0101f600, 0xff0d, 0xff08].flatMap(code => [instruction('key', code, 1), instruction('key', code, 0)]);
  await expect.poll(() => keys).toEqual(expected);
  await field.blur();
  await expect(field).toHaveAttribute('placeholder', 'Type');
  expect(keys).toEqual(expected);
  expect(watch.pageErrors).toEqual([]);
});
