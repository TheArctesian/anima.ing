import type { Said } from '../run';

type Fields = Record<string, unknown>;

function isRecord(value: unknown): value is Fields {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function str(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

function pathsFrom(value: unknown): string[] {
  if (!Array.isArray(value)) return [];
  return (value as unknown[]).slice(0, 32).filter((path): path is string => typeof path === 'string' && path.length <= 4096);
}

function toolSaidFrom(value: Fields): Said | null {
  const text = str(value.text);
  const id = str(value.id);
  switch (value.kind) {
    case 'tool_call': {
      const name = str(value.name);
      const input = str(value.input);
      return id === null || name === null || input === null ? null : { kind: 'tool_call', id, name, input };
    }
    case 'tool_output_delta':
      return id === null || text === null ? null : { kind: 'tool_output_delta', id, text };
    case 'tool_output': {
      const output = str(value.output);
      const changedPaths = value.failed === false ? pathsFrom(value.changed_paths) : [];
      return id === null || output === null ? null : { kind: 'tool_output', id, output, failed: value.failed === true, ...(changedPaths.length === 0 ? {} : { changedPaths }) };
    }
    default:
      return null;
  }
}

export function saidFrom(value: unknown): Said | null {
  if (!isRecord(value)) return null;
  const text = str(value.text);
  switch (value.kind) {
    case 'text_delta':
    case 'notice':
      return text === null ? null : { kind: value.kind, text };
    case 'message':
      return text === null || value.parent !== null ? null : { kind: 'message', text };
    case 'turn_ended': {
      const outcome = str(value.outcome);
      const source = outcome === 'completed' ? str(value.source_turn) : null;
      return outcome === null ? null : { kind: 'turn_ended', outcome, detail: str(value.detail), ...(source?.trim() ? { sourceTurn: source } : {}) };
    }
    default:
      return toolSaidFrom(value);
  }
}
