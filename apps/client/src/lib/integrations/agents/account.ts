/**
 * The accounts of one agent program on the hub, in words (THR-341 to THR-348, IT-10). Pure. The types follow
 * `contracts/proposed/agent-accounts-k1.graphql`; the generated ones take their place when the hub serves them (TH255).
 */
import { agoText } from '$lib/sources/health';

export interface AgentAccount {
  readonly id: string;
  readonly program: string;
  /** The words of the person. It is unique for the program. */
  readonly label: string;
  readonly kind: 'HUB_SIGN_IN' | 'COMPUTER_COPY' | 'API_KEY';
  readonly deviceId: string | null;
  readonly isDefault: boolean;
  readonly state: 'NOT_USED' | 'WORKING' | 'NEEDS_SIGN_IN';
  readonly failure: 'REFUSED' | 'COMPUTER_SIGNED_OUT' | 'VALUE_MISSING' | null;
  readonly lastWorkedAt: string | null;
  readonly lastFailedAt: string | null;
  readonly testing: boolean;
  readonly addedAt: string;
  readonly signedInAt: string;
  /** The names of the bots that use it, also through the default. */
  readonly bots: readonly string[];
}

export type Action = 'test' | 'sign-in' | 'copy' | 'key' | 'default' | 'rename' | 'remove';

export const ACTION_WORDS: Readonly<Record<Action, string>> = {
  test: 'Test', 'sign-in': 'Sign in again', copy: 'Copy again', key: 'Change the key', default: 'Make default', rename: 'Rename', remove: 'Remove',
};

const LONGEST_LABEL = 40;
const nodeOf = ({ deviceId }: AgentAccount, nodes: ReadonlyMap<string, string>): string => (deviceId === null ? undefined : nodes.get(deviceId)) ?? 'a computer';
const plural = (bots: readonly string[]): string => (bots.length === 1 ? '1 bot' : `${String(bots.length)} bots`);

export interface Told {
  readonly nodes: ReadonlyMap<string, string>;
  /** The company behind the program. */
  readonly vendor: string;
  readonly now: Date;
}

/** What its last use showed (THR-345). */
export function stateWords(account: AgentAccount, { nodes, vendor, now }: Told): string {
  if (account.testing) return 'Testing now';
  if (account.state === 'NOT_USED') return 'Not used yet';
  if (account.state === 'WORKING') return account.lastWorkedAt === null ? 'Working' : `Working. Last worked ${agoText(account.lastWorkedAt, now)}`;
  switch (account.failure) {
    case 'COMPUTER_SIGNED_OUT':
      return `Its computer signed out or left Anima (${nodeOf(account, nodes)})`;
    case 'VALUE_MISSING':
      return account.kind === 'API_KEY' ? 'The hub no longer has the key' : 'The hub no longer has the sign-in';
    case 'REFUSED':
    case null:
      return `${vendor} refused it${account.lastFailedAt === null ? '' : ` ${agoText(account.lastFailedAt, now)}`}`;
  }
}

/** How the hub holds it, and who uses it. */
export function holdWords(account: AgentAccount, nodes: ReadonlyMap<string, string>): string {
  const kind = { HUB_SIGN_IN: 'Signed in on the hub', COMPUTER_COPY: `Copied from ${nodeOf(account, nodes)}`, API_KEY: 'API key' }[account.kind];
  return account.bots.length === 0 ? kind : `${kind}, used by ${plural(account.bots)}`;
}

/** The one line of the row in the list. One account shows no name, because there is nothing to choose (THR-342). */
export function summary(accounts: readonly AgentAccount[], nodes: ReadonlyMap<string, string>): string {
  const [first] = accounts;
  const failing = accounts.find((account) => account.state === 'NEEDS_SIGN_IN');
  if (failing !== undefined) {
    const need = failing.kind === 'API_KEY' ? 'a new key' : 'a new sign-in';
    return accounts.length === 1 ? `Needs ${need}` : `${failing.label} needs ${need}`;
  }
  if (first === undefined) return '';
  return accounts.length === 1 ? holdWords({ ...first, bots: [] }, nodes) : `${String(accounts.length)} accounts`;
}

/** The way to give it a new value. A copy whose computer signed out has nothing to copy, so the hub signs in itself. */
function renewal(account: AgentAccount): Action {
  if (account.kind === 'API_KEY') return 'key';
  return account.kind === 'COMPUTER_COPY' && account.deviceId !== null && account.failure !== 'COMPUTER_SIGNED_OUT' ? 'copy' : 'sign-in';
}

/** `can` leaves out what this hub does not do yet. */
export function actionsOf(account: AgentAccount, can: (action: Action) => boolean): { readonly main: Action; readonly more: readonly Action[] } {
  const renew = renewal(account);
  const all: readonly Action[] = [
    ...(account.state === 'NEEDS_SIGN_IN' ? [renew] : (['test', renew] as const)),
    ...(renew === 'copy' ? (['sign-in'] as const) : []),
    ...(account.isDefault ? [] : (['default'] as const)),
    'rename', 'remove',
  ];
  const [main = 'rename', ...more] = all.filter(can);
  return { main, more };
}

/** A name that no account of the program has: `Account 2`, or the computer that a copy came from. */
export function freeLabel(accounts: readonly AgentAccount[], wanted?: string): string {
  const taken = new Set(accounts.map((account) => account.label));
  const base = wanted?.trim() ?? '';
  if (base !== '' && !taken.has(base.slice(0, LONGEST_LABEL))) return base.slice(0, LONGEST_LABEL);
  for (let number = base === '' ? accounts.length + 1 : 2; ; number += 1) {
    const tail = ` ${String(number)}`;
    const label = `${(base === '' ? 'Account' : base).slice(0, LONGEST_LABEL - tail.length)}${tail}`;
    if (!taken.has(label)) return label;
  }
}

/** Why a name cannot be used, or null. */
export function labelFault(label: string, others: readonly AgentAccount[]): string | null {
  const name = label.trim();
  if (name === '') return 'Give it a name.';
  if ([...name].length > LONGEST_LABEL) return `Use ${String(LONGEST_LABEL)} characters or fewer.`;
  return others.some((account) => account.label === name) ? 'A different account has this name.' : null;
}

/** What goes with an account. The hub never moves its bots to a different one (THR-342). */
export function removalWords(account: AgentAccount, others: number): string {
  const { bots, kind } = account;
  const use = bots.length === 0 ? 'No bot uses it.' : `${plural(bots)} ${bots.length === 1 ? 'uses' : 'use'} it. The hub stops ${bots.length === 1 ? 'its run' : 'their runs'}, and ${bots.length === 1 ? 'it is' : 'they are'} Broken until you ${others === 0 ? 'connect a new account' : 'choose a different account'}.`;
  return `The hub deletes its ${kind === 'API_KEY' ? 'key' : 'sign-in'}. ${use}${kind === 'COMPUTER_COPY' ? ' The sign-in on the computer does not change.' : ''}`;
}

/** A key that Anthropic or OpenAI makes. A paste of this shape is saved at once; any other text waits for the button. */
const KEYS: Readonly<Record<string, RegExp>> = { claude_code: /^sk-ant-api\d{2}-[\w-]{20,}$/, codex: /^sk-(?!ant-)[\w-]{20,}$/ };
export const isKeyOf = (program: string, text: string): boolean => KEYS[program]?.test(text.trim()) ?? false;
