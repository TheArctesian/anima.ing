import { invoke } from '@tauri-apps/api/core';

export type PortRequest =
  | { action: 'read' }
  | { action: 'add'; port: number; confirmed: true; key?: string }
  | { action: 'remove'; port: number };

export interface Ports {
  readonly authenticated: readonly number[];
  readonly saved: readonly number[];
  readonly environment: readonly number[];
}

function valid(value: unknown): value is number[] {
  return Array.isArray(value) && value.length <= 8 && value.every(
    (port: unknown) => typeof port === 'number' && Number.isInteger(port) && port >= 1024 && port <= 65535 && port !== 1234 && port !== 11434,
  );
}

export async function endpoints(origin: string, input: PortRequest): Promise<Ports> {
  const reply: unknown = await invoke('model_chat_endpoints', { origin, input });
  if (typeof reply !== 'object' || reply === null || !('saved' in reply) || !('environment' in reply)
    || !valid(reply.saved) || !valid(reply.environment)) throw new Error('Invalid local model settings.');
  const authenticated = 'authenticated' in reply ? reply.authenticated : [];
  if (!valid(authenticated)) throw new Error('Invalid local model settings.');
  return { saved: reply.saved, environment: reply.environment, authenticated };
}
