import { invoke } from '@tauri-apps/api/core';
import type { ConnectionReport } from '$lib/mcp/agents/connection';

const FAILURES = ['signed_out', 'unavailable', 'failed', 'invalid_protocol', 'timed_out'];

export async function checkConnection(): Promise<ConnectionReport> {
  const answer: unknown = await invoke('mcp_agents_check');
  if (typeof answer !== 'object' || answer === null || !('state' in answer)) throw new Error('Invalid MCP check');
  if (answer.state === 'ready' && 'tools' in answer && typeof answer.tools === 'number' && Number.isSafeInteger(answer.tools) && answer.tools >= 0) {
    return { state: 'ready', tools: answer.tools };
  }
  if (typeof answer.state === 'string' && FAILURES.includes(answer.state)) {
    return { state: answer.state as Exclude<ConnectionReport['state'], 'ready'> };
  }
  throw new Error('Invalid MCP check');
}

