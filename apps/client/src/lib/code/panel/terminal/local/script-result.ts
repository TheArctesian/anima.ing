import type { ScriptRunStatus } from '$lib/agent-threads/workspace/execution/project-scripts';
import type { TerminalReply } from '$lib/agent-threads/workspace/terminal';

const RECEIPT_POLL_MS = 200;
const RECEIPT_READS = 16;

/** The terminal may finish rendering before the runner durably records its result. */
export function observeScriptResult({ session, settled, read, update }: {
  session: string;
  settled: boolean;
  read: () => Promise<TerminalReply>;
  update: (status: ScriptRunStatus) => void;
}): () => void {
  let cancelled = false;
  let retry: ReturnType<typeof setTimeout> | undefined;
  let attempts = 0;
  async function observe(): Promise<void> {
    const reply = await read();
    if (cancelled) return;
    const status = reply.kind === 'script_status' && reply.session === session ? reply.status : { kind: 'unconfirmed' } as const;
    if (!settled || status.kind !== 'submitted') update(status);
    else if (++attempts < RECEIPT_READS) retry = setTimeout(() => void observe(), RECEIPT_POLL_MS);
    else update({ kind: 'unconfirmed' });
  }
  void observe();
  return () => {
    cancelled = true;
    clearTimeout(retry);
  };
}

export function scriptResultWords(status: ScriptRunStatus): string {
  switch (status.kind) {
    case 'submitted': return 'Script submitted.';
    case 'exited': return status.code === 0 ? 'Script finished successfully.' : `Script exited with code ${String(status.code)}.`;
    case 'closed': return 'Script terminal closed.';
    case 'revoked': return 'Worktree registration changed.';
    case 'unconfirmed': return 'Script result unconfirmed.';
  }
}
