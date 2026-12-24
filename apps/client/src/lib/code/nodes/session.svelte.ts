import type { NodeCodeApi } from './api';
import { continuationIntent, load, object, receipt, save, type Intent, type Receipt, type Workspace } from './receipts';

/** The storage of the browser; null when the browser refuses it. */
export function commandStorage(): Storage | null {
  try { return globalThis.localStorage ?? null; } catch { return null; }
}

/** Only routing identities survive reload; prompt and approval content never enters browser storage. */
export class NodeSession {
  intents = $state<Intent[]>([]);
  receipts = $state<Record<string, Receipt>>({});
  error = $state('');
  busy = $state(false);
  private reading = false;
  private checking = '';
  rejected = $state(false);
  constructor(private api: NodeCodeApi, private storage: Storage | null, private key: string) {
    this.intents = load(storage, key);
  }
  async refresh(active?: Intent): Promise<void> {
    if (this.reading) return;
    this.reading = true;
    try {
      const intents = active && !this.intents.some((item) => item.request === active.request) ? [...this.intents, active] : this.intents;
      let failed = '';
      for (const intent of intents) {
        const held = this.receipts[intent.request];
        if (held && ['completed','revoked','expired'].includes(held.state) && !(held.result?.outcome === 'started' && !held.hubThread)) continue;
        const result = await this.api.receipt(intent.request);
        if (!result.ok) { failed = result.error.message; break; }
        const value = result.value.managedCodeCommand;
        this.receipts[intent.request] = verifiedReceipt(intent, value);
      }
      if (!this.error || this.error === this.checking) this.error = failed;
      this.checking = failed;
    } finally { this.reading = false; }
  }
  async send(device: string, workspace: Workspace, action: Record<string, unknown>): Promise<boolean> {
    if (this.busy) return false;
    this.error = '';
    this.rejected = false;
    const intent: Intent = { request: crypto.randomUUID(), device, workspace: workspace.workspace, generation: workspace.generation, kind: String(action.call) };
    if (typeof action.thread === 'string') intent.thread = action.thread;
    if (['start','send'].includes(String(action.call)) && this.intents.some((item) => item.device === device && item.workspace === workspace.workspace && item.generation === workspace.generation && !['completed','revoked','expired'].includes(this.receipts[item.request]?.state ?? ''))) {
      this.error = 'Wait for the pending delivery before sending another prompt.';
      return false;
    }
    const retained = this.intents.filter((item) => !['completed','revoked','expired'].includes(this.receipts[item.request]?.state ?? ''));
    if (retained.length >= 32) { this.error = 'Resolve pending deliveries before sending more work.'; return false; }
    const next = [...this.intents];
    while (next.length >= 32) {
      const terminal = next.findIndex((item) => ['completed','revoked','expired'].includes(this.receipts[item.request]?.state ?? '') && !this.keepsThread(item));
      if (terminal < 0) { this.error = 'End an older session before opening more workspaces.'; return false; }
      next.splice(terminal, 1);
    }
    next.push(intent);
    if (!save(this.storage, this.key, next)) { this.error = 'Command recovery storage is unavailable. No command was sent.'; return false; }
    this.intents = next;
    this.busy = true;
    try {
      const result = await this.api.submit(device, intent.request, intent, action);
      if (!result.ok) {
        if (['CONFLICT', 'FORBIDDEN', 'UNAUTHENTICATED', 'VALIDATION', 'unserved'].includes(result.error.code)) {
          return this.reject(intent, result.error.message);
        }
        this.error = result.error.message + ' Check delivery before trying again.';
        this.checking = this.error;
        return false;
      }
      if (result.value.queueManagedCodeCommand !== intent.request) {
        this.error = 'The request ID did not match. Check delivery before trying again.';
        this.checking = this.error;
        return false;
      }
      this.receipts[intent.request] = { state: 'queued', result: null };
      return true;
    } finally { this.busy = false; }
  }
  // Only explicit pre-commit refusals release a new intent. Lost responses
  // keep their original identity until a receipt resolves delivery.
  private reject(intent: Intent, message: string): false {
    const kept = this.intents.filter((item) => item.request !== intent.request);
    this.error = message;
    if (save(this.storage, this.key, kept)) {
      this.intents = kept;
      this.rejected = true;
    }
    return false;
  }
  private keepsThread(intent: Intent): boolean {
    const result = this.receipts[intent.request]?.result;
    if (result?.outcome !== 'started') return false;
    const active = this.thread(intent.device, { workspace: intent.workspace, generation: intent.generation, enabled: true, ready: true });
    return active === result.thread;
  }
  hubThread(thread: string | null): string | null {
    if (!thread) return null;
    for (const value of Object.values(this.receipts)) {
      if (value.result?.outcome === 'started' && value.result.thread === thread) return value.hubThread ?? null;
    }
    return null;
  }
  private continuedThread(device: string, workspace: Workspace): string | null {
    const continued = continuationIntent(device, workspace);
    const automatic = continued && this.receipts[continued.request]?.result;
    return automatic?.outcome === 'started' ? automatic.thread : null;
  }
  thread(device: string, workspace: Workspace): string | null {
    if (workspace.session !== undefined) {
      if (!workspace.session || workspace.session.pending) return null;
      return workspace.session.request;
    }
    let thread = this.continuedThread(device, workspace);
    for (const intent of this.intents) {
      if (intent.device !== device || intent.workspace !== workspace.workspace || intent.generation !== workspace.generation) continue;
      const result = this.receipts[intent.request]?.result;
      if (result?.outcome === 'started') thread = result.thread;
      if (intent.kind === 'stop' && intent.thread === thread && result?.outcome === 'stopped') thread = null;
    }
    return thread;
  }
}

function verifiedReceipt(intent: Intent, value: unknown): Receipt {
  if (value === null) return { state: 'not-found', result: null };
  const row = object(value);
  if (row?.request === intent.request && row.device === intent.device && row.workspace === intent.workspace
      && row.generation === intent.generation) {
    const held = receipt(row);
    if (held) return held;
  }
  return { state: 'unresolved', result: null };
}
