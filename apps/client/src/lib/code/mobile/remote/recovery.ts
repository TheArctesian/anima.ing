import { DraftFiles } from '../../nodes/files/selection.svelte';
import { Conversations } from '../../nodes/files/conversations';
import { SvelteSet, SvelteMap } from 'svelte/reactivity';
import type { HubResult } from '$lib/hub/hub';
import type { RemoteCodeApi } from '../api';

type Intent = 'launch' | readonly ['prompt' | 'answer' | 'stop', string];

const refused = {
  ok: false as const,
  error: { code: 'FORBIDDEN' as const, message: 'Sign in with the account that requested this action.' },
};

export function recoveryScope(endpoint: string, account: string, api: RemoteCodeApi, invalidate?: () => void) {
  const files = new DraftFiles(), conversations = new Conversations();
  let active = true;
  const pins = new SvelteSet<string>();
  const drafts = new SvelteMap<string, string>();
  const choice = targetPreference(endpoint, account);

  function close(): void {
    active = false;
    drafts.clear();
    files.clear(); conversations.clear();
    pins.clear();
    choice.target = null;
  }

  function key(intent: Intent): string {
    return `anima.code.receipt:${JSON.stringify([endpoint, account, intent])}`;
  }

  return {
    account, files, conversations, drafts,
    get active() { return active; },
    hasLaunch(): boolean {
      try {
        return localStorage.getItem(key('launch')) !== null;
      } catch {
        return false;
      }
    },
    close, pins,
    togglePin(id: string): void {
      if (active && !pins.delete(id)) pins.add(id);
    },
    draft(thread: string): string { return drafts.get(thread) ?? ''; },
    saveDraft(thread: string, text: string): void {
      if (!active || text === '') drafts.delete(thread);
      else drafts.set(thread, text);
    },
    get target() { return choice.target; },
    rememberTarget(key: string, preferred = false): void {
      if (active) choice.remember(key, preferred);
    },
    async authorize(): Promise<HubResult<null>> {
      if (!active) return refused;
      const result = await api.operator();
      if (!active) return refused;
      if (!result.ok) {
        if (result.error.code === 'UNAUTHENTICATED' || result.error.code === 'FORBIDDEN') {
          close();
          invalidate?.();
        }
        return result;
      }
      if (result.value?.id !== account) {
        close();
        invalidate?.();
        return refused;
      }
      return { ok: true, value: null };
    },
    key,
  };
}

export type RecoveryScope = ReturnType<typeof recoveryScope>;

function targetPreference(endpoint: string, account: string) {
  const preference = 'anima.code.target:' + JSON.stringify([endpoint, account]);
  let target: string | null = null;
  try { target = localStorage.getItem(preference); } catch { /* Use memory only. */ }
  return {
    target,
    remember(key: string, preferred: boolean) {
      this.target = key;
      if (!preferred) return;
      try { localStorage.setItem(preference, key); } catch { /* Use memory only. */ }
    },
  };
}
