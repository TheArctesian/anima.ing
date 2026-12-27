import { expect, test, type Locator } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

const prompt = 'Compare the two reports.';

async function transfer(field: Locator, kind: 'dragenter' | 'dragend' | 'drop' | 'paste', name: string) {
  return field.evaluate((node, { kind, name }) => {
    const data = new DataTransfer();
    data.items.add(new File(['Service report: ' + name], name, { type: 'text/plain' }));
    data.setData('text/plain', 'File manager fallback');
    const options = { bubbles: true, cancelable: true };
    const event = kind === 'paste'
      ? new ClipboardEvent(kind, { ...options, clipboardData: data })
      : new DragEvent(kind, { ...options, dataTransfer: data });
    // Firefox constructs synthetic paste events with an empty clipboard, even with files supplied.
    if (event instanceof ClipboardEvent && !event.clipboardData?.files.length) {
      Object.defineProperty(event, 'clipboardData', { value: data });
    }
    node.dispatchEvent(event);
    return event.defaultPrevented;
  }, { kind, name });
}

for (const theme of ['dark', 'light']) {
  test('DS-10: cancel a drag, drop once and paste without replacing the draft in ' + theme, async ({ page, context }, info) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat: { model: 'local-model', prompt, reply: 'Done.' } });
    await (await installSyntheticHub(context)).signIn();
    await page.route(url => url.protocol === 'blob:' && url.origin === HUB_ORIGIN, route => route.continue());
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto(HUB_ORIGIN + '/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
    const form = page.getByRole('form', { name: 'Chat composer' });
    const field = form.getByRole('textbox', { name: 'Message' });
    const send = form.getByRole('button', { name: 'Send', exact: true });
    const items = form.getByRole('listitem');
    const card = form.locator('.card');
    await field.fill(prompt);
    await expect(send).toBeEnabled();
    const border = () => card.evaluate(node => getComputedStyle(node).borderTopColor);
    const normal = await border();
    expect(await transfer(field, 'dragenter', 'cancelled.txt')).toBe(true);
    await expect.poll(border).not.toBe(normal);
    await page.screenshot({ path: info.outputPath('drag.png'), animations: 'disabled' });
    await transfer(field, 'dragend', 'cancelled.txt');
    await expect.poll(border).toBe(normal);
    await expect(items).toHaveCount(0);
    await transfer(field, 'dragenter', 'first.txt');
    expect(await transfer(field, 'drop', 'first.txt')).toBe(true);
    await expect.poll(border).toBe(normal);
    await expect(items).toHaveCount(1);
    await expect(send).toBeEnabled();
    expect(await transfer(field, 'paste', 'second.txt')).toBe(true);
    await expect(items).toHaveCount(2);
    await expect(send).toBeEnabled();
    await expect(field).toHaveText(prompt);
    await expect(form.getByRole('alert')).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('attached.png'), animations: 'disabled' });
    for (const file of ['first.txt', 'second.txt']) {
      const remove = form.getByRole('button', { name: 'Remove ' + file });
      await expect(remove).toBeInViewport({ ratio: 1 });
      await remove.press('Enter');
    }
    await expect(items).toHaveCount(0);
    await expect(field).toHaveText(prompt);
    await expect(send).toBeEnabled();
  });
}
