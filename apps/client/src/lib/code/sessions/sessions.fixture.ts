/** A session reference as the hub sends it, for the tests of the sessions of all computers. */
import type { SessionReference } from './api';

export const NODES: ReadonlyMap<string, string> = new Map([['dev-1', 'studio-mac'], ['dev-2', 'pop-os']]);

export function aReference(change: Partial<SessionReference> = {}): SessionReference {
  return {
    id: 'ref-1', deviceId: 'dev-1', program: 'claude_code', sessionId: 's-1', localModel: null, repository: 'github.com/acme/web', title: 'Fix the login',
    startedAt: '2026-12-08T07:00:00Z', activityAt: '2026-12-08T07:50:00Z', importedAt: '2026-12-08T07:55:00Z', listed: true,
    ...change,
  };
}
