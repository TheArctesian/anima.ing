/** Which account of an agent program a bot or a session on the hub uses, and the words of the choice (THR-342, THR-345). Pure. */
import { ACTION_WORDS, type AgentAccount, stateWords, type Told } from '$lib/integrations/agents/account';
import { agoText } from '$lib/sources/health';

export type { AgentAccount, Told };

/** The ID of an account, or `null` for the default of the program, also when the person changes the default later. */
export type Wanted = string | null;

/** The account that the hub uses for `wanted`. None: it was removed, or the program has no default. */
export function boundTo(held: readonly AgentAccount[], wanted: Wanted): AgentAccount | undefined {
  return held.find((account) => (wanted === null ? account.isDefault : account.id === wanted));
}

/** The account of a new choice. The only account of a program needs no question, also when it is not the default (THR-342). */
export function accountFor(held: readonly AgentAccount[], wanted: Wanted): AgentAccount | undefined {
  return boundTo(held, wanted) ?? (wanted === null && held.length === 1 ? held[0] : undefined);
}

/** One account shows no choice (THR-342), except when the chosen one is gone. */
export function hasChoice(held: readonly AgentAccount[], wanted: Wanted): boolean {
  return held.length > 1 || (held.length === 1 && accountFor(held, wanted) === undefined);
}

/** What a pick of `account` keeps. */
export const wantedOf = (account: AgentAccount): Wanted => (account.isDefault ? null : account.id);

/** The field `account` of a start or of a bot. Empty: the hub holds no account or does not know them. `null`: the person must choose. */
export function accountField(held: readonly AgentAccount[], wanted: Wanted): { readonly account?: Wanted } | null {
  if (held.length === 0) return {};
  const account = accountFor(held, wanted);
  if (account === undefined) return null;
  return { account: wanted ?? wantedOf(account) };
}

export const CHOOSE_ACCOUNT = 'Choose an account.';

export const needsSignIn = (account: AgentAccount): boolean => account.state === 'NEEDS_SIGN_IN';

/** The accounts that can be picked, then those that need the person first. */
export function inOrder(held: readonly AgentAccount[]): readonly AgentAccount[] {
  return [...held.filter((account) => !needsSignIn(account)), ...held.filter(needsSignIn)];
}

/** The account that takes the place of a removed one in one press: the default, else the first that works. */
export function standIn(held: readonly AgentAccount[]): AgentAccount | undefined {
  const usable = held.filter((account) => !needsSignIn(account));
  return usable.find((account) => account.isDefault) ?? usable[0];
}

export const fixWords = (account: AgentAccount): string => ACTION_WORDS[account.kind === 'API_KEY' ? 'key' : 'sign-in'];

/** The line under the name of an account in the menu. */
export function rowWords(account: AgentAccount, told: Told): string {
  if (needsSignIn(account)) return stateWords(account, told);
  if (account.kind === 'API_KEY') return `API key. ${told.vendor} bills each request.`;
  return account.state === 'WORKING' && account.lastWorkedAt !== null ? `Last worked ${agoText(account.lastWorkedAt, told.now)}` : stateWords(account, told);
}

/** Why the chosen account does not work, as one sentence that names it. */
export function faultWords(account: AgentAccount, { vendor, now }: Told): string {
  const { failure, label, lastFailedAt } = account;
  if (failure === 'COMPUTER_SIGNED_OUT') return `The computer of ${label} signed out or left Anima.`;
  if (failure === 'VALUE_MISSING') return `The hub no longer has the ${account.kind === 'API_KEY' ? 'key' : 'sign-in'} of ${label}.`;
  return `${vendor} refused ${label}${lastFailedAt === null ? '' : ` ${agoText(lastFailedAt, now)}`}.`;
}
