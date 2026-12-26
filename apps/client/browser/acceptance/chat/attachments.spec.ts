import { expect, test, type FileChooser, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const name = 'weekly-service-availability-and-maintenance-summary-for-all-production-sites.txt';
const draft = 'Summarise these notes.';
const notes = { name, mimeType: 'text/plain', buffer: Buffer.from('All sites are up.') };
const empty = { name: 'empty.txt', mimeType: 'text/plain', buffer: Buffer.alloc(0) };
const image = {
  name: 'site.png', mimeType: 'image/png',
  buffer: Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=', 'base64'),
};

async function activate(button: Locator, touch: boolean): Promise<void> {
  if (touch) {
    const box = await button.boundingBox();
    expect(box?.width).toBeGreaterThanOrEqual(44);
    expect(box?.height).toBeGreaterThanOrEqual(44);
    await button.tap();
  } else {
    await button.focus();
    await expect(button).toBeFocused();
    await button.press('Enter');
  }
}

// Keep chooser interception active across both picks, even when the second tap follows dismissal immediately.
function attachmentPicker(page: Page, touch: boolean): (files: typeof notes[]) => Promise<void> {
  let receive: (picker: FileChooser) => void;
  page.on('filechooser', picker => receive(picker));
  return async files => {
    const next = new Promise<FileChooser>(resolve => { receive = resolve; });
    await activate(page.getByRole('button', { name: 'Attach files', exact: true }), touch);
    await (await next).setFiles(files);
  };
}

for (const touch of [false, true]) {
  const viewport = touch ? { width: 390, height: 844 } : { width: 1280, height: 800 };
  test.describe(`DS-10: Chat attachments at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`keep valid notes while recovering from empty and incompatible files in ${theme}`, async ({ page, context }, info) => {
        await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'local-model', prompt: draft, reply: 'Done.' } });
        await (await installSyntheticHub(context)).signIn();
        // WebKit workers read local file handles through browser-owned blob URLs.
        await page.route(url => url.protocol === 'blob:' && url.origin === HUB_ORIGIN, route => route.continue());
        await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await page.goto(`${HUB_ORIGIN}/code`);
        await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
        const composer = page.getByRole('form', { name: 'Chat composer' });
        await expect(composer.getByRole('button', { name: 'Model, local-model' })).toBeVisible();
        const message = composer.getByRole('textbox', { name: 'Message' });
        const send = composer.getByRole('button', { name: 'Send', exact: true });
        const alert = composer.getByRole('alert');
        const remove = composer.getByRole('button', { name: 'Remove ' + name });
        await message.fill(draft);
        await expect(send).toBeEnabled();
        const attach = attachmentPicker(page, touch);
        await attach([notes, empty]);
        await expect(alert).toHaveText('empty.txt — The file is empty.');
        await expect(send).toBeDisabled();
        await expect(remove).toBeInViewport({ ratio: 1 });
        await expect(composer.getByRole('listitem')).toBeInViewport({ ratio: 1 });
        await expect(composer.getByTitle(name)).toHaveCSS('text-overflow', 'ellipsis');
        await page.screenshot({ path: info.outputPath('empty.png'), animations: 'disabled' });
        await expect(alert).toBeInViewport({ ratio: 1 });
        await activate(composer.getByRole('button', { name: 'Dismiss file error' }), touch);
        await expect(alert).toHaveCount(0);
        await expect(send).toBeEnabled();
        await attach([image]);
        await expect(alert).toHaveText('Choose a model with vision or remove the images.');
        await expect(send).toBeDisabled();
        await page.screenshot({ path: info.outputPath('vision.png'), animations: 'disabled' });
        await expect(alert).toBeInViewport({ ratio: 1 });
        await activate(composer.getByRole('button', { name: 'Remove site.png' }), touch);
        await expect(alert).toHaveCount(0);
        await expect(remove).toBeInViewport({ ratio: 1 });
        await activate(remove, touch);
        await expect(remove).toHaveCount(0);
        await expect(message).toHaveText(draft);
        await expect(send).toBeEnabled();
      });
    }
  });
}
