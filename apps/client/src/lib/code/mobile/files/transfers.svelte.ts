import { onDestroy } from 'svelte';
import type { DraftFiles } from '../../nodes/files/selection.svelte';
import type { RecoveryScope } from '../remote/recovery';
import type { RemoteCodeApi } from '../api';
import { watchRemote } from '../remote/receipt.svelte';
import { commandWaiting } from '../remote/status';

export function transferStatus(scope: RecoveryScope) {
  let message = $state('');
  let live = true;
  onDestroy(() => { live = false; });
  return {
    get message() { return message; },
    take(draft: DraftFiles) {
      return { files: draft.files, active: () => live && scope.active, progress: (text: string) => { message = text; } };
    },
  };
}

export function holdFirst(scope: RecoveryScope, thread: string, request: string, text: string) {
  if (!scope.files.files.length) return;
  const draft = scope.conversations.native(thread);
  draft.queued(request, text, scope.files.files);
  scope.files.clear();
}

export function recoverFirst(scope: RecoveryScope, api: RemoteCodeApi, thread: string, restore: (text: string) => void) {
  const draft = scope.conversations.native(thread);
  const held = draft.held;
  if (!held) return;
  let live = true;
  let busy = false;
  async function check() {
    if (!held || busy || !live || draft.held !== held) return;
    busy = true;
    const authorized = await scope.authorize();
    const result = authorized.ok ? await api.command(held.request) : authorized;
    busy = false;
    if (!live || draft.held !== held || !result.ok || commandWaiting(result.value)) return;
    if (result.value.state !== 'recorded') {
      if (scope.draft(thread) || draft.files.files.length) return;
      restore(held.text);
      draft.files.files = held.files;
      draft.files.warning = 'The first message was not accepted. Review the attachments before sending again.';
    }
    draft.held = null;
  }
  void check();
  const remove = watchRemote(() => { void check(); });
  return () => { live = false; remove(); };
}
