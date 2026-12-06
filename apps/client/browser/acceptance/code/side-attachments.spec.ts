import { expect, test, type BrowserContext, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const PARENT = '0190f000-0000-7000-8000-000000000031';
const CHILD = '0190f000-0000-7000-8000-000000000032';
const PNG = 'iVBORw0KGgoAAAANSUhEUgAAAIAAAABACAIAAABdtOgoAAAAxElEQVR4nO3RQQ2EAADEQKzw5YUUrKAJoyfiHpsmk1RB5/jeJ9153emO+UEA+4kAws0PAthPBBAOAAAA6eYHAewnAggHAACAdPODAPYTAYQDAABAuvlBAPuJAMIBAAAg3fwggP1EAOEAAACQbn4QwH4igHAAAABINz8IYD8RQDgAAACkmx8EsJ8IIBwAAADSzQ8C2E8EEA4AAADp5gcB7CcCCAcAAIB084MA9hMBhAMAAEC6+UEA+4kAwgEAACDd/OCf/QBig/G05ItkfwAAAABJRU5ErkJggg==';

interface Call {
  call: string;
  thread?: string;
  parent?: string;
  name?: string;
  size?: number;
  text?: string;
  attachments?: string[];
}

function completed(thread: string, text: string, source: string) {
  return [
    { thread, seq: 1, change: 'prompt', text: 'Check the sign-in button', source: 'person' },
    { thread, seq: 2, change: 'said', event: { kind: 'message', text, parent: null } },
    { thread, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: source } },
  ];
}

async function install(context: BrowserContext): Promise<void> {
  const row = (id: string, title: string) => ({ id, title, program: 'codex', folder: '/work/fixture',
    state: 'idle', mode: 'ask', started: '@-1', open: [] });
  const visual = [
    ['anima-image-v1', { image: { src: 'data:image/png;base64,' + PNG, alt: 'Reviewed sign-in image' }, fallback: 'Sign-in screenshot' }],
    ['anima-chart-v1', { title: 'Sign-in timing', unit: 'ms', categories: ['Cold', 'Warm'],
      series: [{ label: 'Measured', values: [204, 91] }], fallback: 'Cold 204 ms, warm 91 ms' }],
  ].map(([kind, value]) => ['```' + String(kind), JSON.stringify(value), '```'].join('\n')).join('\n\n');
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [
      { ...row(PARENT, 'Original conversation'), side_chat_capable: true, state: 'working' },
      { ...row(CHILD, 'Read-only review'), mode: 'plan', lineage: { parent: PARENT, source_turn: 'parent-complete' } },
    ],
    listings: [{ thread: PARENT, title: 'Original conversation', started_by_anima: true, pinned: true }],
    updates: [...completed(PARENT, 'Open the side review.', 'parent-complete'), ...completed(CHILD, visual, 'child-complete')],
  });
  await context.addInitScript(({ parent, child }) => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, args?: { action?: Call }) => Promise<unknown> };
    const invoke = shell.invoke;
    const observed: Call[] = [];
    let serial = 0;
    Reflect.set(window, 'sideAttachmentCalls', observed);
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action === undefined) return invoke(command, args);
      if (action.call === 'side_chat' && action.parent === parent) return Promise.resolve({ outcome: 'started', thread: child, folder: '/work/fixture' });
      if (action.call === 'attach' || action.call === 'send') {
        observed.push(action);
        if (action.call === 'send') return Promise.resolve({ outcome: 'ok' });
        const id = '0190f100-0000-7000-8000-' + String(++serial).padStart(12, '0');
        return Promise.resolve({ outcome: 'attached', id, received: action.size });
      }
      return invoke(command, args);
    };
  }, { parent: PARENT, child: CHILD });
  await (await installSyntheticHub(context)).signIn();
}

function calls(page: Page): Promise<Call[]> {
  return page.evaluate(() => Reflect.get(window, 'sideAttachmentCalls') as Call[]);
}

