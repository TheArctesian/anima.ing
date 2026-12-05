import { expect, test, type Locator, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installDesktopShell } from '../threads/desktop-shell';

const PARENT = '0190a000-0000-7000-8000-000000000071';
const CHILD = '0190a000-0000-7000-8000-000000000072';
const STORED = '0190a000-0000-7000-8000-000000000073';
const BEFORE = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAABACAIAAABdtOgoAAAAxElEQVR4nO3RQQ2EAADEQKzw5YUUrKAJoyfiHpsmk1RB5/jeJ9153emO+UEA+4kAws0PAthPBBAOAAAA6eYHAewnAggHAACAdPODAPYTAYQDAABAuvlBAPuJAMIBAAAg3fwggP1EAOEAAACQbn4QwH4igHAAAABINz8IYD8RQDgAAACkmx8EsJ8IIBwAAADSzQ8C2E8EEA4AAADp5gcB7CcCCAcAAIB084MA9hMBhAMAAEC6+UEA+4kAwgEAACDd/OCf/QBig/G05ItkfwAAAABJRU5ErkJggg==';
const AFTER = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAABACAIAAABdtOgoAAAAxElEQVR4nO3RQQ2EAADEQKzw5YUNhKIBeyfiHpsmk1RB53jeL9153emO+UEA+4kAws0PAthPBBAOAAAA6eYHAewnAggHAACAdPODAPYTAYQDAABAuvlBAPuJAMIBAAAg3fwggP1EAOEAAACQbn4QwH4igHAAAABINz8IYD8RQDgAAACkmx8EsJ8IIBwAAADSzQ8C2E8EEA4AAADp5gcB7CcCCAcAAIB084MA9hMBhAMAAEC6+UEA+4kAwgEAACDd/OCf/QDd7AH/dsQFXAAAAABJRU5ErkJggg==';
const FENCE = '```';
const PARENT_TURN = 'parent-turn';
const SOURCE_PATH = 'timings.ts';
const SOURCE_LINE = '  const fastPath = true;';
const PATCH = '@@ -1 +1 @@ timing\n-const limit = 215;\n+const limit = 144;\n';

const reply = [
  FENCE + 'anima-compare-v1',
  JSON.stringify({ before: { src: BEFORE, alt: 'Warm header' }, after: { src: AFTER, alt: 'Blue header' }, fallback: 'The header changed.' }),
  FENCE, '', FENCE + 'anima-chart-v1',
  JSON.stringify({ title: 'Editor timings', unit: 'ms', categories: ['Open', 'Search'], series: [{ label: 'Before', values: [215, 82] }, { label: 'After', values: [144, 76] }], fallback: 'The editor got faster.' }),
  FENCE, '', FENCE + 'mermaid',
  'flowchart LR\nEditor[Editor] --> Cache[Syntax cache]\nCache --> Parser[Parser]',
  FENCE, '', FENCE + 'mermaid',
  'flowchart LR\nA --> B\nB --> A',
  FENCE,
].join('\n');

function row(id: string, title: string) {
  return {
    id, title, program: 'codex', mode: 'ask', folder: '/projects/fixture/worktree', state: 'idle', started: '@-1', side_chat_capable: id === PARENT,
    ended: null, open: [], ...(id === CHILD ? { lineage: { parent: PARENT, source_turn: 'parent-turn' } } : {
      preview_files: true, local_terminal_capable: true, workspace: { kind: 'worktree', top: '/projects/fixture/worktree', branch: 'code/timings' },
    }),
  };
}

function scenario(docking = false) {
  const running = [row(PARENT, 'Source comparison'), ...(docking ? [] : [row(CHILD, 'Side comparison')])];
  const stored = {
    id: STORED, title: 'Stored comparison', program: 'codex', folder: '/projects/fixture/worktree',
    started: '@-180', last: '@-4', tail: 'turn_ended', branch: 'main', model: null,
  };
  return {
    rows: [stored], threads: { [STORED]: { ...stored, prompts: 1, dropped: 0, entries: [
      { kind: 'prompt', at: '@-5', text: 'Compare the changes.', images: 0 },
      { kind: 'reply', at: '@-4', text: reply },
      { kind: 'turn_end', at: '@-4', stopped: false },
    ] } }, running, updates: [], files: [{ path: SOURCE_PATH, folder: false }],
    listings: [...running, stored].map(({ id }) => ({
      thread: id, started_by_anima: true, pinned: true, archived: false, title: null, removed: false,
    })),
  };
}

