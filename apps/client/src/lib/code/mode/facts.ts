export interface ModelFacts {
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

export function modelFacts(answer: unknown): Map<string, ModelFacts> {
  const facts = new Map<string, ModelFacts>();
  if (!answer || typeof answer !== 'object' || !('data' in answer) || !Array.isArray(answer.data)) return facts;
  for (const item of answer.data as Record<string, unknown>[]) {
    if (typeof item.id !== 'string') continue;
    const meta = item.anima as { contextLength?: number; capabilities?: unknown } | undefined;
    const caps = meta?.capabilities ?? item.capabilities;
    facts.set(item.id, {
      runtime: typeof item.runtime === 'string' ? item.runtime : undefined,
      bytes: count(item.bytes),
      loaded: typeof item.loaded === 'boolean' ? item.loaded : undefined,
      context: count(meta?.contextLength ?? item.context),
      maxContext: count(item.maxContext),
      capabilities: Array.isArray(caps) ? caps.filter((c): c is string => typeof c === 'string') : [],
      vram: count(item.vram),
      residentBytes: count(item.residentBytes),
    });
  }
  return facts;
}
