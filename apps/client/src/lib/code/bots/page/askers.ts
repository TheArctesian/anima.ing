/**
 * The list "Who may ask" of a bot (THR-268): GitHub accounts by their numeric ID only, never by a login, at most 100
 * (K1 `setBotAskers`). Pure: it reads what the person typed and gives the list to send, or why it cannot be sent.
 */

export const MOST_ASKERS = 100;

/** A positive whole number with no leading zero and at most 20 digits: the numeric ID of a GitHub account. */
const ACCOUNT = /^[1-9][0-9]{0,19}$/;

export type AskersRead = { readonly ok: true; readonly accounts: readonly string[] } | { readonly ok: false; readonly words: string };

/** The accounts of `typed` (separated by spaces, commas or lines) added to `current`, each one time, in order. */
export function addedAskers(current: readonly string[], typed: string): AskersRead {
  const parts = typed.split(/[\s,]+/).filter((part) => part !== '');
  const wrong = parts.find((part) => !ACCOUNT.test(part));
  if (wrong !== undefined) {
    return { ok: false, words: /^@?[A-Za-z0-9-]+$/.test(wrong) && !/^[0-9]+$/.test(wrong)
      ? 'Write the numeric ID of the account, not its login: the gate compares only the number.'
      : 'Each account is a number with only digits.' };
  }
  const accounts = [...new Set([...current, ...parts])];
  if (accounts.length > MOST_ASKERS) return { ok: false, words: `A bot has at most ${String(MOST_ASKERS)} accounts on "Who may ask".` };
  return { ok: true, accounts };
}

/** `current` without `account`. */
export function removedAsker(current: readonly string[], account: string): readonly string[] {
  return current.filter((each) => each !== account);
}