async function select(page: Page, name: RegExp): Promise<void> {
  const toggle = page.getByRole('button', { name: /^Toggle the thread list/ });
  await expect(toggle).toBeVisible();
  if (await toggle.getAttribute('aria-pressed') === 'false') await toggle.press('Enter');
  const item = page.getByRole('list', { name: 'Threads', exact: true }).getByRole('button').filter({ hasText: name }).first();
  if (name.source === 'Side comparison' && !(await item.isVisible())) {
    const expand = page.getByRole('button', { name: 'Expand child threads of Source comparison' });
    if (await expand.isVisible()) await expand.press('Enter');
  }
  if (name.source === 'Stored comparison' && !(await item.isVisible())) {
    const settled = page.getByRole('button', { name: /^Settled [1-9]/ });
    if (await settled.isVisible() && await settled.getAttribute('aria-expanded') === 'false') await settled.press('Enter');
  }
  await item.press('Enter');
  await expect(page.getByRole('heading', { name })).toBeVisible();
}

async function connectFixture(page: Page, id: string, docking = false): Promise<void> {
  await page.evaluate(({ id, reply, docking, parent, child, sourceTurn, path, line, patch }) => {
    interface Action { call: string; thread: string; size: number; bytes?: string; text?: string; attachments?: string[]; parent?: string; source_turn?: string }
    const calls: Action[] = [];
    Reflect.set(window, '__replyAttachmentCalls', calls);
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    let opened = false;
    function workspace(action: Action): Promise<unknown> | undefined {
      if (action.call !== 'workspace_file' && action.call !== 'workspace_changes') return undefined;
      if (action.thread !== parent.id) throw new Error('Workspace reads must use the parent thread');
      if (action.call === 'workspace_file') return Promise.resolve({
        outcome: 'workspace_file', result: { result: 'text', text: ['before', line, 'after'].join('\n'), truncated: false },
      });
      return Promise.resolve({ outcome: 'workspace_changes', result: {
        result: 'ready', turns: [1], changes: { files: [{ path, kind: 'modified', additions: 1, deletions: 1, patch, binary: false }], additions: 1, deletions: 1, truncated: false },
      } });
    }
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action === undefined) return invoke(command, args);
      if (['side_chat', 'attach', 'send', 'queue', 'unattach'].includes(action.call)) calls.push(action);
      if (docking && action.call === 'side_chat') {
        if (action.parent !== parent.id || action.source_turn !== sourceTurn) throw new Error('Unexpected Side Chat source');
        opened = true;
        return Promise.resolve({ outcome: 'started', thread: child.id, folder: child.folder });
      }
      if (docking && opened && action.call === 'list') {
        const started = new Date().toISOString();
        return Promise.resolve({ outcome: 'threads', threads: [{ ...parent, state: 'working', started }, { ...child, started }] });
      }
      const evidence = workspace(action);
      if (evidence !== undefined) return evidence;
      if (action.call === 'attach') return Promise.resolve({ outcome: 'attached', id: 'fixture-crop', received: action.size });
      return invoke(command, args);
    };
    const publish = (seq: number, change: Record<string, unknown>): void => {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread: id, seq, ...change } }));
    };
    publish(150, { change: 'prompt', source: 'person', text: 'Compare the changes.' });
    publish(151, { change: 'said', event: { kind: 'message', text: reply, parent: null } });
    publish(152, { change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: sourceTurn } });
    if (docking) {
      publish(153, { change: 'state', state: 'working', row: { ...parent, started: new Date().toISOString(), state: 'working' } });
      publish(154, { change: 'prompt', source: 'person', text: 'Keep the parent working.' });
      publish(155, { change: 'said', event: { kind: 'text_delta', text: 'Parent is still streaming.' } });
    }
  }, { id, reply, docking, parent: row(PARENT, 'Source comparison'), child: row(CHILD, 'Side comparison'), sourceTurn: PARENT_TURN, path: SOURCE_PATH, line: SOURCE_LINE, patch: PATCH });
}

