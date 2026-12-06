export interface LocalPreviewOwner {
  readonly thread: string;
  readonly worktree: string;
}

interface Remembered {
  readonly port?: string;
  readonly preset?: string;
}

export function previewOwnerKey({ thread, worktree }: LocalPreviewOwner): string {
  return JSON.stringify([thread, worktree]);
}

// Each app window remembers only the last port and viewport of an exact registered worktree.
const kept = new Map<string, Remembered>();
const MAX_WORKTREES = 32;

export function rememberedPreview(owner: LocalPreviewOwner | undefined): Remembered {
  return owner === undefined ? {} : kept.get(previewOwnerKey(owner)) ?? {};
}

export function rememberPreview(owner: LocalPreviewOwner | undefined, change: Remembered): void {
  if (owner === undefined) return;
  const key = previewOwnerKey(owner);
  const next = { ...rememberedPreview(owner), ...change };
  kept.delete(key);
  kept.set(key, next);
  const oldest = kept.keys().next().value;
  if (kept.size > MAX_WORKTREES && oldest !== undefined) kept.delete(oldest);
}
