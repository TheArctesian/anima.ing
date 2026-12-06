import { setContext } from 'svelte';
import { SvelteMap } from 'svelte/reactivity';
import type { RunRow } from '$lib/agent-threads/live/run';
import type { Server } from '../../details/model';
import type { LocalPreviewObservation } from '../../panel/browser/embedded/observations';
import { TERMINAL_PORT_CONTEXT, type ReportedTerminalPort, type ReportTerminalPort } from '../../panel/terminal/local/reported-ports';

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
type LocalServer = Extract<Server, { readonly observation: string }>;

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
  readonly #worktrees = new SvelteMap<string, readonly LocalServer[]>();

  static forWorkspace(owner: () => LocalPreviewOwner | undefined): LocalPreviewEndpoints {
    const endpoints = new LocalPreviewEndpoints();
    setContext<ReportTerminalPort>(TERMINAL_PORT_CONTEXT, (reported) => endpoints.report(owner(), reported));
    return endpoints;
  }

  for(owner: LocalPreviewOwner | undefined): readonly LocalServer[] {
    return owner === undefined ? [] : this.#worktrees.get(ownerKey(owner)) ?? [];
  }

  workspace(opening: LocalPreviewOpening | null, owner: LocalPreviewOwner | undefined): { open: boolean; servers: readonly Server[] } {
    return { open: samePreviewOwner(opening, owner), servers: this.for(owner) };
  }

  observe(owner: LocalPreviewOwner, { port, phase }: LocalPreviewObservation): void {
    if (!Number.isInteger(port) || port < 1 || port > 65535) return;
    const reportedBy = this.for(owner).find((server) => server.port === port)?.reportedBy;
    this.#keep(owner, { id: `preview-${String(port)}`, port, observation: phase, reportedBy });
  }

  report(owner: LocalPreviewOwner | undefined, reported: ReportedTerminalPort): void {
    if (!samePreviewOwner(reported, owner) || owner === undefined) return;
    const { port, terminal } = reported;
    if (!Number.isInteger(port) || port < 1 || port > 65535 || this.for(owner).some((server) => server.port === port)) return;
    this.#keep(owner, { id: `preview-${String(port)}`, port, observation: 'terminal_reported', reportedBy: terminal });
  }

  #keep(owner: LocalPreviewOwner, server: LocalServer): void {
    const key = ownerKey(owner);
    const previous = this.for(owner).filter((entry) => entry.port !== server.port);
    this.#worktrees.delete(key);
    this.#worktrees.set(key, [server, ...previous].slice(0, MOST_ENDPOINTS));
    const oldest = this.#worktrees.keys().next().value;
    if (this.#worktrees.size > MOST_WORKTREES && oldest !== undefined) this.#worktrees.delete(oldest);
  }
}