async function returnImages(side: Locator, parent: Locator): Promise<void> {
  await side.getByRole('button', { name: 'Enlarge Reviewed sign-in image' }).press('Enter');
  const inspector = side.getByRole('region', { name: 'Image preview inspector' });
  const add = inspector.getByRole('button', { name: 'Add image to parent draft' });
  await expect(add).toBeEnabled({ timeout: 5000 });
  await add.press('Enter');
  await expect(parent.getByRole('button', { name: 'Remove Reply image.png' })).toBeVisible();
  await expect(side.getByRole('button', { name: 'Remove Reply image.png' })).toHaveCount(0);
  await inspector.getByRole('button', { name: 'Select region' }).press('Enter');
  const crop = inspector.getByRole('region', { name: 'Select image region' });
  for (const [label, value] of [['X', '1'], ['Y', '2'], ['Width', '8'], ['Height', '8']] as const) {
    await crop.getByLabel(label, { exact: true }).fill(value);
  }
  await crop.getByRole('button', { name: 'Add region to parent draft' }).press('Enter');
  await expect(parent.getByRole('button', { name: 'Remove Reply region.png' })).toBeVisible();
  await expect(side.getByRole('button', { name: 'Remove Reply region.png' })).toHaveCount(0);
  await inspector.getByRole('button', { name: 'Close image' }).press('Enter');
}

for (const width of [720, 1440]) {
  test(`TH81 keeps file drafts separate while handing back visual evidence at ${String(width)}px`, async ({ context, page }) => {
    await page.setViewportSize({ width, height: 860 });
    await install(context);
    await page.goto(`${HUB_ORIGIN}/code`);
    const open = page.getByRole('button', { name: 'Side Chat from this turn' });
    if (!(await open.isVisible())) {
      const inbox = page.locator('aside[aria-label="Threads of this computer"]');
      if (await inbox.getAttribute('inert') !== null) await page.getByRole('button', { name: /Toggle the thread list/ }).click();
      await inbox.locator(`[data-thread="${PARENT}"] button.main`).click();
    }
    const parent = page.locator('.composer').first();
    await parent.getByRole('textbox').fill('Keep this parent draft');
    await open.press('Enter');
    const side = page.getByRole('region', { name: 'Side Chat pane' });
    await side.getByRole('textbox').fill('Evidence for the child only');
    await side.locator('input[type="file"]').first().setInputFiles({
      name: 'child-notes.txt', mimeType: 'text/plain', buffer: Buffer.from('Synthetic child notes'),
    });
    await expect(side.getByRole('button', { name: 'Remove child-notes.txt' })).toBeVisible();

    await returnImages(side, parent);
    await side.getByRole('button', { name: 'Measured, Cold, 204 ms' }).press('Enter');
    await side.getByRole('button', { name: 'Add selected points to parent draft' }).press('Enter');
    const contextCards = parent.getByRole('list', { name: 'Draft context' });
    await contextCards.getByText('Reply excerpt', { exact: true }).press('Enter');
    const chart = await contextCards.locator('pre').textContent();
    expect(JSON.parse(chart ?? '')).toEqual({ title: 'Sign-in timing', unit: 'ms', points: [{ series: 'Measured', category: 'Cold', value: 204 }] });
    await expect(side.getByRole('list', { name: 'Draft context' })).toHaveCount(0);
    await expect(parent.getByRole('textbox')).toHaveText('Keep this parent draft');
    await expect(side.getByRole('textbox')).toHaveText('Evidence for the child only');
    expect(await calls(page)).toEqual([
      expect.objectContaining({ call: 'attach', thread: CHILD, name: 'child-notes.txt' }),
      expect.objectContaining({ call: 'attach', thread: PARENT, name: 'Reply image.png' }),
      expect.objectContaining({ call: 'attach', thread: PARENT, name: 'Reply region.png' }),
    ]);

    await side.getByRole('button', { name: 'Close Side Chat pane' }).press('Enter');
    await expect(side).toHaveCount(0);
    await open.press('Enter');
    await expect(side.getByRole('button', { name: 'Remove child-notes.txt' })).toBeVisible();
    await expect(side.getByRole('textbox')).toHaveText('Evidence for the child only');
    await side.getByRole('button', { name: 'Submit message' }).press('Enter');
    await expect.poll(async () => (await calls(page)).filter(({ call }) => call === 'send')).toEqual([
      expect.objectContaining({ thread: CHILD, text: 'Evidence for the child only', attachments: ['0190f100-0000-7000-8000-000000000001'] }),
    ]);
    await expect(parent.getByRole('button', { name: 'Remove Reply image.png' })).toBeVisible();
  });
}
