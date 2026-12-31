import type { AgentThreadLaunchProgram, hubSignInApi } from '$lib/code/bots/api';
import type { HubResult } from '$lib/hub/hub';
import type { Action, AgentAccount } from './account';

/** Where a new value goes: an account that exists, or a new one with this name. With neither, the first account of the program. */
export interface Target {
  readonly account?: string;
  readonly label?: string;
}

/** What the hub does with accounts. It gets the parts one after the other, so a part that it does not have is null and does not show. */
export interface AccountsApi {
  readonly list: () => Promise<HubResult<readonly AgentAccount[]>>;
  readonly rename: (id: string, label: string) => Promise<HubResult<AgentAccount>>;
  readonly setDefault: (id: string) => Promise<HubResult<AgentAccount>>;
  readonly remove: (id: string) => Promise<HubResult<boolean>>;
  readonly copy: (program: AgentThreadLaunchProgram, device: string, target: Target) => Promise<HubResult<AgentAccount>>;
  readonly signIn: (target: Target) => ReturnType<typeof hubSignInApi>;
  /** TH256. */
  readonly test: ((id: string) => Promise<HubResult<AgentAccount>>) | null;
  /** TH257. It names the programs that take a key on the hub. */
  readonly key: { readonly programs: readonly string[]; readonly save: (program: string, key: string, target: Target) => Promise<HubResult<AgentAccount>> } | null;
}

const EVERY = 2000;
const later = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, EVERY));

/** The accounts of the agent programs that the hub holds (IT-10). It holds names and states, never a sign-in or a key. */
export class AgentAccounts {
  /** Null until the first read. */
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
    if (action === 'test') return this.api.test !== null;
    return action !== 'key' || this.api.key?.programs.includes(program) === true;
  }

  async load(): Promise<void> {
    this.#stopped = false;
    await this.#read();
    void this.#follow();
  }

  /** Ends the reads of a test. The test itself goes on at the hub. */
  stop(): void {
    this.#stopped = true;
  }

  /** One short run at the vendor. Only a person starts it (THR-347). */
  async test(account: AgentAccount): Promise<void> {
    if (this.api.test === null || account.testing) return;
    this.#note(account.id, null);
    const answer = await this.api.test(account.id);
    if (!answer.ok) {
      this.#note(account.id, answer.error.message);
      return;
    }
    this.list = this.list?.map((each) => (each.id === account.id ? answer.value : each)) ?? null;
    await this.#follow();
  }

  #note(id: string, words: string | null): void {
    this.notes = Object.fromEntries([...Object.entries(this.notes).filter(([each]) => each !== id), ...(words === null ? [] : [[id, words]])]) as Record<string, string>;
  }

  async #read(): Promise<void> {
    const read = await this.api.list();
    if (read.ok) this.list = read.value;
    this.problem = read.ok ? null : read.error.message;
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
