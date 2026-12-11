import { getContext, setContext } from 'svelte';
import type { SessionsState } from './sessions.svelte';

const KEY = Symbol('code-sessions');

/** Gives the Code page the sessions of all computers (TH203); the route calls it, as it has the hub. */
export function provideSessions(sessions: SessionsState): void {
  setContext(KEY, sessions);
}

/** The imported sessions; `undefined` under a page that gave none, which then shows no section of sessions. */
export function sessionsState(): SessionsState | undefined {
  return getContext<SessionsState | undefined>(KEY);
}
