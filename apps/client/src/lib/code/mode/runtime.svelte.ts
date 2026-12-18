import { cancelChat, changeModel, type ModelAction, type ModelRuntime } from '$lib/desktop/model-chat';

const pending = { download: 'Downloading', load: 'Loading', unload: 'Unloading' };
const complete = { download: 'Downloaded', load: 'Loaded', unload: 'Unloaded' };

/** Keep the request and its cancellation available when the picker reopens. */
export class RuntimeChanges {
  tracking = $state(false);
  #request = $state('');
  status = $state('');
  failed = $state(false);
  busy = $derived(this.#request !== '');

  constructor(private readonly origin: string, private readonly refresh: () => void) {}

  async run(runtime: ModelRuntime, action: ModelAction, model: string, confirmed = false): Promise<void> {
    if (this.busy || ((runtime === 'lmstudio' || action === 'download') && !confirmed)) return;
    const requestId = crypto.randomUUID();
    this.#request = requestId;
    this.failed = false;
    this.tracking = runtime === 'lmstudio';
    const unit = this.tracking ? ' · ' : ' · current layer ';
    const stopped = this.tracking ? 'Stopped tracking. LM Studio may still be working on ' : 'Cancelled request for ';
    const title = pending[action] + ' ' + model;
    this.status = title + '…';
    try {
      const done = await changeModel({ origin: this.origin, requestId, runtime, action, model, confirmed }, (percent) => {
        if (this.#request === requestId) this.status = title + unit + String(percent) + '%';
      });
      this.failed = false;
      this.status = done ? complete[action] + ' ' + model : stopped + model;
    } catch (error) {
      this.failed = true;
      this.status = typeof error === 'string' ? error : 'Could not reach the runtime on this computer.';
    } finally {
      this.#request = '';
      this.refresh();
    }
  }

  async cancel(): Promise<void> {
    const request = this.#request;
    if (!request) return;
    try {
      await cancelChat(request);
    } catch {
      if (this.#request === request) {
        this.failed = true;
        this.status = 'Could not cancel. Try again.';
      }
    }
  }
}
