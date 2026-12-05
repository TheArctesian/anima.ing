import type { ViewScope } from '$lib/agent-threads/workspace/changes';
import type { PatchView } from './patch';

const MAX_CONTEXT_CHARS = 4000;

export function shareableHunk(view: PatchView, index: number): string | null {
  if (view.more !== 0 || view.lines[index]?.kind !== 'hunk') return null;
  let end = index + 1;
  for (const line of view.lines.slice(end)) {
    if (line.kind === 'hunk' || (line.kind === 'note' && line.text === 'Binary file')) break;
    end += 1;
  }
  const lines = view.lines.slice(index, end);
  const prefixes = { hunk: '', added: '+', removed: '-', same: ' ', note: '\\ ' } as const;
  const hunk = lines.map((line) => prefixes[line.kind] + line.text).join('\n');
  return hunk.length <= MAX_CONTEXT_CHARS ? hunk : null;
}

export function draftHunk(scope: ViewScope, path: string, hunk: string): string {
  const location = scope.scope === 'turn' ? `turn ${String(scope.turn)}` : 'thread';
  const fence = '`'.repeat(Math.max(2, ...Array.from(hunk.matchAll(/`+/g), ([ticks]) => ticks.length)) + 1);
  return `Diff from ${location}, ${JSON.stringify(path)}\n${fence}diff\n${hunk}\n${fence}`;
}
