import type { AccountLimit, AgentAccount } from '$lib/agent-usage/api';
import { limitFill } from '$lib/agent-usage/view/accounts';

/** The limit of an account that is nearest to its end. */
export interface NearestLimit {
  readonly account: AgentAccount;
  readonly limit: AccountLimit;
}

/** The limit nearest to its end over all accounts: a reached limit first, then the most used; `null` with no limit. */
export function nearestLimit(accounts: readonly AgentAccount[]): NearestLimit | null {
  let nearest: NearestLimit | null = null;
  for (const account of accounts) {
    for (const limit of account.limits) {
      if (nearest === null || limitFill(limit) > limitFill(nearest.limit)) nearest = { account, limit };
    }
  }
  return nearest;
}

/** The words of the button: the used part, or that the limit is reached. */
export function nearestWords(limit: AccountLimit): string {
  return limit.reached ? 'Limit reached' : `${String(limitFill(limit))} %`;
}
