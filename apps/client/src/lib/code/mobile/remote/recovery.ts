import type { HubResult } from '$lib/hub/hub';
import type { RemoteCodeApi } from '../api';

type Intent = 'launch' | readonly ['prompt' | 'answer' | 'stop', string];

export function recoveryScope(endpoint: string, account: string, api: RemoteCodeApi) {
  let active = true;
  const drafts = new Map<string, string>();
  let target: string | null = null;

  function close(): void {
    active = false;
    drafts.clear();
    target = null;
  }

  const refused = {
    ok: false as const,
    error: { code: 'FORBIDDEN' as const, message: 'Sign in with the account that requested this action.' },
  };

  function key(intent: Intent): string {
    return `anima.code.receipt:${JSON.stringify([endpoint, account, intent])}`;
  }

  return {
    account,
    get active() { return active; },
    hasLaunch(): boolean {
      try {
        return localStorage.getItem(key('launch')) !== null;
      } catch {
        return false;
      }
    },
    close,
    draft(thread: string): string { return drafts.get(thread) ?? ''; },
    saveDraft(thread: string, text: string): void {
      if (!active || text === '') drafts.delete(thread);
      else drafts.set(thread, text);
    },
    get target() { return target; },
    rememberTarget(key: string): void { if (active) target = key; },
    async authorize(): Promise<HubResult<null>> {
      if (!active) return refused;
      const result = await api.operator();
      if (!active) return refused;
      if (!result.ok) return result;
      if (result.value?.id !== account) {
        close();
        return refused;
      }
      return { ok: true, value: null };
    },
    key,
  };
}

export type RecoveryScope = ReturnType<typeof recoveryScope>;
