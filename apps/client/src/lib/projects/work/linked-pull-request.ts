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

const PR_METADATA = 15_000;
const CHECKS_RUNNING = 30_000;
const CHECKS_SETTLED = 600_000;
const OTHER_ROWS = 120_000;

type Check = NonNullable<LinkedPullRequest['checks']>;
type Read = HubResult<LinkedPullRequest | null>;

interface CachedChecks {
  readonly head: string;
  readonly value: Check | null;
  readonly until: number;
}

interface Entry {
  pending?: { readonly fresh: boolean; readonly read: Promise<Read> };
  reply?: Read;
  metadataUntil: number;
  checks?: CachedChecks;
}

export class LinkedPullRequests {
  readonly #cache = new Map<string, Map<number, Entry>>();
  readonly #hub: Asker;

  constructor(hub: Asker) {
    this.#hub = hub;
  }

  load(repository: string, number: number, fresh = false): Promise<Read> {
    const rows = this.#cache.get(repository) ?? new Map<number, Entry>();
    this.#cache.set(repository, rows);
    const entry: Entry = rows.get(number) ?? { metadataUntil: 0 };
    rows.set(number, entry);
    if (entry.pending !== undefined) {
      if (!fresh || entry.pending.fresh) return entry.pending.read;
      return entry.pending.read.then(() => this.load(repository, number, true));
    }
    if (!fresh && usable(entry, Date.now()) && entry.reply !== undefined) return Promise.resolve(entry.reply);
    const read = this.#read(entry, repository, number, fresh).finally(() => { delete entry.pending; });
    entry.pending = { fresh, read };
    return read;
  }

  async #read(entry: Entry, repository: string, number: number, fresh: boolean): Promise<Read> {
    const request = (withChecks: boolean) => readLinkedPullRequest(this.#hub, { repository, number, fresh, withChecks });
    const cached = entry.checks;
    const expired = cached === undefined || cached.until <= Date.now();
    const previous = entry.reply;
    const noOpenPull = previous?.ok === true && previous.value?.state !== 'OPEN';
    let withChecks = fresh || (!noOpenPull && expired);
    let reply = await request(withChecks);
    if (!withChecks && openHeadNeedsChecks(reply, cached, expired)) {
      withChecks = true;
      reply = await request(true);
    }
    const now = Date.now();
    entry.metadataUntil = now + PR_METADATA;
    entry.reply = reply.ok && reply.value !== null
      ? { ok: true, value: withSavedChecks(entry, reply.value, withChecks, now) }
      : reply;
    return entry.reply;
  }
}

function openHeadNeedsChecks(reply: Read, cached: CachedChecks | undefined, expired: boolean): boolean {
  return reply.ok && reply.value?.state === 'OPEN' && (expired || reply.value.headSha !== cached?.head);
}

function withSavedChecks(entry: Entry, pull: LinkedPullRequest, withChecks: boolean, now: number): LinkedPullRequest {
  if (withChecks) {
    const check = pull.checks != null && pull.checks.sha === pull.headSha ? pull.checks : null;
    entry.checks = { head: pull.headSha, value: check, until: now + checksDelay(check) };
  }
  const confirmed = entry.checks;
  const checks = confirmed?.head === pull.headSha ? confirmed.value : null;
  return { ...pull, checks };
}

function usable(entry: Entry, now: number): boolean {
  if (entry.metadataUntil <= now) return false;
  const reply = entry.reply;
  return reply?.ok !== true || reply.value?.state !== 'OPEN' || (entry.checks?.until ?? 0) > now;
}

function checksDelay(check: Check | null): number {
  const state = check?.state;
  return state === 'PASSED' || state === 'FAILED' || state === 'NONE' ? CHECKS_SETTLED : CHECKS_RUNNING;
}

export function rowChecksDelay(open: boolean, failures: number): number {
  return Math.min(CHECKS_SETTLED, (open ? CHECKS_RUNNING : OTHER_ROWS) * 2 ** Math.min(5, failures));
}
