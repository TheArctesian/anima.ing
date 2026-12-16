import { draftStorage } from '$lib/hub/hub';
import { NodeDraft } from '../../nodes/files/selection.svelte';
import type { RecoveryScope } from '../remote/recovery';

interface Message {
  key: string;
  text: string;
  count: number;
  held?: { request: string; text: string; count: number };
}
interface Snapshot {
  drafts: [string, string][];
  target: string | null;
  count: number;
  messages: Message[];
}

export function snapshot(scope: RecoveryScope) {
  const files = [...scope.files.files];
  const messages: Message[] = [];
  for (const [key, draft] of scope.conversations.drafts) {
    const { text, held } = draft;
    if (!text && !draft.files.files.length && !held) continue;
    const message: Message = { key, text, count: draft.files.files.length };
    files.push(...draft.files.files);
    if (held) {
      message.held = { request: held.request, text: held.text, count: held.files.length };
      files.push(...held.files);
    }
    messages.push(message);
  }
  const drafts = [...scope.drafts];
  const data: Snapshot = { drafts, target: scope.target, count: scope.files.files.length, messages };
  return { text: drafts.length || files.length || messages.length ? JSON.stringify(data) : '', files };
}

export function restore(scope: RecoveryScope, saved: { text: string; files: File[] }) {
  if (!scope.active) return;
  const data = JSON.parse(saved.text) as Snapshot;
  const files = [...saved.files];
  const first = files.splice(0, data.count);
  const drafts = data.messages.map(({ key, text, count, held }) => {
    const draft = new NodeDraft();
    draft.text = text;
    draft.files.files = files.splice(0, count);
    if (held) draft.queued(held.request, held.text, files.splice(0, held.count));
    return { key, draft };
  });
  if (files.length) throw new Error('Unexpected draft files');
  for (const { key, draft } of drafts) scope.conversations.drafts.set(key, draft);
  for (const [key, text] of data.drafts) scope.saveDraft(key, text);
  if (data.target) scope.rememberTarget(data.target);
  scope.files.files = first;
}

/** Only called from the signed-in mobile shell after checking the live account. */
export function checkpoint(scope: RecoveryScope, warn: (message: string) => void) {
  const storage = draftStorage(scope.key('launch'), indexedDB);
  const failed = () => warn('Draft recovery is unavailable. Keep Code open until you send.');
  let previous: ReturnType<typeof snapshot> | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let next: ReturnType<typeof snapshot> | undefined;
  function flush() {
    clearTimeout(timer);
    if (!next) return;
    const { text, files } = next;
    next = undefined;
    void storage.save(text, files).then(() => warn(''), failed);
  }
  return {
    async load() {
      try {
        const saved = await storage.read();
        if (saved) restore(scope, saved);
        previous = snapshot(scope);
      } catch { failed(); }
    },
    changed() {
      const current = snapshot(scope);
      if (previous?.text === current.text && current.files.every((file, index) => file === previous?.files[index])) return;
      previous = current;
      next = current;
      clearTimeout(timer);
      if (!next.text) flush();
      else timer = setTimeout(flush, 250);
    },
    flush,
    forget() {
      next = { text: '', files: [] };
      flush();
    },
  };
}
