import { expect, test, type BrowserContext, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const thread = '0190f000-0000-7000-8000-000000000074';
const request = 'release-questions';
const title = 'Prepare notes';
const questions = [
  { key: 'audience', text: 'Who will read the notes?', choices: ['Developers', 'Everyone'], many: false },
  { key: 'include', text: 'Which sections should I include?', choices: ['Features', 'Fixes', 'Migration'], many: true },
];

async function install(context: BrowserContext): Promise<void> {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ id: thread, title, program: 'codex', folder: '/work/release',
      state: 'needs_you', mode: 'ask', started: '@-1', open: [request] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: 'Prepare the release notes.', source: 'person' },
      { thread, seq: 2, change: 'asked', request, detail: {
        id: 'r-2', kind: 'question', tool: 'Questions', subject: 'Release notes', diff: null, session_rules: [], questions,
      } },
    ],
  });
  await (await installSyntheticHub(context)).signIn();
}

async function open(page: Page, touch: boolean): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  if (touch) await page.getByRole('button', { name: /Toggle the thread list/ }).tap();
  const row = page.getByRole('button', { name: /^Codex Pinned\. Prepare notes/ });
  if (touch) {
    await row.tap();
    await expect(row).not.toBeInViewport();
  } else await row.press('Enter');
  // The first answer is refused. The second is accepted but waits for the runner to close the card.
  await page.evaluate(() => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
    const invoke = shell.invoke;
    const answers: unknown[] = [];
    Reflect.set(window, 'questionAnswers', answers);
    shell.invoke = (name, args) => {
      const action = args?.['action'] as { call?: string } | undefined;
      if (name !== 'agent_runner_call' || action?.call !== 'answer') return invoke(name, args);
      answers.push(action);
      return Promise.resolve(answers.length === 1 ? { outcome: 'refused', why: { refusal: 'program_does_not_answer' } } : { outcome: 'ok' });
    };
  });
}

async function choose(input: Locator, touch: boolean): Promise<void> {
  if (touch) {
    const label = input.locator('..');
    expect((await label.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    await label.tap();
  } else await input.press('Space');
  await expect(input).toBeChecked();
}

async function select(card: Locator, touch: boolean): Promise<void> {
  const send = card.getByRole('button', { name: 'Send the answers' });
  const first = card.getByRole('radio', { name: 'Developers' });
  const second = card.getByRole('radio', { name: 'Everyone' });
  await expect(send).toBeDisabled();
  await choose(first, touch);
  if (touch) await choose(second, touch);
  else await first.press('ArrowRight');
  await expect(first).not.toBeChecked();
  await expect(second).toBeChecked();
  await expect(send).toBeDisabled();
  await choose(card.getByRole('checkbox', { name: 'Features' }), touch);
  await choose(card.getByRole('checkbox', { name: 'Fixes' }), touch);
  await expect(send).toBeEnabled();
}

async function submit(button: Locator, touch: boolean): Promise<void> {
  if (touch) {
    expect((await button.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    await button.tap();
  } else await button.press('Enter');
}

async function declineNext(page: Page, card: Locator, touch: boolean): Promise<void> {
  const next = 'layout-question';
  await page.evaluate(detail => window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail })), {
    thread, seq: 4, change: 'asked', request: next, detail: {
      id: 'r-3', kind: 'question', tool: 'Questions', subject: 'Confirm audience', diff: null, session_rules: [], questions,
    },
  });
  await expect(card).toContainText('Confirm audience');
  await expect(card.getByRole('radio', { checked: true })).toHaveCount(0);
  await expect(card.getByRole('checkbox', { checked: true })).toHaveCount(0);
  await expect(card.getByRole('button', { name: 'Send the answers' })).toBeDisabled();
  await submit(card.getByRole('button', { name: 'Decline' }), touch);
  await expect(card.getByRole('button', { name: 'Decline' })).toBeDisabled();
  const calls = await page.evaluate(() => Reflect.get(window, 'questionAnswers') as unknown[]);
  expect(calls).toHaveLength(3);
  expect(calls[2]).toEqual({ call: 'answer', request: next, thread, answer: { answer: 'deny', message: 'The person declined this.' } });
  await page.evaluate(detail => window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail })),
    { thread, seq: 5, change: 'closed', request: next, why: 'declined' });
  await expect(card).toHaveCount(0);
}

for (const touch of [false, true]) {
  const viewport = touch ? { width: 390, height: 844 } : { width: 1280, height: 800 };
  test.describe(`DS-10: Code questions at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`preserve selections on refusal and lock the retry until closed in ${theme}`, async ({ context, page }, info) => {
        await install(context);
        await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await open(page, touch);
        const card = page.getByRole('group', { name: 'Request', exact: true });
        const send = card.getByRole('button', { name: 'Send the answers' });
        const decline = card.getByRole('button', { name: 'Decline' });
        const alert = card.getByRole('alert');
        await expect(card).toContainText('Release notes');
        await expect(card).toContainText('In release, on this computer.');
        await expect(card.getByRole('button', { name: /Allow/ })).toHaveCount(0);
        await select(card, touch);
        const calls = () => page.evaluate(() => Reflect.get(window, 'questionAnswers'));
        const action = { call: 'answer', request, thread, answer: {
          answer: 'choose', answers: [['audience', 'Everyone'], ['include', 'Features'], ['include', 'Fixes']],
        } };
        expect(await calls()).toEqual([]);
        await submit(send, touch);
        await expect(alert).toHaveText('The program did not answer.');
        await expect(card.getByRole('radio', { name: 'Everyone' })).toBeChecked();
        await expect(card.getByRole('checkbox', { checked: true })).toHaveCount(2);
        await expect(card).toHaveAttribute('aria-busy', 'false');
        await expect(send).toBeEnabled();
        await expect(decline).toBeEnabled();
        if (!touch) await expect(send).toBeFocused();
        await page.screenshot({ path: info.outputPath('retry.png'), animations: 'disabled' });
        await expect(alert).toBeInViewport({ ratio: 1 });
        await expect(decline).toBeInViewport({ ratio: 1 });
        expect(await calls()).toEqual([action]);
        await submit(send, touch);
        await expect(alert).toHaveCount(0);
        await expect(card).toHaveAttribute('aria-busy', 'true');
        await expect(send).toBeDisabled();
        await expect(decline).toBeDisabled();
        await page.screenshot({ path: info.outputPath('waiting.png'), animations: 'disabled' });
        await expect(card.getByRole('radio', { disabled: true })).toHaveCount(2);
        await expect(card.getByRole('checkbox', { disabled: true })).toHaveCount(3);
        expect(await calls()).toEqual([action, action]);
        await page.evaluate(detail => window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail })),
          { thread, seq: 3, change: 'closed', request, why: 'answered' });
        await expect(card).toHaveCount(0);
        await declineNext(page, card, touch);
      });
    }
  });
}
