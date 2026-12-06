import { expect, test, type BrowserContext, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { openSecondaryTerminal } from './workflow-workspace.fixture';

const THREAD = '0190f000-0000-7000-8000-000000000010';
const SCRIPT = '0190f000-0000-7000-8000-000000000011';
const REVISION = '0190f000-0000-7000-8000-000000000012';
const STEP = '0190f000-0000-7000-8000-000000000013';
const SESSION = '0190f000-0000-7000-8000-000000000014';
const ROOT = '/workspace/fixture/topic';
const COMMAND = "printf 'Built fixture\n'";
const TITLE = 'Workflow proof';
const KEY = 'synthetic-runner-workflow';

interface NativeAction {
  readonly call: string;
  readonly workflow?: { readonly kind: string; readonly id?: string; readonly name?: string; readonly thread: string; readonly step?: string; readonly session?: string; readonly steps?: readonly { name: string; script: string; revision: string }[] };
  readonly terminal?: { readonly kind: string; readonly thread?: string; readonly worktree?: string; readonly session?: string; readonly command?: { readonly kind: string; readonly after?: number }; readonly action?: { readonly kind: string; readonly session?: string } };
}

type TerminalFixtureRoute = (call: NativeAction) => Promise<unknown> | undefined;

interface SavedFixture {
  id: string;
  name: string;
  steps: { id: string; draft: { name: string; script: string; revision: string }; state: Record<string, unknown> }[];
}

type Mode = 'complete' | 'cancel' | 'already-exited';

async function install(context: BrowserContext, supported: boolean, loseReply = false, mode: Mode = 'complete'): Promise<void> {
  await installDesktopShell(context, {
    rows: [],
    threads: {},
    running: [{
      id: THREAD, title: TITLE, program: 'codex', folder: ROOT, state: 'idle', mode: 'ask', started: '@-1',
      local_terminal_capable: true, workspace: { kind: 'worktree', top: ROOT, branch: 'fixture' }, open: [],
    }],
    listings: [{ thread: THREAD, title: TITLE, started_by_anima: true, pinned: true, archived: false, removed: false }],
    updates: [{ thread: THREAD, seq: 1, change: 'prompt', text: 'Review the saved workflow', source: 'initial' }],
  });
  await installWorkflowRunner(context, supported, loseReply, mode);
  await installWorkflowTerminal(context, mode);
  await (await installSyntheticHub(context)).signIn();
}

async function installWorkflowRunner(context: BrowserContext, supported: boolean, loseReply: boolean, mode: Mode): Promise<void> {
  await context.addInitScript(({ supported, loseReply, thread, root, expected, step, session, mode, key }) => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, args?: { action?: NativeAction }) => Promise<unknown> };
    const invoke = shell.invoke;
    const requests: NativeAction[] = [];
    Reflect.set(window, 'workflowRequests', requests);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    const workflow = (body: Record<string, unknown>) => Promise.resolve({ outcome: 'local_workflow', workflow: body });
    const terminal = (body: Record<string, unknown>) => Promise.resolve({ outcome: 'local_terminal', terminal: body });
    const load = (): SavedFixture | null => {
      const raw = localStorage.getItem(key);
      return raw === null ? null : JSON.parse(raw) as SavedFixture;
    };
    const write = (state: unknown): Promise<unknown> => {
      localStorage.setItem(key, JSON.stringify(state));
      return workflow({ kind: 'saved', state });
    };
    function save(call: NonNullable<NativeAction['workflow']>): Promise<unknown> | null {
      const draft = call.steps?.[0];
      if (call.steps?.length !== 1 || draft?.script !== expected.id || draft.revision !== expected.revision) return null;
      return write({ id: call.id, name: call.name, steps: [{ id: step, draft, state: { state: 'pending' } }] });
    }
    function select(call: NonNullable<NativeAction['workflow']>, saved: SavedFixture): Promise<unknown> | null {
      if (call.id !== saved.id) return null;
      if (call.kind === 'read') return workflow({ kind: 'saved', state: saved });
      if (call.step !== step) return null;
      if (call.kind === 'prepare') return workflow({ kind: 'prepared', step, session, script: expected });
      const current = saved.steps[0];
      if (call.kind !== 'run' || call.session !== session || current?.state['state'] !== 'pending') return null;
      current.state = mode === 'complete'
        ? { state: 'reported', attempt: session, result: 'failed', exit_code: 7 }
        : { state: 'reserved', attempt: session };
      return loseReply
        ? write(saved).then(() => Promise.reject(Object.assign(new Error('outcome_unknown'), { code: 'outcome_unknown' })))
        : write(saved);
    }
    function handle(call: NonNullable<NativeAction['workflow']>): Promise<unknown> {
      const saved = load();
      if (call.kind === 'list') return workflow({ kind: 'listed', workflows: saved === null ? [] : [saved] });
      const response = call.kind === 'create' ? save(call) : saved === null ? null : select(call, saved);
      return response ?? workflow({ kind: 'refused', words: 'The fixture refused this workflow action.' });
    }
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action === undefined) return invoke(command, args);
      if (action.call === 'version') return Promise.resolve({ outcome: 'version', version: 'fixture', workspace_changes: true, workflow_runs: supported });
      if (action.call === 'local_workflow' && action.workflow?.thread === thread) {
        requests.push(action);
        return handle(action.workflow);
      }
      if (action.call === 'local_terminal' && action.terminal !== undefined) {
        const route = Reflect.get(window, 'workflowTestTerminal') as TerminalFixtureRoute;
        const reply = (Reflect.get(window, 'workflowEvidenceTerminal') as TerminalFixtureRoute | undefined)?.(action) ?? route(action);
        if (reply !== undefined) return reply;
        if (action.terminal.kind === 'project_scripts') return terminal({ kind: 'project_scripts', worktree: root, project: root, scripts: [expected] });
      }
      return invoke(command, args);
    };
  }, { supported, loseReply, mode, key: KEY, thread: THREAD, root: ROOT, expected: { id: SCRIPT, revision: REVISION, name: 'Build source', command: COMMAND }, step: STEP, session: SESSION });
}

