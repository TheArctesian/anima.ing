import type { Attachment } from '../../attachments/attach';
import type { ContextCard } from '../../context/context';
import type { Model } from '../catalogue';

export interface CodeDraft {
  readonly prompt: string;
  readonly context: readonly ContextCard[];
  readonly attachments: readonly Pick<Attachment, 'kind' | 'size'>[];
}

const COMPLEX = /\b(?:architect(?:ure)?|refactor|redesign|migrat(?:e|ion)|debug|concurrency|multi[- ]file|race condition)\b/i;

function workload(draft: CodeDraft) {
  const text = draft.context.reduce((sum, card) => sum + card.source.text.length, draft.prompt.trim().length);
  const images = draft.attachments.filter(({ kind }) => kind === 'image').length;
  const files = draft.attachments.reduce((sum, file) => sum + (file.kind === 'text' ? file.size : 0), 0);
  // Rough draft budget only. Leave room for tools and output, without reading files or thread history.
  const tokens = Math.ceil((text + files) / 3) + images * 1024 + 1024;
  const complex = tokens >= 1536 || draft.context.length + draft.attachments.length > 1 || COMPLEX.test(draft.prompt);
  return { tokens, complex, vision: images > 0 };
}

function candidate(model: Model, task: ReturnType<typeof workload>) {
  if (model.provider !== 'local' || !model.can.can || !model.local?.check) return [];
  // Custom endpoints and remote routes stay manual, even when grouped under Local.
  if (!/^@(?:ollama|lmstudio)\//.test(model.id)) return [];
  const facts = model.local.facts;
  if (!facts?.capabilities.some((name) => name === 'tools' || name === 'tool_use')) return [];
  if (task.vision && !facts.capabilities.includes('vision')) return [];
  if (facts.fit === 'tight' || !facts.context || facts.context < task.tokens) return [];
  const ready = Boolean(facts.loaded || facts.fit === 'fits');
  const size = facts.bytes || 0;
  return [{ model, ready, size, context: facts.context, loaded: Boolean(facts.loaded) }];
}

/** Size is a proxy, never a quality guarantee. A suggestion still needs the runner's tool check. */
export function suggestLocal(draft: CodeDraft, models: readonly Model[]) {
  if (!draft.prompt.trim() && !draft.context.length && !draft.attachments.length) return undefined;
  const task = workload(draft);
  const candidates = models.flatMap((model) => candidate(model, task));
  const [best] = candidates.sort((a, b) =>
    Number(b.ready) - Number(a.ready) ||
    Number(b.size > 0) - Number(a.size > 0) ||
    (task.complex ? b.size - a.size : a.size - b.size) ||
    Number(b.loaded) - Number(a.loaded) || b.context - a.context,
  );
  if (!best) return undefined;
  const reason = task.complex ? 'Complex draft · prefer larger models' : 'Short draft · prefer smaller models';
  const fit = best.loaded ? 'loaded' : best.ready ? 'likely fits' : 'RAM fit unknown';
  return { model: best.model, reason: reason + ' · ' + fit };
}