async function verifyCrop(page: Page): Promise<void> {
  const exact = await page.evaluate(async (original) => {
    interface AttachmentCall { call: string; bytes?: string }
    const seen = Reflect.get(window, '__replyAttachmentCalls') as AttachmentCall[];
    const upload = seen.find((call) => call.call === 'attach');
    if (upload?.bytes === undefined) return false;
    const source = new Image();
    const cropped = new Image();
    source.src = original;
    cropped.src = 'data:image/png;base64,' + upload.bytes;
    await Promise.all([source.decode(), cropped.decode()]);
    const canvas = document.createElement('canvas');
    canvas.width = source.naturalWidth;
    canvas.height = source.naturalHeight;
    const paint = canvas.getContext('2d');
    if (paint === null || cropped.naturalWidth !== 19 || cropped.naturalHeight !== 11) return false;
    paint.drawImage(source, 0, 0);
    const target = paint.getImageData(9, 7, 19, 11).data;
    paint.clearRect(0, 0, canvas.width, canvas.height);
    paint.drawImage(cropped, 0, 0);
    const actual = paint.getImageData(0, 0, 19, 11).data;
    return target.every((value, i) => value === actual[i]);
  }, BEFORE);
  expect(exact).toBe(true);
}

async function cropBefore(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'Enlarge before image' }).press('Enter');
  const inspector = page.getByRole('region', { name: 'Image comparison inspector' });
  await inspector.getByRole('button', { name: 'Select region' }).press('Enter');
  const crop = inspector.getByRole('region', { name: 'Select image region' });
  for (const [label, value] of [['X', '9'], ['Y', '7'], ['Width', '19'], ['Height', '11']] as const) {
    await crop.getByRole('spinbutton', { name: label, exact: true }).fill(value);
  }
  await crop.getByRole('button', { name: 'Add region to chat' }).press('Enter');
}

async function addChart(page: Page): Promise<void> {
  const open = page.getByRole('button', { name: 'Open chart', exact: true });
  await open.press('Enter');
  const inspector = page.getByRole('region', { name: 'Chart inspector' });
  await expect(inspector.getByRole('heading', { name: 'Chart' })).toBeFocused();
  const chart = inspector.getByRole('figure', { name: 'Editor timings' });
  await chart.getByRole('button', { name: 'Select series Before' }).press('Enter');
  await chart.getByRole('button', { name: 'Add selected points to chat' }).press('Enter');
  await inspector.getByRole('button', { name: 'Close chart' }).press('Enter');
  await expect(open).toBeFocused();
}

async function checkDiagram(page: Page): Promise<void> {
  const open = page.getByRole('button', { name: 'Open diagram', exact: true });
  await open.press('Enter');
  const inspector = page.getByRole('region', { name: 'Diagram inspector' });
  await expect(inspector.getByRole('heading', { name: 'Diagram' })).toBeFocused();
  await expect(inspector.getByRole('img', { name: 'Dependency diagram' })).toHaveAccessibleDescription(/Syntax cache leads to Parser/);
  const zoom = inspector.getByRole('button', { name: 'Zoom in' });
  await zoom.press('Enter');
  await expect(inspector.getByRole('button', { name: 'Reset zoom' })).toHaveText('125%');
  await page.screenshot({ path: test.info().outputPath('zoomed-diagram.png') });
  await zoom.press('Escape');
  await expect(open).toBeFocused();
  await expect(page.getByLabel('Mermaid diagram source', { exact: true })).toHaveText('flowchart LR\nA --> B\nB --> A');
}

