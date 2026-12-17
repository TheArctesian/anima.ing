import { cancelChat, changeModel, type ModelAction } from '$lib/desktop/model-chat';

const pending = { download: 'Downloading', load: 'Loading', unload: 'Unloading' };
const complete = { download: 'Downloaded', load: 'Loaded', unload: 'Unloaded' };

/** Keep the request and its cancellation available when the picker reopens. */
export class Ollama {
  #request = $state('');
  status = $state('');
  failed = $state(false);
  busy = $derived(this.#request !== '');

  constructor(private readonly origin: string, private readonly refresh: () => void) {}

  async run(action: ModelAction, model: string, confirmed = false): Promise<void> {
    if (this.busy || (action === 'download' && !confirmed)) return;
    const requestId = crypto.randomUUID();
    this.#request = requestId;
    this.failed = false;
    const title = pending[action] + ' ' + model;
    this.status = title + '…';
    try {
      const done = await changeModel({ origin: this.origin, requestId, action, model, confirmed }, (percent) => {
        if (this.#request === requestId) this.status = title + ' · current layer ' + String(percent) + '%';
      });
      this.failed = false;
      this.status = done ? complete[action] + ' ' + model : 'Cancelled request for ' + model;
    } catch (error) {
      this.failed = true;
      this.status = typeof error === 'string' ? error : 'Could not reach Ollama on this computer.';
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
