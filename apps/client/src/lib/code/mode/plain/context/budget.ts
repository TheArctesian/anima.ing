import type { Message } from '../native';
import { FORMAT } from '../openui';
import type { Turn } from '../record';

export const bytes = (text: string): number => new TextEncoder().encode(text).length;
const SUMMARY_REQUEST = 'Recap our earlier conversation for reference.';
const MESSAGE_BYTES = 24;
const SUMMARY_OVERHEAD = bytes(SUMMARY_REQUEST) + MESSAGE_BYTES * 2;

export function exchanges(turns: readonly Turn[], summary: string): Message[] {
  const messages = turns.flatMap(({ prompt, answer }): Message[] => [
    { role: 'user', content: prompt },
    { role: 'assistant', content: answer },
  ]);
  if (summary) messages.unshift({ role: 'user', content: SUMMARY_REQUEST }, { role: 'assistant', content: summary });
  return messages;
}

export function historyCosts(turns: readonly Turn[]): number[] {
  return turns.map(({ prompt, answer }) => bytes(prompt) + bytes(answer) + MESSAGE_BYTES * 2);
}

interface Input {
  context?: number;
  system: string;
  prompt: string;
  images: number;
}

// Estimate two UTF-8 bytes per token, plus message framing and image patches.
// Leave a quarter for generation. Bound individual calls even with a very large advertised window.
export function budget(costs: readonly number[], input: Input) {
  const window = Math.min(input.context || 8192, 65_536);
  const capacity = Math.floor(window * 1.5) - bytes(FORMAT) - MESSAGE_BYTES;
  const system = input.system.trim() ? bytes(input.system) + MESSAGE_BYTES : 0;
  const room = capacity - system - bytes(input.prompt) - input.images * 2048;
  const total = costs.reduce((sum, cost) => sum + cost, 0);
  const limit = Math.min(4096, Math.floor(capacity / 4), room - SUMMARY_OVERHEAD);
  const chunk = capacity - limit - 384;
  const problem = 'This message exceeds the estimated context budget. Shorten the message, system prompt or attachments, or choose a larger context.';
  if (room >= total) return { count: 0, limit, chunk, problem: '' };
  if (limit < 128 || chunk < 128) return { count: 0, limit, chunk, problem };
  let remaining = room - limit - SUMMARY_OVERHEAD;
  let count = costs.length;
  while (count > 0) {
    remaining -= costs[count - 1] ?? 0;
    if (remaining < 0) break;
    count--;
  }
  return { count, limit, chunk, problem: '' };
}

export function passages(turns: readonly Turn[], size: number): string[] {
  const chunks: string[] = [];
  let part = '';
  let used = 0;
  for (const { prompt, answer } of turns) {
    for (const symbol of '\nUser: ' + prompt + '\nAssistant: ' + answer) {
      const width = symbol.length === 2 ? 4 : symbol.charCodeAt(0) < 128 ? 1 : symbol.charCodeAt(0) < 2048 ? 2 : 3;
      if (used + width > size) {
        chunks.push(part);
        part = '';
        used = 0;
      }
      part += symbol;
      used += width;
    }
  }
  if (part) chunks.push(part);
  return chunks;
}
