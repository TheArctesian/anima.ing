import { graphql } from '$lib/hub/generated';
import type { AgentAccount } from '$lib/agent-usage/api';
import type { Hub, HubResult } from '$lib/hub/hub';

// The limits of the accounts, for the tool row of the Code inbox (TH180); the Agent usage page reads the rest.
const CODE_LIMITS = graphql(`
  query CodeLimits {
    agentUsage(by: []) {
      accounts {
        key
        shortKey
        source
        profile
        plan
        reportedAt
        devices {
          id
          name
        }
        limits {
          window
          usedPercent
          resetsAt
          reached
        }
      }
    }
  }
`);

/** The accounts that the devices report now, newest report first (AIS-022). */
export async function readLimits(hub: Pick<Hub, 'request'>): Promise<HubResult<readonly AgentAccount[]>> {
  const result = await hub.request(CODE_LIMITS, {});
  return result.ok ? { ok: true, value: result.value.agentUsage.accounts } : result;
}

/** How the tool row reads the limits; the page gives it, so a page with no hub shows no limit. */
export type LimitsRead = () => Promise<HubResult<readonly AgentAccount[]>>;