for (const { width, id, chosen, other } of [
  { width: 1280, id: PARENT, chosen: /Source comparison/, other: /Side comparison/ },
  { width: 720, id: CHILD, chosen: /Side comparison/, other: /Source comparison/ },
]) {
  test(`reply image region goes only to its selected Code draft at ${String(width)}px`, async ({ page, context }) => {
    await page.setViewportSize({ width, height: 900 });
    await installDesktopShell(context, scenario());
    await context.addInitScript(() => Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined }));
    await (await installSyntheticHub(context)).signIn();
    await page.route(new RegExp(`^blob:${HUB_ORIGIN}/`), (route) => route.continue());
    await page.goto(`${HUB_ORIGIN}/code`);
    await select(page, chosen);
    await connectFixture(page, id);
    await cropBefore(page);
    const inspector = page.getByRole('region', { name: 'Image comparison inspector' });
    const tile = page.getByRole('button', { name: 'Preview Reply region.png' });
    await expect(tile).toBeVisible();
    await verifyCrop(page);
    await page.screenshot({ path: test.info().outputPath('attached-region.png') });
    await inspector.getByRole('button', { name: 'Close comparison' }).press('Enter');

    await addChart(page);
    const cards = page.getByRole('list', { name: 'Draft context' });
    await expect(cards.getByText('Reply excerpt', { exact: true })).toBeVisible();

    const calls = () => page.evaluate(() => Reflect.get(window, '__replyAttachmentCalls') as { call: string; thread: string; attachments?: string[]; text?: string }[]);
    expect((await calls()).map((call) => call.call)).toEqual(['attach']);
    await select(page, other);
    await expect(tile).toHaveCount(0);
    await expect(cards).toHaveCount(0);
    await select(page, chosen);
    await expect(tile).toBeVisible();
    await expect(cards).toBeVisible();
    await page.getByRole('textbox', { name: /^Message/ }).press('Enter');
    await expect.poll(async () => (await calls()).map((call) => [call.call, call.thread])).toEqual([['attach', id], ['send', id]]);
    const sent = (await calls()).at(-1);
    expect(sent?.attachments).toEqual(['fixture-crop']);
    expect(sent?.text).toContain('"value": 215');
    expect(sent?.text).not.toContain('data:image/png');
    await select(page, /Stored comparison/);
    await checkDiagram(page);
    await page.getByRole('button', { name: 'Open chart', exact: true }).press('Enter');
    const chart = page.getByRole('region', { name: 'Chart inspector' });
    await expect(chart.getByRole('button', { name: 'Add selected points to chat' })).toHaveCount(0);
    await chart.getByRole('button', { name: 'Close chart' }).press('Enter');
    await page.getByRole('button', { name: 'Enlarge before image' }).press('Enter');
    await expect(inspector).toBeVisible();
    await expect(inspector.getByRole('button', { name: 'Add image to draft' })).toHaveCount(0);
    await expect(inspector.getByRole('button', { name: 'Select region' })).toHaveCount(0);
  });
}

async function addWorkspaceEvidence(page: Page, child: Locator, cards: Locator): Promise<void> {
  const plus = child.getByRole('button', { name: 'Add to message', exact: true });
  const picker = page.getByRole('region', { name: 'Workspace context for Side Chat' });
  await plus.press('Enter');
  await child.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'File lines', exact: true }).press('Enter');
  await expect(picker).toBeFocused();
  await picker.getByRole('button', { name: SOURCE_PATH, exact: true }).press('Enter');
  await picker.getByText('Add file lines to draft', { exact: true }).click();
  await picker.getByRole('spinbutton', { name: 'First line' }).fill('2');
  await picker.getByRole('spinbutton', { name: 'Last line' }).fill('2');
  await picker.getByRole('button', { name: 'Add lines' }).press('Enter');
  await expect(cards.getByText('timings.ts:2', { exact: true })).toBeAttached();
  await page.screenshot({ path: test.info().outputPath('side-workspace-context.png') });
  await picker.getByRole('button', { name: 'Done' }).press('Enter');
  await expect(plus).toBeFocused();
  await plus.press('Enter');
  await child.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'Diff hunk', exact: true }).press('Enter');
  await picker.getByRole('combobox', { name: 'Show changes of' }).selectOption('uncommitted');
  await picker.locator('button[aria-expanded]').filter({ hasText: SOURCE_PATH }).first().press('Enter');
  await picker.getByRole('button', { name: 'Add hunk to draft', exact: true }).press('Enter');
  await expect(cards.getByText('Diff hunk · timings.ts', { exact: true })).toBeAttached();
  await picker.getByRole('button', { name: 'Done' }).press('Enter');
  await plus.press('Enter');
  await child.getByRole('dialog', { name: 'Add to message' }).getByRole('button', { name: 'Terminal excerpt', exact: true }).press('Enter');
  await expect(page.getByRole('group', { name: 'Terminal context' })).toBeFocused();
  const terminal = page.getByRole('region', { name: 'Worktree terminal' });
  await expect(terminal.getByRole('button', { name: 'Open terminal', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Toggle terminal drawer' }).press('Enter');
}

async function quoteChildReply(page: Page, main: Locator, child: Locator, parentDraft: Locator): Promise<void> {
  const sideReply = 'The fast path merits a focused regression test.';
  await page.evaluate(({ thread, text }) => {
    const receive = (seq: number, update: Record<string, unknown>): void => {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread, seq, ...update } }));
    };
    receive(201, { change: 'prompt', source: 'person', text: 'Check the fast path.' });
    receive(202, { change: 'said', event: { kind: 'message', text, parent: null } });
    receive(203, { change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'fixture-child-turn' } });
  }, { thread: CHILD, text: sideReply });
  await child.getByRole('button', { name: 'Add reply to parent draft', exact: true }).press('Enter');
  await expect(child.getByRole('region', { name: 'Reply preview' })).toContainText(sideReply);
  await child.getByRole('button', { name: 'Add to parent draft', exact: true }).press('Enter');
  const parentCards = main.getByRole('list', { name: 'Draft context' });
  await parentCards.getByText('Quoted reply · Side comparison', { exact: true }).press('Enter');
  await expect(parentCards.locator('pre')).toHaveText(sideReply);
  await expect(parentDraft).toHaveText('Unsent parent draft');
}

