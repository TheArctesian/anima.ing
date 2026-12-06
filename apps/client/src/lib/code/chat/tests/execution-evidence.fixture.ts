import { expect } from 'vitest';
import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import { updateFrom } from '$lib/agent-threads/live/run';

const EVENTS = [
  { kind: 'tool_call', id: 'build', name: 'command', input: 'bun run build' },
  { kind: 'tool_output', id: 'build', output: '', failed: false },
  { kind: 'tool_call', id: 'test', name: 'command', input: 'bun test' },
  { kind: 'tool_output', id: 'test', output: 'One test failed', failed: true },
  { kind: 'tool_call', id: 'review', name: 'command', input: 'git diff --check' },
  { kind: 'tool_output_delta', id: 'review', text: 'Partial review output' },
  { kind: 'turn_ended', outcome: 'interrupted' },
];

export function replayExecution(live: LiveThreads, thread: string): void {
  for (const [index, event] of EVENTS.entries()) {
    const update = updateFrom({ thread, seq: index + 1, change: 'said', event });
    live.take(update ?? expect.fail('Invalid runner receipt fixture'));
  }
}
