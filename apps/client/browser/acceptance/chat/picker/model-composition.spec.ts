import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 720 } });

function watchSubmissions(): void {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown>;
  };
  const invoke = shell.invoke.bind(shell);
  Reflect.set(window, 'chatSubmitted', false);
  shell.invoke = (name, args) => {
    if (name === 'model_chat_send') Reflect.set(window, 'chatSubmitted', true);
    return invoke(name, args);
  };
}

for (const theme of ['dark', 'light']) {
  test('DS-10: composing a model search never selects a cloud model or sends the Chat draft in ' + theme, async ({ context, page, watch }, info) => {
    const plainChat = { model: 'local-model', cloud: ['@claude/opus'], prompt: 'Keep this draft local.', reply: 'Unused' };
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const message = form.getByRole('textbox', { name: 'Message' });
    const trigger = form.getByRole('button', { name: /^Model,/ });
    const picker = page.getByRole('dialog', { name: 'Model', exact: true });
    const search = picker.getByRole('combobox', { name: 'Search models' });
    const local = picker.getByRole('option', { name: /local-model/ });
    const opus = picker.getByRole('option', { name: /Claude Opus/ });
    const cloud = page.getByText('Cloud · Anthropic', { exact: true });
    await expect(trigger).toHaveAccessibleName('Model, local-model');
    await page.evaluate(watchSubmissions);
    await message.fill(plainChat.prompt);
    await trigger.press('Enter');
    await expect(search).toBeFocused();
    await search.fill('opus');
    await expect(opus).toBeInViewport();
    const active = await opus.evaluate(row => row.id);
    await expect(search).toHaveAttribute('aria-activedescendant', active);
    for (const key of ['Enter', 'Escape']) {
      await search.dispatchEvent('keydown', { key, isComposing: true });
      await expect(search).toBeFocused();
      await expect(search).toHaveValue('opus');
      await expect(search).toHaveAttribute('aria-activedescendant', active);
    }
    await expect(trigger).toHaveAccessibleName('Model, local-model');
    await expect(cloud).toHaveCount(0);
    await expect(message).toHaveText(plainChat.prompt);
    await page.screenshot({ path: info.outputPath('composing.png'), scale: 'css', animations: 'disabled' });

    await search.fill('');
    await expect(local).toHaveAttribute('aria-selected', 'true');
    const selected = await local.evaluate(row => row.id);
    await expect(search).toHaveAttribute('aria-activedescendant', selected);
    await search.dispatchEvent('keydown', { key: 'ArrowDown', isComposing: true });
    await expect(search).toHaveAttribute('aria-activedescendant', selected);
    await page.keyboard.press('ArrowDown');
    await expect(search).toHaveAttribute('aria-activedescendant', await opus.evaluate(row => row.id));
    await expect(local).toHaveAttribute('aria-selected', 'true');
    await expect(cloud).toHaveCount(0);
    await page.keyboard.press('Enter');
    await expect(picker).toBeHidden();
    await expect(trigger).toHaveAccessibleName(/^Model, Claude Opus/);
    await expect(trigger).toBeFocused();
    await expect(cloud).toBeInViewport({ ratio: 1 });
    await expect(message).toHaveText(plainChat.prompt);
    await page.screenshot({ path: info.outputPath('selected.png'), scale: 'css', animations: 'disabled' });
    expect(await page.evaluate(() => Reflect.get(window, 'chatSubmitted'))).toBe(false);
    expect(watch.pageErrors).toEqual([]);
  });
}
