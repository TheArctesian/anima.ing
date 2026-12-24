import { expect, test, type Locator } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installDesktopShell } from '../threads/desktop-shell';
import { ON_TITLE } from '../code-shell/draft';
import { EVERY_STATE, IDS } from '../threads/scenario';

const TITLE = /Why does the gates run stop at limits/;
const FIRST_VISIBLE = 'First retained prompt';
const EARLIER = 'Previously retained prompt';
const NOT_SHOWN = /earlier entries are not shown/;
/** Enough turns that the end is more than one screen from the start, so nothing loads before the reader scrolls. */
const RETAINED_TURNS = 40;

function turn(seq: number, text: string) {
  const base = { thread: IDS.talked };
  return [
    { ...base, seq, change: 'prompt', source: 'person', text },
    { ...base, seq: seq + 1, change: 'said', event: { kind: 'message', text: 'A reply from this fixture.', parent: null } },
    { ...base, seq: seq + 2, change: 'said', event: { kind: 'turn_ended', outcome: 'completed' } },
  ];
}

function historyFixture() {
  const newerPage = turn(98, EARLIER);
  const olderPage = [...turn(91, 'An entry before the live observation window'), ...turn(95, 'The oldest discarded turn')];
  const discarded = [...turn(95, 'The oldest discarded turn'), ...newerPage];
  const retained = Array.from({ length: RETAINED_TURNS }, (_, index) => turn(101 + index * 3, index === 0 ? FIRST_VISIBLE : `Retained turn ${String(index)}`)).flat();
  const fill = Array.from({ length: 2000 - retained.length }, (_, index) => ({
    thread: IDS.talked, seq: 300 + index, change: 'said', event: { kind: 'notice', text: 'Synthetic retained runner update' },
  }));
  const other = EVERY_STATE.updates.filter((update) => update['thread'] !== IDS.talked);
  return { scenario: { ...EVERY_STATE, updates: [...other, ...discarded, ...retained, ...fill] }, newerPage, olderPage };
}

/** Goes to `top` in the conversation, as a reader who scrolls up. */
async function scrollTo(conversation: Locator, top: number): Promise<void> {
  await conversation.evaluate((node, at) => { node.scrollTop = at; }, top);
}

test.setTimeout(25_000);
test.use({ viewport: { width: 1280, height: 900 } });
test.skip(process.env['GALLERY_CODE_HISTORY'] !== '1', 'Run the local Code history check only when requested.');

test('earlier runner pages preserve the visible turn and leave with their selected chat', async ({ page, context }) => {
  const { scenario, newerPage, olderPage } = historyFixture();
  await installDesktopShell(context, scenario);
  await context.addInitScript(() => {
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
  });
  await (await installSyntheticHub(context)).signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await expect(page.getByRole('button', { name: TITLE }).first()).toBeVisible();

  await page.evaluate(({ newerPage, olderPage, thread }) => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: { call: string; thread: string; before: number } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action?.call !== 'earlier') return invoke(command, args);
      if (action.thread === thread && action.before === 101) return Promise.resolve({ outcome: 'earlier', updates: newerPage });
      if (action.thread === thread && action.before === 98) return Promise.resolve({ outcome: 'earlier', updates: olderPage });
      if (action.thread === thread && action.before === 91) {
        return new Promise((done) => window.addEventListener('resolve-earlier', () => {
          done({ outcome: 'earlier', updates: [{ thread, seq: 1, change: 'prompt', source: 'person', text: 'The old response' }] });
        }, { once: true }));
      }
      throw new Error('Unexpected earlier cursor');
    };
  }, { newerPage, olderPage, thread: IDS.talked });

  await page.getByRole('button', { name: TITLE }).first().click(ON_TITLE);
  const conversation = page.getByRole('region', { name: 'Conversation' });
  const retainedPrompt = conversation.getByText(FIRST_VISIBLE, { exact: true });
  await expect(retainedPrompt).toBeAttached();
  await page.waitForTimeout(400);
  await expect(conversation.getByText(EARLIER)).toHaveCount(0);
  await expect(conversation.getByRole('button', { name: /earlier/i })).toHaveCount(0);
  await expect(conversation.getByText(NOT_SHOWN)).toHaveCount(0);

  const anchor = await conversation.getByText('Retained turn 3', { exact: true }).elementHandle();
  if (anchor === null) throw new Error('Missing retained prompt');
  await scrollTo(conversation, 250);
  const oldTop = await anchor.evaluate((node) => node.getBoundingClientRect().top);
  await expect(conversation.getByText(EARLIER)).toBeAttached();
  await expect(conversation.getByText('The oldest discarded turn')).toBeAttached();
  await expect(conversation.getByText('An entry before the live observation window')).toBeAttached();
  await expect.poll(async () => Math.abs(await anchor.evaluate((node) => node.getBoundingClientRect().top) - oldTop)).toBeLessThan(2);
  expect(await anchor.evaluate((node) => node.isConnected)).toBe(true);

  await scrollTo(conversation, 0);
  await expect(conversation.getByRole('status', { name: 'Loading earlier turns' })).toBeInViewport();
  await page.screenshot({ path: test.info().outputPath('earlier-turns.png') });
  await page.getByRole('button', { name: /Group the accounts on Agent usage/ }).first().click();
  await page.evaluate(() => { window.dispatchEvent(new Event('resolve-earlier')); });
  await expect(conversation.getByText(/I will read the page first/)).toBeAttached();
  await expect(conversation.getByText('The old response')).toHaveCount(0);
  await expect(conversation.getByText(EARLIER)).toHaveCount(0);
});

