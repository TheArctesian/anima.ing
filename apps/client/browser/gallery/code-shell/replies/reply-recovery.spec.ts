import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { installDesktopShell } from '../../threads/desktop-shell';
import { CHILD, PARENT } from '../reply-workspace';
import { scenario, select, connectFixture } from './reply-fixture';

test('Side Chat can retry a rejected quote after making room in the parent draft', async ({ page, context }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await installDesktopShell(context, scenario(true));
  await context.addInitScript(() => Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined }));
  await (await installSyntheticHub(context)).signIn();
  await page.route(new RegExp(`^blob:${HUB_ORIGIN}/`), (route) => route.continue());
  await page.goto(`${HUB_ORIGIN}/code`);
  await select(page, /Source comparison/);
  await connectFixture(page, PARENT, true);

  const main = page.locator('.canvas').first();
  const parentDraft = main.getByRole('textbox', { name: /^Message/ });
  await parentDraft.fill('Unsent parent draft');
  await expect(main.getByText('Parent is still streaming.')).toBeVisible();
  await main.getByRole('button', { name: 'Side Chat from this turn', exact: true }).press('Enter');
  const child = page.getByRole('region', { name: 'Side Chat pane' });
  const childDraft = child.getByRole('textbox', { name: /^Message/ });
  await childDraft.fill('Keep my question');
  const sideReply = 'The fast path merits a focused regression test.';
  await page.evaluate(({ thread, text }) => {
    const receive = (seq: number, update: Record<string, unknown>): void => {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread, seq, ...update } }));
    };
    receive(201, { change: 'prompt', source: 'person', text: 'Check the fast path.' });
    receive(202, { change: 'said', event: { kind: 'message', text, parent: null } });
    receive(203, { change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'fixture-child-turn' } });
  }, { thread: CHILD, text: sideReply });
  const opener = child.getByRole('button', { name: 'Add reply to parent draft', exact: true });
  const preview = child.getByRole('region', { name: 'Reply preview' });
  const confirm = preview.getByRole('button', { name: 'Add to parent draft' });
  const cards = main.getByRole('list', { name: 'Draft context' });
  const remove = cards.getByRole('button', { name: /Remove Quoted reply/ });
  for (let count = 1; count <= 8; count++) {
    await opener.press('Enter');
    await expect(preview.getByRole('heading')).toBeFocused();
    await confirm.press('Enter');
    await expect(remove).toHaveCount(count);
  }
  await opener.press('Enter');
  await confirm.press('Enter');
  await expect(preview.getByRole('alert')).toContainText('could not accept');
  await expect(preview.locator('pre')).toHaveText(sideReply);
  await expect(remove).toHaveCount(8);
  await page.screenshot({ path: test.info().outputPath('rejected.png') });
  await remove.first().press('Enter');
  await expect(remove).toHaveCount(7);
  await confirm.press('Enter');
  await expect(opener).toBeFocused();
  await expect(remove).toHaveCount(8);
  await expect(parentDraft).toHaveText('Unsent parent draft');
  await expect(childDraft).toHaveText('Keep my question');
  await expect(page.getByText('This excerpt does not fit in the draft.')).toHaveCount(0);
  await expect(page.getByText('The thread runner could not load earlier turns.')).toHaveCount(0);
  await page.screenshot({ path: test.info().outputPath('recovered.png') });
});
