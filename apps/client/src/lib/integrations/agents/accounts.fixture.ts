import type { AgentAccount } from './account';
import type { AccountsApi } from './accounts.svelte';

export const NOW = new Date('2026-12-31T12:00:00Z');
export const NODES: ReadonlyMap<string, string> = new Map([['d1', 'studio-mac'], ['d2', 'framework']]);

export function anAccount(change: Partial<AgentAccount> = {}): AgentAccount {
  return {
    id: 'a1', program: 'codex', label: 'Account 1', kind: 'HUB_SIGN_IN', deviceId: null, isDefault: true, state: 'WORKING', failure: null,
    lastWorkedAt: '2026-12-31T11:48:00Z', lastFailedAt: null, testing: false, addedAt: '2026-12-01T09:00:00Z', signedInAt: '2026-12-01T09:00:00Z', bots: [], ...change,
  };
}

export const COPY = anAccount({
  id: 'a2', label: 'Personal', kind: 'COMPUTER_COPY', deviceId: 'd1', isDefault: false, state: 'NEEDS_SIGN_IN', failure: 'REFUSED', lastFailedAt: '2026-12-31T10:00:00Z', bots: ['docs'],
});
export const KEY = anAccount({ id: 'a3', label: 'Batch jobs', kind: 'API_KEY', isDefault: false, state: 'NOT_USED', lastWorkedAt: null });

/** A hub in memory that has every part, with what the page asked of it. */
export function accountsHub(first: readonly AgentAccount[]) {
  let held = first;
  const asked: (readonly unknown[])[] = [];
  const put = (id: string, change: Partial<AgentAccount>): AgentAccount => {
    held = held.map((each) => (each.id === id ? { ...each, ...change } : each));
    return held.find((each) => each.id === id) ?? anAccount({ id, ...change });
  };
  const add = (account: AgentAccount): AgentAccount => {
    held = [...held, account];
    return account;
  };
  const give = <T,>(value: T) => Promise.resolve({ ok: true as const, value });
  const api: AccountsApi = {
    list: () => give([...held]),
    rename: (id, label) => { asked.push(['rename', id, label]); return give(put(id, { label })); },
    setDefault: (id) => { asked.push(['default', id]); held = held.map((each) => ({ ...each, isDefault: each.id === id })); return give(put(id, {})); },
    remove: (id) => { asked.push(['remove', id]); held = held.filter((each) => each.id !== id); return give(true); },
    copy: (program, device, target) => {
      asked.push(['copy', program, device, target]);
      const fresh = { state: 'NOT_USED', failure: null } as const;
      if (target.account === undefined) add(anAccount({ ...fresh, id: 'new', program, kind: 'COMPUTER_COPY', deviceId: device, label: target.label ?? 'Account 1', isDefault: held.length === 0, addedAt: NOW.toISOString() }));
      else put(target.account, fresh);
      return give({ copiedAt: NOW.toISOString() });
    },
    signIn: (target) => ({
      start: (program, sink) => { asked.push(['sign-in', program, target]); sink.next({ session: 's', state: 'STARTING', url: null, code: null, expiresAt: NOW.toISOString() }); return () => undefined; },
      reply: () => give(true),
    }),
    test: (id) => { asked.push(['test', id]); return give(put(id, { testing: true })); },
    key: {
      programs: ['claude_code', 'codex'],
      save: (program, key, target) => {
        asked.push(['key', program, key, target]);
        const fresh = { state: 'NOT_USED', failure: null } as const;
        return give(target.account === undefined ? add(anAccount({ ...KEY, ...fresh, id: 'new', program, label: target.label ?? 'Account 1', isDefault: held.length === 0, addedAt: NOW.toISOString() })) : put(target.account, fresh));
      },
    },
  };
  return { api, asked, put };
}