async function installWorkflowTerminal(context: BrowserContext, mode: Mode): Promise<void> {
  await context.addInitScript(({ mode, thread, root, session, key }) => {
    const terminals: NativeAction[] = [];
    Reflect.set(window, 'workflowTerminalRequests', terminals);
    const terminal = (body: Record<string, unknown>) => Promise.resolve({ outcome: 'local_terminal', terminal: body });
    function status(call: NonNullable<NativeAction['terminal']>, saved: SavedFixture): Promise<unknown> {
      const current = saved.steps[0];
      if (call.worktree !== root || call.action?.session !== session || current === undefined) {
        return terminal({ kind: 'refused', words: 'The fixture did not find this script receipt.' });
      }
      if (mode === 'already-exited' && Reflect.get(window, 'workflowExitRecorded') === true && current.state['state'] === 'reserved') {
        current.state = { state: 'reported', attempt: session, result: 'failed', exit_code: 7 };
        localStorage.setItem(key, JSON.stringify(saved));
      }
      const state = current.state['state'];
      const result = state === 'reported' ? { kind: 'exited', code: 7 } : { kind: state === 'effects_unconfirmed' ? 'closed' : 'submitted' };
      return terminal({ kind: 'script_status', session, status: result });
    }
    function close(call: NonNullable<NativeAction['terminal']>, saved: SavedFixture): Promise<unknown> {
      const current = saved.steps[0];
      if (mode !== 'cancel' || call.session !== session || current?.state['state'] !== 'reserved') {
        return terminal({ kind: 'refused', words: 'The fixture refused this terminal close.' });
      }
      current.state = { state: 'effects_unconfirmed', attempt: session, acknowledged: false };
      localStorage.setItem(key, JSON.stringify(saved));
      return Promise.reject(Object.assign(new Error('outcome_unknown'), { code: 'outcome_unknown' }));
    }
    Reflect.set(window, 'workflowTestTerminal', (action: NativeAction): Promise<unknown> | undefined => {
      const call = action.terminal;
      const raw = localStorage.getItem(key);
      if (call?.thread !== thread || raw === null) return undefined;
      const saved = JSON.parse(raw) as SavedFixture;
      if (call.kind === 'project_scripts' && call.action?.kind === 'status') return status(call, saved);
      if (call.kind === 'session' && call.command?.kind === 'close') {
        terminals.push(action);
        return close(call, saved);
      }
      return undefined;
    });
  }, { mode, thread: THREAD, root: ROOT, session: SESSION, key: KEY });
}

async function openDetails(page: Page): Promise<void> {
  const toggle = page.getByRole('button', { name: 'Toggle thread details' });
  if (!(await toggle.isVisible())) {
    const list = page.getByRole('button', { name: /Toggle the thread list/ });
    if (await list.getAttribute('aria-pressed') === 'false') await list.click();
    await page.getByRole('button', { name: new RegExp(TITLE) }).click();
  }
  if (!(await page.getByRole('complementary', { name: 'Thread details' }).isVisible())) await toggle.click();
}

