import { ramFit, type RamFit } from './hardware/memory';

export interface ModelFacts {
  readonly fit?: RamFit;
  readonly availableRamBytes?: number;
  readonly runtime?: string;
  readonly bytes?: number;
  readonly loaded?: boolean;
  readonly context?: number;
  readonly maxContext?: number;
  readonly capabilities: readonly string[];
  readonly vram?: number;
  readonly residentBytes?: number;
}

function count(value: unknown): number | undefined {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : undefined;
}

function capabilities(caps: unknown): string[] {
  return Array.isArray(caps) ? caps.filter((c): c is string => typeof c === 'string') : [];
}

export function modelFacts(answer: unknown): Map<string, ModelFacts> {
  const facts = new Map<string, ModelFacts>();
  if (!answer || typeof answer !== 'object' || !('data' in answer) || !Array.isArray(answer.data)) return facts;
  const available = 'availableRamBytes' in answer ? count(answer.availableRamBytes) : undefined;
  for (const item of answer.data as Record<string, unknown>[]) {
    if (typeof item.id !== 'string') continue;
    const meta = item.anima as { contextLength?: number; capabilities?: unknown } | undefined;
    const caps = meta?.capabilities ?? item.capabilities;
    const fit = ramFit(item.id, item, available);
    facts.set(item.id, {
      fit,
      availableRamBytes: fit ? available : undefined,
      runtime: typeof item.runtime === 'string' ? item.runtime : undefined,
      bytes: count(item.bytes),
      loaded: typeof item.loaded === 'boolean' ? item.loaded : undefined,
      context: count(meta?.contextLength ?? item.context),
      maxContext: count(item.maxContext),
      capabilities: capabilities(caps),
      vram: count(item.vram),
      residentBytes: count(item.residentBytes),
    });
  }
  return facts;
}
