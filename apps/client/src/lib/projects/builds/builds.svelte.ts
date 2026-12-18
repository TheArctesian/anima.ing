import type { BuildInput, BuildReceipt, SourceBuildApi } from './api';
import { finished, identity, limit, load, save, type BuildIntent } from './records';

const definiteRefusal = new Set(['VALIDATION', 'CONFLICT', 'FORBIDDEN', 'UNAUTHENTICATED', 'NOT_FOUND', 'unserved']);
const uncertain = 'Check build history. The job may still run. Forgetting the local request does not cancel it.';
const states = new Set(['queued', 'claimed', 'preparing', 'running', 'finishing', 'done', 'stopped', 'failed']);

function valid(receipt: BuildReceipt | null | undefined): receipt is BuildReceipt {
  return receipt !== null && receipt !== undefined && identity(receipt.id) && states.has(receipt.state)
    && Number.isSafeInteger(receipt.attempt) && receipt.attempt >= 0;
}

export function browserStorage(): Storage | null {
  try { return globalThis.localStorage ?? null; }
  catch { return null; }
}

export class SourceBuilds {
  requests = $state<BuildIntent[]>([]);
  receipts = $state<Record<string, BuildReceipt | undefined>>({});
  recovered = $state('');
  unresolved = $state('');
  unavailable = $state<Record<string, boolean>>({});
  sending = $state(false);
  error = $state('');
  private reading = false;
  private epoch = 0;
  private operator = '';
  private key = '';

  constructor(private api: SourceBuildApi, private storage: Storage | null, private project: string,
    private belongs: (repository: string) => boolean) {}

  clear(): void {
    this.epoch++;
    this.key = '';
    this.operator = '';
    this.requests = [];
    this.recovered = '';
    this.unresolved = '';
    this.receipts = {};
    this.unavailable = {};
    this.error = '';
  }

  // Use a live, input-free read before looking up any locally saved source.
  // Older origin/project records have no operator binding and stay untouched.
  async restore(): Promise<boolean> {
    const epoch = this.epoch;
    const answer = await this.api.me();
    if (epoch !== this.epoch) return false;
    const operator = answer.ok ? answer.value?.id : undefined;
    if (!identity(operator) || (this.operator && this.operator !== operator)) {
      this.clear();
      return false;
    }
    if (!this.operator) {
      this.operator = operator;
      this.key = `anima-source-builds:v2:${this.api.origin}:${operator}:${this.project}`;
    }
    this.requests = this.requests.filter((entry) => this.belongs(entry.input.repository));
    if (this.requests.length === 0) this.reload();
    return true;
  }

  private reload(): void {
    this.requests = (load(this.storage, this.key) ?? []).filter((entry) => this.belongs(entry.input.repository));
  }

  // Merge with storage on every write. A temporarily absent repository may
  // still own an unresolved request. Only confirmed history can be evicted.
  private persist(request: string, entry?: BuildIntent): boolean {
    const saved = load(this.storage, this.key);
    if (!saved) return false;
    const others = saved.filter((row) => row.input.request !== request);
    const next = entry ? [entry, ...others] : others;
    if (next.length > limit) {
      const index = next.findLastIndex((row) => row.job !== null);
      if (index === -1) return false;
      next.splice(index, 1);
    }
    if (!save(this.storage, this.key, next)) return false;
    this.reload();
    return true;
  }

  async start(selection: Omit<BuildInput, 'request'>, current: () => boolean): Promise<boolean> {
    if (this.sending) return false;
    this.sending = true;
    this.error = '';
    try {
      const epoch = this.epoch;
      if (!await this.restore() || epoch !== this.epoch) {
        this.error = 'Sign in to the Hub to save a source build request.';
        return false;
      }
      if (!current()) {
        this.error = 'The build selection changed. Review the current inputs before queueing.';
        return false;
      }
      this.reload();
      if (!this.belongs(selection.repository) || this.requests.some((entry) => entry.job === null)) return false;
      const entry = { input: { ...selection, request: crypto.randomUUID() }, job: null };
      if (!this.persist(entry.input.request, entry)) {
        this.error = 'The request could not be saved. Check local storage and unresolved requests.';
        return false;
      }
      const result = await this.api.queue(entry.input);
      if (epoch !== this.epoch || !await this.restore() || epoch !== this.epoch) return false;
      if (!result.ok) {
        if (definiteRefusal.has(result.error.code)) {
          this.persist(entry.input.request);
          this.error = result.error.message;
        } else {
          this.error = 'Build submission could not be confirmed. Recover the original request.';
        }
        return false;
      }
      const receipt = result.value.queueSourceBuild;
      if (!valid(receipt)) {
        this.error = 'The Hub returned an unreadable build receipt. Recover the original request.';
        return false;
      }
      this.remember(entry, receipt);
      return true;
    } finally { this.sending = false; }
  }

  private unknown(request: string, code?: string): false {
    if (code === 'FORBIDDEN' || code === 'UNAUTHENTICATED') this.clear();
    else this.unresolved = request;
    this.error = uncertain;
    return false;
  }

  async recover(entry: BuildIntent): Promise<boolean> {
    if (this.sending || entry.job !== null || !this.requests.includes(entry)) return false;
    this.sending = true;
    this.error = '';
    try {
      const epoch = this.epoch;
      if (!await this.restore() || epoch !== this.epoch || !this.belongs(entry.input.repository)) return false;
      this.unresolved = '';
      const result = await this.api.recover(entry.input);
      if (epoch !== this.epoch) return false;
      if (!this.belongs(entry.input.repository)) {
        this.reload();
        return false;
      }
      if (result.ok && result.value.me?.id !== this.operator) {
        this.clear();
        return false;
      }
      const receipt = result.ok ? result.value.sourceBuildRecovery : null;
      if (!valid(receipt)) return this.unknown(entry.input.request, result.ok ? undefined : result.error.code);
      this.unresolved = '';
      this.recovered = receipt.id;
      this.remember(entry, receipt);
      return true;
    } finally { this.sending = false; }
  }

  forget(entry: BuildIntent): void {
    if (this.sending || this.unresolved !== entry.input.request || !this.requests.includes(entry)) return;
    if (!this.persist(entry.input.request)) {
      this.error = 'The local request could not be removed. The job may still run.';
      return;
    }
    this.error = '';
    this.unresolved = '';
  }

  private remember(entry: BuildIntent, receipt: BuildReceipt): void {
    this.receipts[receipt.id] = receipt;
    if (!this.persist(entry.input.request, { ...entry, job: receipt.id })) {
      this.error = 'The build was queued. The original request remains available for recovery.';
      return;
    }
  }

  private observe(job: string, receipt?: BuildReceipt | null): void {
    const observed = valid(receipt) && receipt.id === job ? receipt : undefined;
    this.unavailable[job] = !observed;
    this.receipts[job] = observed;
  }

  async refresh(only?: string): Promise<void> {
    if (this.reading || this.requests.length === 0) return;
    this.reading = true;
    try {
      const epoch = this.epoch;
      if (!await this.restore() || epoch !== this.epoch) return;
      for (const { job } of this.requests) {
        if (!job || (only && only !== job) || finished(this.receipts[job])) continue;
        const result = await this.api.status(job);
        if (epoch !== this.epoch) return;
        if (result.ok && result.value.me?.id !== this.operator) return this.clear();
        const receipt = result.ok ? result.value.sourceBuild : null;
        this.observe(job, receipt);
      }
    } finally { this.reading = false; }
  }
}
