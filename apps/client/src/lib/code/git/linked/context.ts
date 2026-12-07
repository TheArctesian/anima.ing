import { getContext, setContext } from 'svelte';
import { SvelteMap } from 'svelte/reactivity';
import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import type { RunRow } from '$lib/agent-threads/live/run';
import type { PullRequestContext, PullRequestHead, PullRequestLink, PullRequestOperation } from '$lib/agent-threads/workspace/recorded-pull-request';
import type { Hub } from '$lib/hub/hub';
import { LinkedPullRequests, connectedRepository, type LinkedPullRequest } from '$lib/projects/work/linked-pull-request';
import { gitRefusalWords } from '../git';
import { BadgePoll, type BadgeReading } from './badge-poll';

const SLOT = Symbol('linked pull requests');

type Reply<T> = { readonly ok: true; readonly value: T } | { readonly ok: false; readonly words: string };

function matches(request: LinkedPullRequest, project: string, number: number, head: PullRequestHead): boolean {
  return request.repository === project
    && request.number === number
    && !request.fromFork
    && request.headRepository?.toLowerCase() === head.repository
    && request.headBranch === head.branch
    && request.headSha === head.commit
    && request.url.toLowerCase() === `https://github.com/${head.repository}/pull/${number}`;
}

function worktreeRepository(row: RunRow | undefined): string | undefined {
  if (row?.localTerminalCapable !== true || row.workspace?.kind !== 'worktree' || row.lineage != null) return undefined;
  return row.folder.split('/').at(-1) || undefined;
}

export class PullRequestChecks {
  readonly #hub: Hub;
  readonly #badge = new BadgePoll();
  readonly #forge: LinkedPullRequests;
  readonly #live: () => LiveThreads | null;
  readonly versions = new SvelteMap<string, number>();

  constructor(hub: Hub, live: () => LiveThreads | null, private readonly projectsEnabled: () => boolean) {
    this.#hub = hub;
    this.#forge = new LinkedPullRequests(hub);
    this.#live = live;
  }

  available(thread: string): boolean {
    return worktreeRepository(this.#live()?.threads.get(thread)?.row) !== undefined;
  }

  async state(thread: string, operation: PullRequestOperation): Promise<Reply<PullRequestContext | null>> {
    const live = this.#live();
    const repository = worktreeRepository(live?.threads.get(thread)?.row);
    if (live === null || repository === undefined) {
      return { ok: false, words: 'Open a registered local worktree first.' };
    }
    const result = await live.call({ call: 'git_v2', git: 'recorded_pull_request', thread, repository, ...operation });
    if (!result.ok) return result;
    if (result.outcome.outcome === 'git') {
      if (result.outcome.result === 'recorded_pull_request') {
        if (operation.pr !== 'read') this.changed(thread);
        return { ok: true, value: result.outcome.context };
      }
      if (result.outcome.result === 'refused') return { ok: false, words: gitRefusalWords(result.outcome.reason, 'The pull request or branch changed. Refresh and try again.') };
    }
    return { ok: false, words: 'The runner could not confirm the pull request link.' };
  }

  changed(thread: string): void {
    this.#badge.clear(thread);
    this.versions.set(thread, (this.versions.get(thread) ?? 0) + 1);
  }

  badgeScope(thread: string): string | null {
    const row = this.#live()?.threads.get(thread)?.row;
    if (row?.workspace?.kind !== 'worktree' || worktreeRepository(row) === undefined) return null;
    return JSON.stringify([row.folder, row.workspace.branch]);
  }

  readBadge(thread: string, scope: string, open: boolean): Promise<BadgeReading> {
    return this.#badge.read(thread, scope, open, async () => {
      const found = await this.state(thread, { pr: 'read', only_if_linked: true });
      if (!found.ok) return { kind: 'failed' };
      if (found.value?.linked == null) return { kind: 'unlinked' };
      const request = await this.checks(found.value);
      return request === null ? { kind: 'failed' } : { kind: 'ready', request };
    });
  }

  async candidate(head: PullRequestHead, number: number): Promise<Reply<PullRequestLink>> {
    const repository = await connectedRepository(this.#hub, head.repository);
    if (!repository.ok || repository.value === null) return { ok: false, words: 'Connect this GitHub repository in Projects before linking a pull request.' };
    const project = repository.value.repository.id;
    const reply = await this.#forge.load(project, number);
    if (!reply.ok || reply.value === null) return { ok: false, words: 'Projects could not read that pull request.' };
    if (!matches(reply.value, project, number, head)) return { ok: false, words: 'The pull request must use this worktree’s repository, branch and current commit.' };
    return { ok: true, value: { project_repository: project, number, expected: head } };
  }

  canList(thread: string): boolean {
    return this.projectsEnabled() && this.available(thread);
  }

  async listDestination(thread: string): Promise<Reply<{ readonly project: string; readonly repository: string }>> {
    if (!this.projectsEnabled()) return { ok: false, words: 'Turn on Projects to open its pull requests.' };
    const state = await this.state(thread, { pr: 'read' });
    if (!state.ok) return state;
    if (state.value === null) return { ok: false, words: 'The runner could not confirm the worktree’s GitHub repository.' };
    const { head, linked } = state.value;
    const connected = await connectedRepository(this.#hub, head.repository, linked?.project_repository);
    if (!connected.ok) return { ok: false, words: connected.error.message };
    if (connected.value === null) return { ok: false, words: 'Connect this worktree’s GitHub repository in Projects to open its pull requests.' };
    const current = await this.state(thread, { pr: 'read' });
    if (!current.ok) return current;
    if (current.value?.head.repository !== head.repository) return { ok: false, words: 'The worktree’s GitHub repository changed. Try again.' };
    return { ok: true, value: { project: connected.value.project, repository: connected.value.repository.id } };
  }

  async checks(context: PullRequestContext, fresh = false): Promise<LinkedPullRequest | null> {
    const link = context.linked;
    if (link === null) return null;
    const result = await this.#forge.load(link.project_repository, link.number, fresh);
    if (!result.ok || result.value === null || !matches(result.value, link.project_repository, link.number, context.head)) return null;
    return result.value.checks?.sha === context.head.commit ? result.value : { ...result.value, checks: null };
  }
}

export function providePullRequestChecks(hub: Hub, live: () => LiveThreads | null, projectsEnabled: () => boolean): void {
  setContext(SLOT, new PullRequestChecks(hub, live, projectsEnabled));
}

export function usePullRequestChecks(): PullRequestChecks | undefined {
  return getContext(SLOT);
}
