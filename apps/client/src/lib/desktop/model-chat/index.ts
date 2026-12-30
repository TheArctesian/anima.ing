import { Channel, invoke } from '@tauri-apps/api/core';

interface ChatInput {
  readonly origin: string;
  readonly model: string;
  readonly requestId: string;
  readonly temperature?: number;
  readonly images?: readonly string[];
  readonly messages: readonly { readonly role: 'system' | 'user' | 'assistant'; readonly content: string }[];
}

export function listChatModels(origin: string): Promise<unknown> {
  return invoke('model_chat_models', { origin });
}

/** The models that the person can use through a sign-in of their own on this computer. */
export function listChatAccounts(): Promise<unknown> {
  return invoke('model_chat_accounts');
}

export async function checkChatTools(origin: string, checkModel: string, codex = false): Promise<boolean> {
  const result: unknown = await invoke('model_chat_models', { origin, checkModel, codex });
  return typeof result === 'object' && result !== null && 'tools' in result && result.tools === true;
}

export function sendChat(input: ChatInput, onText: (text: string) => void, onProgress: (stage: string) => void): Promise<void> {
  const onEvent = new Channel<unknown>();
  onEvent.onmessage = (event) => {
    if (typeof event !== 'object' || event === null) return;
    if ('text' in event && typeof event.text === 'string') onText(event.text);
    if ('progress' in event && typeof event.progress === 'string') onProgress(event.progress);
  };
  return invoke('model_chat_send', { input, onEvent });
}

export function cancelChat(requestId: string): Promise<void> {
  return invoke('model_chat_cancel', { requestId });
}

export type ModelAction = 'download' | 'load' | 'unload' | 'delete';

export type ModelRuntime = 'ollama' | 'lmstudio';

interface ModelChange {
  readonly runtime: ModelRuntime;
  readonly origin: string;
  readonly requestId: string;
  readonly action: ModelAction;
  readonly model: string;
  readonly confirmed: boolean;
}

/** False means the desktop cancelled this request. */
export function changeModel(input: ModelChange, progress: (percent: number) => void): Promise<boolean> {
  const onEvent = new Channel<number>();
  onEvent.onmessage = progress;
  return invoke('model_chat_manage', { input, onEvent });
}