async function openWorkflows(page: Page): Promise<void> {
  await openDetails(page);
  await page.getByRole('button', { name: 'Workflows', exact: true }).press('Enter');
}

async function launches(page: Page): Promise<NativeAction[]> {
  return page.evaluate(() => (Reflect.get(window, 'workflowRequests') as NativeAction[]).filter((call) => call.workflow?.kind === 'run'));
}

async function closes(page: Page): Promise<NativeAction[]> {
  return page.evaluate(() => Reflect.get(window, 'workflowTerminalRequests') as NativeAction[]);
}

async function startWorkflow(page: Page): Promise<void> {
  await openWorkflows(page);
  await page.getByRole('button', { name: 'New workflow' }).click();
  const draft = page.getByRole('dialog', { name: 'New workflow' });
  await draft.getByRole('textbox', { name: 'Workflow name' }).fill('Check branch');
  await draft.getByRole('combobox', { name: 'Project script' }).selectOption(SCRIPT);
  await draft.getByRole('button', { name: 'Add step' }).click();
  await draft.getByRole('button', { name: 'Save workflow' }).click();
}

for (const width of [720, 1440]) {
  test(`a local workflow reviews the exact command and reopens its terminal receipt at ${String(width)}px`, async ({ context, page }) => {
    await page.setViewportSize({ width, height: 860 });
    await install(context, true, width === 720);
    await page.goto(`${HUB_ORIGIN}/code`);
    await startWorkflow(page);
    const draft = page.getByRole('dialog', { name: 'New workflow' });
    await expect(draft).toHaveCount(0);
    const preview = page.getByRole('button', { name: 'Review and run' });
    await preview.press('Enter');
    const review = page.getByRole('dialog', { name: 'Run Build source?' });
    await expect(review.getByText(COMMAND, { exact: true })).toBeVisible();
    await expect(review.getByText(ROOT, { exact: true })).toBeVisible();
    expect(await launches(page)).toEqual([]);
    await page.keyboard.press('Escape');
    await expect(page.getByRole('button', { name: 'Workflows', exact: true })).toBeFocused();
    await preview.press('Space');
    await review.getByRole('button', { name: 'Run step' }).click();
    if (width === 720) await expect(page.getByText('The runner did not confirm this step.', { exact: false })).toBeVisible();
    const steps = page.getByRole('list', { name: 'Workflow steps' });
    await expect(steps.getByText('Failed (exit 7)', { exact: true })).toBeVisible();
    await expect(steps.getByText(`Session ${SESSION}`, { exact: true })).toBeVisible();
    expect(await launches(page)).toEqual([{ call: 'local_workflow', workflow: { kind: 'run', thread: THREAD, id: expect.any(String), step: STEP, session: SESSION } }]);
    await page.reload();
    await openWorkflows(page);
    await expect(steps.getByText('Failed (exit 7)', { exact: true })).toBeVisible();
    expect(await launches(page)).toEqual([]);
  });
}

for (const width of [720, 1440]) {
  test(`cancellation only closes a still-running reviewed session at ${String(width)}px`, async ({ context, page }) => {
    const cancel = width === 720;
    await page.setViewportSize({ width, height: 860 });
    await install(context, true, false, cancel ? 'cancel' : 'already-exited');
    await page.goto(`${HUB_ORIGIN}/code`);
    await startWorkflow(page);
    await page.getByRole('button', { name: 'Review and run' }).press('Enter');
    await page.getByRole('dialog', { name: 'Run Build source?' }).getByRole('button', { name: 'Run step' }).press('Enter');
    const steps = page.getByRole('list', { name: 'Workflow steps' });
    const stop = steps.getByRole('button', { name: 'Cancel running step' });
    if (!cancel) {
      await stop.evaluate((button) => button.addEventListener('keydown', () => {
        Reflect.set(window, 'workflowExitRecorded', true);
      }, { once: true }));
    }
    await stop.press('Enter');
    if (cancel) {
      await expect(steps.getByText('Script terminal closed. Effects unconfirmed')).toBeVisible();
      await expect(steps.getByRole('button', { name: 'Continue workflow' })).toBeVisible();
      expect(await closes(page)).toEqual([{ call: 'local_terminal', terminal: { kind: 'session', thread: THREAD, session: SESSION, command: { kind: 'close' } } }]);
      await page.reload();
      await openWorkflows(page);
      await expect(steps.getByText('Script terminal closed. Effects unconfirmed')).toBeVisible();
    } else {
      await expect(steps.getByText('Failed (exit 7)', { exact: true })).toBeVisible();
      expect(await closes(page)).toEqual([]);
    }
    await expect(steps.getByRole('button', { name: 'Cancel running step' })).toHaveCount(0);
  });
}

