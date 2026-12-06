interface Remembered {
  readonly port?: string;
  readonly preset?: string;
}

// Each app window gets its own map. A remembered address still needs an explicit open.
const kept = new Map<string, Remembered>();
const MAX_THREADS = 32;

export function rememberedPreview(thread: string): Remembered {
  return kept.get(thread) ?? {};
}

export function rememberPreview(thread: string, change: Remembered): void {
  const next = { ...rememberedPreview(thread), ...change };
  kept.delete(thread);
  kept.set(thread, next);
  const oldest = kept.keys().next().value;
  if (kept.size > MAX_THREADS && oldest !== undefined) kept.delete(oldest);
}
