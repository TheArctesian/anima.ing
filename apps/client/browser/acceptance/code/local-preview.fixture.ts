import type { BrowserContext, Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

export const OWNER = '0190f000-0000-7000-8000-000000000071';
export const OTHER = '0190f000-0000-7000-8000-000000000072';
export const CHILD = '0190f000-0000-7000-8000-000000000073';
export const REPLACEMENT = '0190f000-0000-7000-8000-000000000074';
const ROOT = '/work/local-website';
const FIRST = 'first-preview-turn';
const SECOND = 'later-preview-turn';
const PNG = 'iVBORw0KGgoAAAANSUhEUgAAAIAAAABACAIAAABdtOgoAAAAxElEQVR4nO3RQQ2EAADEQKzw5YUNhKIBeyfiHpsmk1RB53jeL9153emO+UEA+4kAws0PAthPBBAOAAAA6eYHAewnAggHAACAdPODAPYTAYQDAABAuvlBAPuJAMIBAAAg3fwggP1EAOEAAACQbn4QwH4igHAAAABINz8IYD8RQDgAAACkmx8EsJ8IIBwAAADSzQ8C2E8EEA4AAADp5gcB7CcCCAcAAIB084MA9hMBhAMAAEC6+UEA+4kAwgEAACDd/OCf/QDd7AH/dsQFXAAAAABJRU5ErkJggg==';

interface RunnerAction {
  readonly call: string;
  readonly thread?: string;
  readonly source_turn?: string;
  readonly size?: number;
  readonly terminal?: { kind: string; thread: string; after?: number };
}

interface NativeRequest {
  readonly event?: string;
  readonly handler?: number;
  readonly tabId?: string;
  readonly url?: string;
  readonly deviceId?: string;
  readonly action?: RunnerAction;
}

interface Desktop {
  transformCallback(callback: (value: unknown) => void): number;
  invoke(name: string, args?: NativeRequest): Promise<unknown>;
}

export interface PreviewProof {
  opens: { owner: string | undefined; url: string | undefined }[];
  drafts: { call: string; thread: string | undefined }[];
  pending: (() => void) | undefined;
  terminalReads: number;
}

function row(id: string, title: string, folder: string) {
  return {
    id, title, folder, program: 'codex', mode: 'full_access', started: '@-20', state: 'idle',
    side_chat_capable: true, ended: null, session: null, open: [], local_terminal_capable: true,
    preview_files: true,
    workspace: { kind: 'worktree', top: folder, branch: 'test-preview' },
  };
}

export async function installPreviewRoute(context: BrowserContext): Promise<void> {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [row(OWNER, 'Local website', ROOT), row(OTHER, 'Other project', '/work/other')],
    listings: [{ thread: OWNER, title: 'Local website', started_by_anima: true, pinned: true }],
    updates: [
      { thread: OWNER, seq: 1, change: 'prompt', text: 'First preview', source: 'person' },
      { thread: OWNER, seq: 2, change: 'said', event: { kind: 'message', text: 'First local result.', parent: null } },
      { thread: OWNER, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: FIRST } },
      { thread: OWNER, seq: 4, change: 'prompt', text: 'Later preview', source: 'person' },
      { thread: OWNER, seq: 5, change: 'said', event: { kind: 'message', text: 'Later local result.', parent: null } },
      { thread: OWNER, seq: 6, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: SECOND } },
    ],
  });
  await context.addInitScript(() => {
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    // Simulate the macOS native bridge while retaining the browser engine under test.
    const agent = navigator.userAgent.replace(/\([^)]*\)/u, '(Macintosh; Intel Mac OS X 14_0)');
    Object.defineProperty(navigator, 'userAgent', { value: agent });
  });
  await (await installSyntheticHub(context)).signIn();
}

export async function redirectPreviewCalls(page: Page, output = 'Local test: http://localhost:4321/results?fixture=private\r\n$ '): Promise<void> {
  await redirectPreviewView(page);
  await redirectPreviewRunner(page, output);
}

