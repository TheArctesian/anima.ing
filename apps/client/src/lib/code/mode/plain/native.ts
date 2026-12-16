import { FORMAT } from './openui';
import { MAX_MODEL } from './record';
import { cancelChat, listChatModels, sendChat } from '$lib/desktop/model-chat';

export interface Message {
  readonly role: 'user' | 'assistant';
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

export async function models(origin: string, discover?: Discover): Promise<{ ids: string[]; problem: string }> {
  try {
    return { ids: modelIds(await listChatModels(origin)), problem: '' };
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
  input: { readonly origin: string; readonly requestId: string; readonly model: string; readonly messages: readonly Message[] },
  receive: (text: string) => void,
  progress: (stage: string) => void,
): Promise<void> {
  const messages = input.messages.map((message, index) => index === 0 && message.role === 'user'
    ? { ...message, content: FORMAT + message.content } : message);
  return sendChat({ ...input, messages }, receive, progress);
}

export const cancel = cancelChat;
