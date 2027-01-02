import type { Hub } from '$lib/hub/hub';
import { AgentAccounts } from '$lib/integrations/agents/accounts.svelte';
import { accountsApi } from '$lib/integrations/agents/api';
import type { LinkOpening } from '$lib/sources/connect/browser';
import { type AgentThreadLaunchProgram, botsApi } from '../bots/api';
import { beginVisit, type Visit } from '../bots/runner/own/visit';
import type { AgentAccount } from './choice';

/** The menu of the accounts on one screen: what the hub holds, if the menu is open, and the account that it repairs. */
export class AccountMenu {
  open = $state(false);
  /** The account whose sign-in or key the menu asks for, in place of its list. */
  fixing = $state.raw<AgentAccount | null>(null);
  visit = $state.raw<Visit | undefined>();
  readonly accounts: AgentAccounts;
  /** The computer of a one-click hub serves the place "the hub" with its own sign-in (R-782), so no account can be given. */
  #computerServes = $state(false);
  /** False until the first answer of the hub is whole, so that no menu shows and goes again. */
  #known = $state(false);

  constructor(private readonly hub: Pick<Hub, 'request' | 'subscribe'>, private readonly opener?: () => LinkOpening) {
    this.accounts = new AgentAccounts(accountsApi(hub));
  }

  async load(): Promise<void> {
    await this.accounts.load();
    const list = this.accounts.list ?? [];
    if (list.some((account) => list.some((other) => other.program === account.program && other.id !== account.id))) {
      const runner = await botsApi(this.hub).runner();
      // A runner that is ready has one slot or more; the hub gives no figure for a computer.
      if (runner.ok) this.#computerServes = runner.value.state === 'READY' && runner.value.slots === 0;
    }
    this.#known = true;
  }

  of(program: string): readonly AgentAccount[] {
    return this.#computerServes || !this.#known ? [] : this.accounts.of(program);
  }

  /** Call it inside the click: a browser opens the page of the vendor only from there. */
  fix(account: AgentAccount, program: AgentThreadLaunchProgram): void {
    this.visit = account.kind === 'API_KEY' ? undefined : beginVisit(program, this.opener);
    this.fixing = account;
    this.open = true;
  }

  /** Back to the list. */
  leave(): void {
    this.fixing = null;
    this.visit = undefined;
  }
}
