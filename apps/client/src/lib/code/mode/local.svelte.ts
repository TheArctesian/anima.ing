import { getContext, setContext } from 'svelte';
import { checkChatTools } from '$lib/desktop/model-chat';
import { CAN } from '../composer/draft';
import type { Catalogue, ModelsNotice, Model, Provider } from '../composer/picker/catalogue';
import { models } from './plain/native';

const LOCAL = Symbol('desktop local models');

export function provideLocal(origin: string, chat: (model: string) => void): void {
  setContext(LOCAL, new LocalPicker(origin, chat));
}

export function localPicker(): LocalPicker | undefined {
  return getContext<LocalPicker | undefined>(LOCAL);
}

class LocalPicker {
  #rows = $state.raw<readonly Model[]>([]);
  #notice = $state.raw<ModelsNotice>();
  #loading = false;

  constructor(readonly origin: string, private readonly chat: (model: string) => void) {}

  async refresh(): Promise<void> {
    if (this.#loading) return;
    this.#loading = true;
    this.#notice = { words: 'Loading local models…', failed: false };
    try {
      const { ids, problem } = await models(this.origin);
      this.#rows = ids.map((id) => ({
        id, label: id, provider: 'local', can: CAN, favourite: false, efforts: [], speeds: [], toggles: [],
        local: { chat: () => { this.chat(id); }, check: () => checkChatTools(this.origin, id) },
      }));
      this.#notice = ids.length ? undefined : { words: problem || 'Add a model in Hosting → Models, then retry.', failed: true };
    } catch {
      this.#rows = [];
      this.#notice = { words: 'Check the hub connection and register this computer for local models, then retry.', failed: true };
    } finally {
      this.#loading = false;
    }
  }

  extend(base: Catalogue): Catalogue {
    const provider: Provider = { id: 'local', name: 'Local', icon: 'laptop', can: CAN, ...(this.#notice && { notice: this.#notice }) };
    return { ...base, providers: [...base.providers, provider], models: [...base.models, ...this.#rows] };
  }
}