async function redirectPreviewView(page: Page): Promise<void> {
  await page.evaluate((png) => {
    const desktop = Reflect.get(window, '__TAURI_INTERNALS__') as Desktop;
    const original = desktop.invoke.bind(desktop);
    const transform = desktop.transformCallback.bind(desktop);
    const handlers = new Map<number, (value: unknown) => void>();
    const proof: PreviewProof = { opens: [], drafts: [], pending: undefined, terminalReads: 0 };
    Reflect.set(window, 'previewProof', proof);
    let listener: number | undefined;
    let first = true;
    let currentUrl: string | undefined;

    desktop.transformCallback = (callback) => {
      const id = transform(callback);
      handlers.set(id, callback);
      return id;
    };

    function view(name: string, args?: NativeRequest): unknown {
      if (name === 'web_view_open') {
        currentUrl = args?.url;
        proof.opens.push({ owner: args?.deviceId, url: currentUrl });
        const callback = listener;
        if (callback !== undefined) {
          setTimeout(() => handlers.get(callback)?.({ event: 'web-view', id: callback, payload: {
            kind: 'LOADED', tabId: args?.tabId, url: currentUrl,
          } }), 30);
        }
      } else if (name === 'web_view_local_capture') {
        const frame = { png, url: currentUrl, width: 320, height: 200 };
        if (first) {
          first = false;
          return new Promise((resolve) => { proof.pending = () => resolve(frame); });
        }
        return frame;
      }
      return null;
    }

    desktop.invoke = (command, args) => {
      if (command === 'plugin:event|listen' && args?.event === 'web-view') listener = args.handler;
      if (command.startsWith('web_view_')) return Promise.resolve(view(command, args));
      return original(command, args);
    };
  }, PNG);
}

async function redirectPreviewRunner(page: Page, output: string): Promise<void> {
  const parent = row(OWNER, 'Local website', ROOT);
  const child = { ...row(CHILD, 'First inspection', ROOT), lineage: { parent: OWNER, source_turn: FIRST } };
  const replacement = { ...row(REPLACEMENT, 'Later inspection', ROOT), lineage: { parent: OWNER, source_turn: SECOND } };
  const other = row(OTHER, 'Other project', '/work/other');
  await page.evaluate(({ parent, child, replacement, other, output }) => {
    const desktop = Reflect.get(window, '__TAURI_INTERNALS__') as Desktop;
    const original = desktop.invoke.bind(desktop);
    const proof = Reflect.get(window, 'previewProof') as PreviewProof;
    let forked = false;
    const terminal = Array.from(new TextEncoder().encode(output));

    function runner(action: RunnerAction): unknown {
      if (action.call === 'side_chat') {
        const destination = [child, replacement].find(({ lineage }) => lineage.source_turn === action.source_turn);
        if (destination === undefined) return { outcome: 'refused', why: 'bad_value' };
        forked = true;
        return { outcome: 'started', thread: destination.id, folder: destination.folder };
      }
      if (action.call === 'list' && forked) {
        return { outcome: 'threads', threads: [parent, child, replacement, other].map((row) => ({ ...row, started: new Date().toISOString() })) };
      }
      if (action.call === 'attach' || action.call === 'send') {
        proof.drafts.push({ call: action.call, thread: action.thread });
        return { outcome: 'attached', id: `fake-preview-${String(proof.drafts.length)}`, received: action.size };
      }
      const request = action.call === 'local_terminal' ? action.terminal : undefined;
      if (request === undefined) return undefined;
      const bytes = request.thread === parent.id ? terminal : [];
      if (request.kind === 'read') proof.terminalReads += 1;
      const response = request.kind === 'read'
        ? { kind: 'chunk', bytes: request.after === 0 ? bytes : [], next: bytes.length, skipped: false, ended: false }
        : { kind: 'ready' };
      return { outcome: 'local_terminal', terminal: response };
    }

    desktop.invoke = (command, args) => {
      if (command === 'agent_runner_call' && args?.action !== undefined) {
        const result = runner(args.action);
        if (result !== undefined) return Promise.resolve(result);
      }
      return original(command, args);
    };
  }, { parent, child, replacement, other, output });
}
