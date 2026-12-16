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

export async function models(origin: string): Promise<string[]> {
  return modelIds(await listChatModels(origin));
}

export function send(
  input: { readonly origin: string; readonly requestId: string; readonly model: string; readonly messages: readonly Message[] },
  receive: (text: string) => void,
  progress: (stage: string) => void,
): Promise<void> {
  return sendChat(input, receive, progress);
}

export const cancel = cancelChat;
