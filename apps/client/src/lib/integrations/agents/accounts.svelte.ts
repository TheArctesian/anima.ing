import type { HubResult } from '$lib/hub/hub';
import { needsNewerHub } from '$lib/hub/error';
import type { Action, AgentAccount } from './account';
import type { accountsApi, Target } from './api';

/** What the hub does with accounts. */
export interface AccountsApi extends ReturnType<typeof accountsApi> {
  /** Null, and not shown, until the hub takes a key (TH257). It names the programs that take one. */
  readonly key: { readonly programs: readonly string[]; readonly save: (program: string, key: string, target: Target) => Promise<HubResult<unknown>> } | null;
}

const EVERY = 2000;
const later = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, EVERY));

/** The accounts of the agent programs that the hub holds (IT-10). It holds names and states, never a sign-in or a key. */
export class AgentAccounts {
  /** Null until the first read, and for a hub that is older than accounts. */
  list = $state.raw<readonly AgentAccount[] | null>(null);
  problem = $state<string | null>(null);
  /** What the last test of an account said when its state does not say it, by the account. */
  notes = $state.raw<Readonly<Record<string, string>>>({});
  #following = false;
  #stopped = false;

  constructor(readonly api: AccountsApi, private readonly pause: () => Promise<void> = later) {}

  of(program: string): readonly AgentAccount[] {
    return this.list?.filter((account) => account.program === program) ?? [];
  }

  can(action: Action, program: string): boolean {
    return action !== 'key' || this.api.key?.programs.includes(program) === true;
  }

  /** False when the hub is older than accounts: it holds one sign-in for each program (THR-264). */
  async load(): Promise<boolean> {
    this.#stopped = false;
    const served = await this.#read();
    void this.#follow();
    return served;
  }

  /** Ends the reads of a test. The test itself goes on at the hub. */
  stop(): void {
    this.#stopped = true;
  }

  /** One short run at the vendor. Only a person starts it (THR-347). */
  async test(account: AgentAccount): Promise<void> {
    if (account.testing) return;
    this.#note(account.id, null);
    const answer = await this.api.test(account.id);
    if (!answer.ok) {
      this.#note(account.id, answer.error.message);
      return;
    }
    this.list = this.list?.map((each) => (each.id === account.id ? { ...each, testing: true } : each)) ?? null;
    await this.#follow();
  }

  #note(id: string, words: string | null): void {
    this.notes = Object.fromEntries([...Object.entries(this.notes).filter(([each]) => each !== id), ...(words === null ? [] : [[id, words]])]) as Record<string, string>;
  }

  async #read(): Promise<boolean> {
    const read = await this.api.list();
    const served = read.ok || !needsNewerHub(read.error);
    if (read.ok) this.list = read.value;
    else if (!served) this.list = null;
    this.problem = read.ok || !served ? null : read.error.message;
    return served;
  }

  /** Reads until no test runs. A test that ended with no answer changed nothing (THR-345), so a note says it. */
  async #follow(): Promise<void> {
    if (this.#following) return;
    this.#following = true;
    while (this.#tested().length > 0 && !this.#stopped) {
      await this.pause();
      if (this.#stopped) break;
      const before = this.#tested();
      await this.#read();
      if (this.problem !== null) break;
      for (const { id, lastWorkedAt, lastFailedAt } of before) {
        const now = this.list?.find((each) => each.id === id);
        if (now?.testing === false && now.lastWorkedAt === lastWorkedAt && now.lastFailedAt === lastFailedAt) this.#note(id, 'The test got no answer, so nothing changed. Try again in a minute.');
      }
    }
    this.#following = false;
  }

  #tested(): readonly AgentAccount[] {
    return this.list?.filter((account) => account.testing) ?? [];
  }
}