for (const provider of [
  { key: 'codex', name: 'Codex', format: 'codex_retained' },
  { key: 'claude_code', name: 'Claude Code', format: 'claude_retained' },
]) {
  test(`the exact local ${provider.name} file opens separately after runner history ends`, async ({ page, context }) => {
    const session = '019058ad-3521-78d3-bdeb-5e21ff5bdfff';
    const { scenario } = historyFixture();
    const running = scenario.running.map((row) => row['id'] === IDS.talked ? { ...row, program: provider.key, session } : row);
    await installDesktopShell(context, { ...scenario, running });
    await context.addInitScript(() => {
      Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    });
    await (await installSyntheticHub(context)).signIn();
    await page.goto(`${HUB_ORIGIN}/code`);
    await expect(page.getByRole('button', { name: TITLE }).first()).toBeVisible();

    await page.evaluate(({ session, key, format }) => {
      const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
        invoke: (command: string, args?: { action?: { call: string }; id?: string; retained?: boolean; retainedProvider?: string }) => Promise<unknown>;
      };
      const invoke = shell.invoke;
      shell.invoke = (command, args) => {
        if (command === 'agent_runner_call' && args?.action?.call === 'earlier') {
          return Promise.resolve({ outcome: 'earlier', updates: [] });
        }
        if (command !== 'agent_thread_read' || args?.retained !== true) return invoke(command, args);
        if (args.id !== session || args.retainedProvider !== key) {
          throw new Error('The local request did not use the exact provider and session ID');
        }
        return Promise.resolve({
          format, session, limited: true,
          turns: [{
            sourceTurn: 'verified-file-turn',
            entries: [{ kind: 'prompt', text: 'Only in the local file' }, { kind: 'turn_end', stopped: false }],
          }],
        });
      };
    }, { session, ...provider });

    await page.getByRole('button', { name: TITLE }).first().click(ON_TITLE);
    const conversation = page.getByRole('region', { name: 'Conversation' });
    await expect(conversation.getByText(FIRST_VISIBLE, { exact: true })).toBeAttached();
    await scrollTo(conversation, 0);
    await conversation.getByText(`View local ${provider.name} session file`, { exact: true }).click();
    const separate = conversation.locator('details').filter({ hasText: 'This view is separate from the live conversation.' });
    await expect(separate.getByText('Only in the local file')).toBeInViewport();
    await expect(conversation.locator('[data-turn-key]').getByText('Only in the local file')).toHaveCount(0);
    await expect(conversation.getByText('6 earlier entries are not shown.')).toBeAttached();
    await page.screenshot({ path: test.info().outputPath(`retained-${provider.key}.png`) });
  });
}
