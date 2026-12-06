import { graphql } from '$lib/hub/generated';
import type { ForgeLinkedPullRequestQuery } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import { projectsApi, type ProjectRepository } from '../api';
import { field, type Asker } from '../forge/request';

const LINKED_PULL_REQUEST = graphql(`
  query ForgeLinkedPullRequest($repository: ID!, $number: Int!, $fresh: Boolean) {
    pullRequest(repository: $repository, number: $number, fresh: $fresh) {
      repository
      number
      headBranch
      headSha
      headRepository
      fromFork
      url
      checks {
        sha
        state
        passed
        failed
        pending
        other
        partial
      }
    }
  }
`);

export type LinkedPullRequest = NonNullable<ForgeLinkedPullRequestQuery['pullRequest']>;

export async function projectRepository(hub: Asker, slug: string): Promise<HubResult<ProjectRepository | null>> {
  const projects = projectsApi(hub);
  const seen = new Set<string>();
  let after: string | null = null;
  for (;;) {
    const page = await projects.list(false, after);
    if (!page.ok) return page;
    const repository = page.value.projects.flatMap((project) => project.repositories)
      .find((repo) => !repo.gone && !repo.leftOut && repo.fullName.toLowerCase() === slug);
    if (repository !== undefined) return { ok: true, value: repository };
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
    entry.pending = field(this.#hub, LINKED_PULL_REQUEST, 'pullRequest', { repository, number, fresh }).then((result) => {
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
