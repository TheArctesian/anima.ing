import { getContext, setContext } from 'svelte';
import { checkChatTools } from '$lib/desktop/model-chat';
import { CAN } from '../composer/draft';
import type { Catalogue, ModelsNotice, Model, Provider } from '../composer/picker/catalogue';
import { RuntimeChanges } from './runtime.svelte';
import { models } from './plain/native';

const LOCAL = Symbol('desktop local models');

export function provideLocal(origin: string, chat: (model: string) => void): void {
  setContext(LOCAL, new LocalPicker(origin, chat));
}

export function localPicker(): LocalPicker | undefined {
  return getContext<LocalPicker | undefined>(LOCAL);
}

export function localRows(result: Awaited<ReturnType<typeof models>>, chat: (model: string) => void, codeOrigin?: string): Model[] {
  return result.ids.map((id) => ({
    id, label: id, provider: 'local', can: CAN, favourite: false, efforts: [], speeds: [], toggles: [],
    subLabel: result.info?.get(id) ?? 'Anima',
    local: {
      facts: result.facts?.get(id),
      chat: () => { chat(id); },
      check: codeOrigin ? (codex) => checkChatTools(codeOrigin, id, codex) : undefined,
    },
  }));
}

class LocalPicker {
  #rows = $state.raw<readonly Model[]>([]);
  #notice = $state.raw<ModelsNotice>();
  #loading = false;

  revision = $state(0);
  readonly changes: RuntimeChanges;
  #again = false;

  constructor(readonly origin: string, private readonly chat: (model: string) => void) {
    this.changes = new RuntimeChanges(origin, () => {
      this.revision++;
      if (this.#loading) this.#again = true;
      else void this.refresh();
    });
  }

  async refresh(): Promise<void> {
    if (this.#loading) return;
    this.#loading = true;
    this.#notice = { words: 'Loading local models…', failed: false };
    try {
      const result = await models(this.origin);
      const { ids, problem } = result;
      this.#rows = localRows(result, this.chat, this.origin);
      this.#notice = ids.length ? undefined : { words: problem || 'Start Ollama or LM Studio, or add a model in Hosting → Models.', failed: true };
    } catch {
      this.#rows = [];
      this.#notice = { words: 'Check the hub connection and register this computer for local models, then retry.', failed: true };
    } finally {
      this.#loading = false;
      if (this.#again) {
        this.#again = false;
        void this.refresh();
      }
    }
  }

  facts(model: string | null) {
    return this.#rows.find((row) => row.id === model)?.local?.facts;
  }

  running(base: Catalogue): Catalogue {
    const rows = this.#rows;
    const notice = this.#notice;
    const providers = notice ? base.providers.map((provider) => ({ ...provider, notice })) : base.providers;
    return { ...base, providers, models: [...rows, ...base.models.filter((m) => !rows.some(({ id }) => id === m.id))] };
  }

  extend(base: Catalogue): Catalogue {
    const provider: Provider = { id: 'local', name: 'Local', icon: 'laptop', can: CAN, ...(this.#notice && { notice: this.#notice }) };
    return { ...base, providers: [...base.providers, provider], models: [...base.models, ...this.#rows] };
  }
}