test('an older runner receives only the workflow capability check', async ({ context, page }) => {
  await install(context, false);
  await page.goto(`${HUB_ORIGIN}/code`);
  await openWorkflows(page);
  await expect(page.getByRole('complementary', { name: 'Thread details' }).getByRole('alert')).toHaveText('Workflows require a newer thread runner.');
  expect(await page.evaluate(() => Reflect.get(window, 'workflowRequests'))).toEqual([]);
});

async function installEvidence(context: BrowserContext, retained: boolean): Promise<void> {
  await context.addInitScript(({ thread, session, different, retained }) => {
    const attached: string[] = [];
    Reflect.set(window, 'workflowEvidenceAttached', attached);
    const terminal = (body: Record<string, unknown>) => Promise.resolve({ outcome: 'local_terminal', terminal: body });
    function resolveSession(call: NonNullable<NativeAction['terminal']>): Promise<unknown> | undefined {
      if (!retained || call.session !== session) return undefined;
      const command = call.command;
      if (command?.kind === 'attach' || command?.kind === 'resize') {
        attached.push(session);
        return terminal({ kind: 'ready' });
      }
      if (command?.kind === 'read') {
        const bytes = command.after === 0 ? [...new TextEncoder().encode('Workflow terminal evidence\r\n')] : [];
        return terminal({ kind: 'chunk', next: 1, bytes, skipped: false, ended: true });
      }
      return undefined;
    }
    Reflect.set(window, 'workflowEvidenceTerminal', (action: NativeAction) => {
      const call = action.terminal;
      if (call?.thread !== thread) return undefined;
      if (call.kind === 'list_session_history') return terminal({ kind: 'session_history', running: [], completed: [retained ? session : different] });
      if (call.kind === 'project_scripts' && call.action?.kind === 'status' && call.action.session === session) {
        return terminal({ kind: 'script_status', session, status: { kind: 'unconfirmed' } });
      }
      return call.kind === 'session' ? resolveSession(call) : undefined;
    });
  }, { thread: THREAD, session: SESSION, different: REVISION, retained });
}

for (const width of [720, 1440]) {
  test(`Needs you only links matching retained workflow output at ${String(width)}px`, async ({ context, page }) => {
    const retained = width === 720;
    await page.setViewportSize({ width, height: 860 });
    await install(context, true);
    await installEvidence(context, retained);
    await context.addInitScript(({ key, id, step, script, revision, session }) => localStorage.setItem(key, JSON.stringify({
      id, name: 'Check branch', steps: [{ id: step, draft: { name: 'Build source', script, revision }, state: { state: 'effects_unconfirmed', attempt: session, acknowledged: false } }],
    })), { key: KEY, id: THREAD, step: STEP, script: SCRIPT, revision: REVISION, session: SESSION });
    await page.goto(`${HUB_ORIGIN}/code`);
    await openDetails(page);
    const attention = page.getByRole('region', { name: 'Workflow steps that need you' });
    await expect(attention.getByText('Check branch · Effects unconfirmed')).toBeVisible();
    const output = attention.getByRole('button', { name: 'Open terminal output' });
    if (retained) {
      await openSecondaryTerminal(page, THREAD, ROOT);
      await openDetails(page);
      await output.press('Enter');
      await expect(page.getByRole('combobox', { name: 'Terminal repository' })).toHaveValue('primary');
      await expect.poll(() => page.evaluate(() => Reflect.get(window, 'workflowEvidenceAttached') as string[])).toContain(SESSION);
    } else {
      await expect(attention.getByText('Terminal output unavailable')).toBeVisible();
      await expect(output).toHaveCount(0);
    }
    await attention.getByRole('button', { name: 'Review Build source' }).press('Enter');
    const steps = page.getByRole('list', { name: 'Workflow steps' });
    await expect(steps.getByRole('button', { name: 'Continue workflow' })).toBeVisible();
    expect(await page.evaluate(() => (Reflect.get(window, 'workflowRequests') as NativeAction[]).filter((call) => call.workflow?.kind !== 'list' && call.workflow?.kind !== 'read'))).toEqual([]);
  });
}
