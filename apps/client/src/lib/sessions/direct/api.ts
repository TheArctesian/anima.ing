// The hub's part of a direct session (K4 Section 15.1). An older hub refuses the mutation.
import { graphql } from '$lib/hub/generated';
import type { OpenDirectSessionMutation, SessionHubReason } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

export type { SessionHubReason };

const OpenDirectSession = graphql(`
  mutation OpenDirectSession($sessionId: ID!, $viewerKey: String!) {
    openDirectSession(sessionId: $sessionId, viewerKey: $viewerKey) {
      address
      hubReason
    }
  }
`);

/** `address` is a secret (LNK-008): it goes to the link of this computer only, and never to a log. */
export type DirectSession = OpenDirectSessionMutation['openDirectSession'];

export type AskDirect = (sessionId: string, viewerKey: string) => Promise<HubResult<DirectSession>>;

export function askDirect(hub: Pick<Hub, 'request'>): AskDirect {
  return async (sessionId, viewerKey) => {
    const result = await hub.request(OpenDirectSession, { sessionId, viewerKey });
    return result.ok ? { ok: true, value: result.value.openDirectSession } : result;
  };
}
