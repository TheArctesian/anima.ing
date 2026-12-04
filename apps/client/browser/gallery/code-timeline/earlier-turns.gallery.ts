import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE, IDS } from '../threads/scenario';

const TITLE = /Why does the gates run stop at limits/;
const FIRST_VISIBLE = 'First retained prompt';
const EARLIER = 'Previously retained prompt';
const CALL_BUTTON = 'Load earlier turns';

function turn(seq: number, text: string) {
  const base = { thread: IDS.talked };
  return [
    { ...base, seq, change: 'prompt', source: 'person', text },
    { ...base, seq: seq + 1, change: 'said', event: { kind: 'message', text: 'A reply from this fixture.', parent: null } },
    { ...base, seq: seq + 2, change: 'said', event: { kind: 'turn_ended', outcome: 'completed' } },
  ];
}

test.setTimeout(25_000);
test.use({ viewport: { width: 1280, height: 900 } });
test.skip(process.env['GALLERY_CODE_HISTORY'] !== '1', 'Run the local Code history check only when requested.');

test('earlier runner pages preserve the visible turn and leave with their selected chat', async ({ page, context }) => {
  const older = [...turn(91, 'One earlier turn'), ...turn(94, EARLIER) ];
  const retained = Array.from({ length: 12 }, (_, index) => turn(101 + index * 3, index === 0 ? FIRST_VISIBLE : `Retained turn ${String(index)}`)).flat();
  await installDesktopShell(context, { ...EVERY_STATE, updates: [...EVERY_STATE.updates.filter((update) => update['thread'] !== IDS.talked), ...retained] });
  await context.addInitScript(() => {
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
  });
  await (await installSyntheticHub(context)).signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('button', { name: TITLE }).first().click();
  const conversation = page.getByRole('region', { name: 'Conversation' });
  const retainedPrompt = conversation.getByText(FIRST_VISIBLE, { exact: true });
  await expect(retainedPrompt).toBeAttached();

  await page.evaluate(({ older, thread }) => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: { call: string; thread: string; before: number } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action?.call !== 'earlier') return invoke(command, args);
      if (action.thread === thread && action.before === 101) return Promise.resolve({ outcome: 'earlier', updates: older });
      if (action.thread === thread && action.before === 91) {
        return new Promise((done) => window.addEventListener('resolve-earlier', () => {
          done({ outcome: 'earlier', updates: [{ thread, seq: 1, change: 'prompt', source: 'person', text: 'The old response' }] });
        }, { once: true }));
      }
      throw new Error('Unexpected earlier cursor');
    };
  }, { older, thread: IDS.talked });

  const load = conversation.getByRole('button', { name: CALL_BUTTON, exact: true });
  await load.scrollIntoViewIfNeeded();
  await page.screenshot({ path: test.info().outputPath('earlier-turns.png') });
  const anchor = await retainedPrompt.elementHandle();
  if (anchor === null) throw new Error('Missing retained prompt');
  const oldTop = await anchor.evaluate((node) => node.getBoundingClientRect().top);
  await load.click();
  await expect(conversation.getByText(EARLIER)).toBeAttached();
  await expect.poll(async () => Math.abs(await anchor.evaluate((node) => node.getBoundingClientRect().top) - oldTop)).toBeLessThan(2);
  expect(await anchor.evaluate((node) => node.isConnected)).toBe(true);

  await load.click();
  await expect(conversation.getByRole('button', { name: 'Loading earlier turns…' })).toBeDisabled();
  await page.getByRole('button', { name: /Group the accounts on Agent usage/ }).first().click();
  await page.evaluate(() => { window.dispatchEvent(new Event('resolve-earlier')); });
  await expect(conversation.getByText(/I will read the page first/)).toBeAttached();
  await expect(conversation.getByText('The old response')).toHaveCount(0);
  await expect(conversation.getByText(EARLIER)).toHaveCount(0);
});
