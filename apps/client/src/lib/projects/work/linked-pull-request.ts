import type { ForgeLinkedPullRequestQuery } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import { projectsApi, type ProjectRepository } from '../api';
import type { Asker } from '../forge/request';
import { readLinkedPullRequest } from './api';

export type LinkedPullRequest = NonNullable<ForgeLinkedPullRequestQuery['pullRequest']>;

interface ConnectedRepository {
  readonly project: string;
  readonly repository: ProjectRepository;
}

export async function connectedRepository(hub: Asker, slug: string, expected?: string): Promise<HubResult<ConnectedRepository | null>> {
  const projects = projectsApi(hub);
  const seen = new Set<string>();
  let after: string | null = null;
  for (;;) {
    const page = await projects.list(false, after);
    if (!page.ok) return page;
    for (const project of page.value.projects) {
      const repository = project.repositories.find((repo) =>
        !repo.gone && !repo.leftOut && repo.fullName.toLowerCase() === slug && (expected === undefined || repo.id === expected),
      );
      if (repository !== undefined) return { ok: true, value: { repository, project: project.slug } };
    }
    after = page.value.next;
    if (after === null || seen.has(after)) return { ok: true, value: null };
    seen.add(after);
  }
}

export const CHECKS_RUNNING = 30_000;
const CHECKS_SETTLED = 600_000;

interface Entry {
  pending?: Promise<HubResult<LinkedPullRequest | null>>;
  reply?: HubResult<LinkedPullRequest | null>;
  until: number;
}

export class LinkedPullRequests {
  readonly #cache = new Map<string, Map<number, Entry>>();
  readonly #hub: Asker;

  constructor(hub: Asker) {
    this.#hub = hub;
  }

  load(repository: string, number: number, fresh = false): Promise<HubResult<LinkedPullRequest | null>> {
    const rows = this.#cache.get(repository) ?? new Map<number, Entry>();
    this.#cache.set(repository, rows);
    const entry: Entry = rows.get(number) ?? { until: 0 };
    rows.set(number, entry);
    if (entry.pending !== undefined) return entry.pending;
    if (!fresh && entry.reply !== undefined && entry.until > Date.now()) return Promise.resolve(entry.reply);
    entry.pending = readLinkedPullRequest(this.#hub, { repository, number, fresh }).then((result) => {
      entry.pending = undefined;
      entry.reply = result;
      entry.until = Date.now() + checksDelay(result.ok ? result.value : null);
      return result;
    });
    return entry.pending;
  }
}

export function checksDelay(request: LinkedPullRequest | null): number {
  const state = request?.checks?.state;
  return state === 'PASSED' || state === 'FAILED' || state === 'NONE' ? CHECKS_SETTLED : CHECKS_RUNNING;
}
