import type { NodeCodeApi } from '../api';
import type { Workspace } from '../receipts';
import type { NodeSession } from '../session.svelte';
import type { NodeDraft } from './selection.svelte';
import { transfer } from './transfer';

interface Prompt {
  api: NodeCodeApi;
  session: NodeSession;
  device: string;
  workspace: Workspace;
  thread: string | null;
  program: 'codex' | 'claude_code';
  draft: NodeDraft;
  mode: 'full_access' | 'accept_edits' | 'ask';
  model: string | null;
  signal: AbortSignal;
  progress: (message: string) => void;
  current: () => boolean;
}

// A refresh can replace the session while a file uploads or a terms dialog is open.
// Never build the action from the refreshed selection.
export async function submitPrompt(target: Prompt) {
  const { api, session, device, workspace, thread, program, draft, mode, model, signal, progress } = target;
  const prompt = draft.text;
  const files = draft.files.files;
  function unchanged() {
    return target.current() && draft.text === prompt && draft.files.files === files;
  }
  function check(uploaded = false) {
    signal.throwIfAborted();
    if (!unchanged()) {
      if (uploaded) throw new Error('The session changed during upload. The prompt was not sent. Check the destination and try again.');
      throw new Error('The session changed. Nothing was sent. Check the destination and try again.');
    }
  }
  check();
  if (thread || files.length) {
    progress('Checking agent terms…');
    await api.messageTerms({ device, program });
    check();
  }
  if (files.length) progress('Preparing files…');
  const upload = files.length ? await transfer({ ...target, current: unchanged }, files) : {};
  check(files.length > 0);
  const action = thread ? { call: 'send', thread, text: prompt, attachments: [], skills: [] }
    : { call: 'start', program, folder: '/home/agent/workspace', mode, model, effort: null, prompt, worktree: false };
  if (await session.send(device, workspace, { ...action, ...upload })) {
    const intent = session.intents.at(-1);
    if (intent) draft.queued(intent.request, prompt, files);
    draft.text = '';
    draft.files.clear();
  }
}
