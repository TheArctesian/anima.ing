import { modelFacts, type ModelFacts } from '../facts';
import { fitLabel, memoryEstimate, memoryUsage } from '../hardware/memory';
import { FORMAT } from './openui';
import { MAX_MODEL } from './record';
import { cancelChat, listChatModels, sendChat } from '$lib/desktop/model-chat';

export interface Message {
  readonly role: 'system' | 'user' | 'assistant';
  readonly content: string;
}

function modelIds(answer: unknown): string[] {
  if (typeof answer !== 'object' || answer === null || !('data' in answer) || !Array.isArray(answer.data)) {
    throw new Error('The model list was incomplete.');
  }
  const ids = new Set<string>();
  for (const entry of answer.data as unknown[]) {
    if (typeof entry !== 'object' || entry === null || !('id' in entry) || typeof entry.id !== 'string' || entry.id.trim() === '' || entry.id.length > MAX_MODEL) {
      throw new Error('The model list was incomplete.');
    }
    ids.add(entry.id);
  }
  return [...ids];
}

export type Discover = () => Promise<readonly { id: string }[]>;

function explain(error: unknown): string {
  switch (error) {
    case 'Register the model address for this hub first.':
      return 'Enrol this computer with the selected hub, then refresh models to register Chat automatically.';
    case 'Sign in to register this computer for Chat.':
      return 'Sign in to this hub on the desktop, then refresh models.';
    case 'The hub did not allow first-time model registration.':
      return 'Automatic registration was unavailable. Check enrolment and prior access. Chat cannot restore revoked access.';
    case 'The operating system key store could not access the model-address credential.':
      return 'Unlock the system key store and refresh models.';
    case 'The hub does not answer.':
      return 'Check the hub connection and model registration, then refresh models.';
    default:
      return 'Could not load local models for this hub. Check the connection and refresh models.';
  }
}

function capabilities(value: unknown): string[] {
  return Array.isArray(value) ? value.filter((s): s is string => typeof s === 'string') : [];
}

function hubDetails(anima: object): string {
  const meta = anima as { contextLength?: number; capabilities?: string[]; variants?: { sizeBytes?: string; copies?: { load?: string }[] }[] };
  const variants = Array.isArray(meta.variants) ? meta.variants : [];
  const sizes = variants.map((v) => Number(v.sizeBytes)).filter((n) => Number.isFinite(n) && n > 0);
  const loads = variants.flatMap((v) => v.copies?.map((c) => c.load) ?? []);
  const loaded = loads.includes('ready') || loads.includes('active');
  const status = loaded ? 'Loaded' : loads.includes('loading') ? 'Loading' : '';
  const context = meta.contextLength ? meta.contextLength.toLocaleString() + ' tokens' : '';
  return ['Anima', status, context, memoryEstimate(sizes, meta.contextLength), ...capabilities(meta.capabilities)].filter(Boolean).join(' · ');
}

function details(answer: unknown, facts: Map<string, ModelFacts>): Map<string, string> {
  const result = new Map<string, string>();
  if (!answer || typeof answer !== 'object' || !('data' in answer) || !Array.isArray(answer.data)) return result;
  for (const item of answer.data as Record<string, unknown>[]) {
    if (typeof item.id !== 'string') continue;
    if (item.anima && typeof item.anima === 'object') {
      result.set(item.id, hubDetails(item.anima));
      continue;
    }
    if (typeof item.runtime !== 'string') continue;
    const info = [item.runtime];
    if (typeof item.loaded === 'boolean') info.push(item.loaded ? 'Loaded' : 'Not loaded');
    const model = facts.get(item.id);
    if (model?.fit) info.push(fitLabel(model.fit, model.availableRamBytes));
    if (typeof item.context === 'number') info.push(item.context.toLocaleString() + ' tokens');
    info.push(...memoryUsage(item), memoryEstimate([item.bytes], item.context));
    info.push(...capabilities(item.capabilities));
    result.set(item.id, info.join(' · '));
  }
  return result;
}

export async function models(origin: string, discover?: Discover): Promise<{ ids: string[]; problem: string; info?: Map<string, string>; facts?: Map<string, ModelFacts> }> {
  try {
    const answer = await listChatModels(origin);
    const ids = modelIds(answer);
    const facts = modelFacts(answer);
    return { ids, problem: '', info: details(answer, facts), facts };
  } catch (error) {
    const problem = explain(error);
    if (!discover) return { ids: [], problem };
    try {
      const ids = modelIds({ data: await discover() });
      return { ids, problem: ids.length ? 'Showing hub models only. ' + problem : problem };
    } catch {
      return { ids: [], problem };
    }
  }
}

export function send(
  input: { readonly origin: string; readonly requestId: string; readonly model: string; readonly temperature?: number; readonly images?: readonly string[]; readonly messages: readonly Message[] },
  receive: (text: string) => void,
  progress: (stage: string) => void,
): Promise<void> {
  const firstUser = input.messages.findIndex(({ role }) => role === 'user');
  const messages = input.messages.map((message, index) => index === firstUser
    ? { ...message, content: FORMAT + message.content } : message);
  return sendChat({ ...input, messages }, receive, progress);
}

export const cancel = cancelChat;
