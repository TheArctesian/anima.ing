import { SvelteMap } from 'svelte/reactivity';
import type { RunRow } from '$lib/agent-threads/live/run';
import type { Server } from '../../details/model';
import type { LocalPreviewObservation } from '../../panel/browser/embedded/observations';

export interface LocalPreviewOwner {
  readonly thread: string;
  readonly worktree: string;
}

export interface LocalPreviewOpening extends LocalPreviewOwner {
  readonly port?: string | undefined;
  readonly openPort?: number | undefined;
}

const MOST_WORKTREES = 24;
const MOST_ENDPOINTS = 12;

export function localPreviewOwner(thread: string | null, row: RunRow | undefined): LocalPreviewOwner | undefined {
  if (row?.id !== thread || !row.localTerminalCapable || row.lineage != null || row.workspace?.kind !== 'worktree') return undefined;
  return { thread, worktree: row.workspace.top };
}

function samePreviewOwner(opening: LocalPreviewOwner | null, owner: LocalPreviewOwner | undefined): boolean {
  return opening !== null && owner !== undefined && opening.thread === owner.thread && opening.worktree === owner.worktree;
}

function ownerKey(owner: LocalPreviewOwner): string {
  return JSON.stringify([owner.thread, owner.worktree]);
}

/** A window's last observed local preview outcomes, kept by exact registered thread and worktree. */
export class LocalPreviewEndpoints {
  readonly #worktrees = new SvelteMap<string, readonly Server[]>();

  for(owner: LocalPreviewOwner | undefined): readonly Server[] {
    return owner === undefined ? [] : this.#worktrees.get(ownerKey(owner)) ?? [];
  }

  workspace(opening: LocalPreviewOpening | null, owner: LocalPreviewOwner | undefined): { open: boolean; servers: readonly Server[] } {
    return { open: samePreviewOwner(opening, owner), servers: this.for(owner) };
  }

  observe(owner: LocalPreviewOwner, { port, phase }: LocalPreviewObservation): void {
    if (!Number.isInteger(port) || port < 1 || port > 65535) return;
    const key = ownerKey(owner);
    const previous = this.for(owner).filter((entry) => entry.port !== port);
    this.#worktrees.delete(key);
    this.#worktrees.set(key, [{ id: `preview-${String(port)}`, port, observation: phase }, ...previous].slice(0, MOST_ENDPOINTS));
    const oldest = this.#worktrees.keys().next().value;
    if (this.#worktrees.size > MOST_WORKTREES && oldest !== undefined) this.#worktrees.delete(oldest);
  }
}
