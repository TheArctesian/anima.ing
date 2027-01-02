/** What a person chose for the last server of an account. It has no secret, and stays on this computer. */
export interface Choice {
  readonly place: string;
  readonly size: string;
  readonly image: string;
  readonly sshKey: string;
  readonly hand: { cores: number; memoryMb: number; diskGb: number };
}

type Kept = Pick<Storage, 'getItem' | 'setItem'>;
const key = (account: string) => `anima.cloud.last.${account}`;
const LATEST = 'anima.cloud.last';

export const START: Choice = { place: '', size: '', image: '', sshKey: '', hand: { cores: 2, memoryMb: 2048, diskGb: 20 } };

function read(storage: () => Kept, name: string): string | null {
  try { return storage().getItem(name); } catch { return null; }
}

const browser = () => localStorage;

/** The last choice; a value that the account no longer has is for the caller to leave out. */
export function lastChoice(account: string, storage: () => Kept = browser): Choice {
  try {
    const value = JSON.parse(read(storage, key(account)) ?? '{}') as Partial<Record<keyof Choice, unknown>> | null;
    const word = (one: unknown) => (typeof one === 'string' ? one : '');
    const hand = Object.entries(START.hand).map(([name, start]) => {
      const kept = (value?.hand as Record<string, unknown> | undefined)?.[name];
      return [name, typeof kept === 'number' && Number.isInteger(kept) && kept > 0 ? kept : start];
    });
    return { place: word(value?.place), size: word(value?.size), image: word(value?.image), sshKey: word(value?.sshKey), hand: Object.fromEntries(hand) as Choice['hand'] };
  } catch {
    return START;
  }
}

export const lastAccount = (storage: () => Kept = browser): string | null => read(storage, LATEST);

export function keepChoice(account: string, choice: Choice, storage: () => Kept = browser): void {
  try {
    storage().setItem(key(account), JSON.stringify(choice));
    storage().setItem(LATEST, account);
  } catch { /* The next order starts with the suggested values. */ }
}