async function sendChildEvidence(page: Page, childDraft: Locator) {
  const calls = () => page.evaluate(() => Reflect.get(window, '__replyAttachmentCalls') as {
    call: string; thread: string; parent?: string; attachments?: string[]; text?: string;
  }[]);
  expect((await calls()).map((call) => [call.call, call.parent ?? call.thread])).toEqual([['side_chat', PARENT], ['attach', CHILD]]);
  await childDraft.press('Enter');
  await expect.poll(async () => (await calls()).map((call) => [call.call, call.parent ?? call.thread]))
    .toEqual([['side_chat', PARENT], ['attach', CHILD], ['send', CHILD]]);
  const sent = (await calls()).at(-1);
  expect(sent?.attachments).toEqual(['fixture-crop']);
  expect(sent?.text).toMatch(/^Unsent child draft/);
  expect(sent?.text).toContain('"value": 215');
  expect(sent?.text).toContain(SOURCE_LINE);
  expect(sent?.text).toContain('+const limit = 144;');
  expect(sent?.text).not.toMatch(/Unsent parent draft|data:image\/png/);
  return calls;
}

for (const width of [720, 1280]) {
  test(`parent visual context reaches the still-mounted Side Chat draft at ${String(width)}px`, async ({ page, context }) => {
    await page.setViewportSize({ width, height: 900 });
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
    await expect(childDraft).toBeEditable();
    await childDraft.fill('Unsent child draft');
    const route = child.getByRole('checkbox', { name: 'Use this draft for parent selections' });
    await expect(route).not.toBeChecked();
    await route.press('Space');
    await expect(route).toBeChecked();

    await checkDiagram(page);
    await cropBefore(page);
    const inspector = page.getByRole('region', { name: 'Image comparison inspector' });
    const tile = child.getByRole('button', { name: 'Preview Reply region.png' });
    await expect(tile).toBeVisible();
    await expect(main.getByRole('button', { name: 'Preview Reply region.png' })).toHaveCount(0);
    await verifyCrop(page);
    await inspector.getByRole('button', { name: 'Close comparison' }).press('Enter');
    await addChart(page);

    const cards = child.getByRole('list', { name: 'Draft context' });
    const excerpt = cards.getByText('Reply excerpt', { exact: true });
    await excerpt.press('Enter');
    await expect(cards.locator('pre')).toContainText('"value": 215');
    await page.screenshot({ path: test.info().outputPath('inspected-chart.png') });
    await excerpt.press('Enter');
    await addWorkspaceEvidence(page, child, cards);
    await childDraft.focus();
    await expect(main.getByRole('list', { name: 'Draft context' })).toHaveCount(0);
    await expect(parentDraft).toHaveText('Unsent parent draft');
    await expect(childDraft).toHaveText('Unsent child draft');
    await expect(parentDraft).toBeInViewport();
    await expect(childDraft).toBeInViewport();
    await page.screenshot({ path: test.info().outputPath('both-drafts.png') });

    const calls = await sendChildEvidence(page, childDraft);
    await expect(parentDraft).toHaveText('Unsent parent draft');
    await expect(main.getByText('Parent is still streaming.')).toBeVisible();
    await quoteChildReply(page, main, child, parentDraft);
    expect(await calls()).toHaveLength(3);
  });
}
