import { graphql } from '$lib/hub/generated';
import type { AgentTermsAnswer, AgentTermsFieldsFragment } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';
import type { AgentPlace } from './place';

// The one-time terms confirmation of an agent on a device (BOT-038, THR-233 to THR-235, R-737).

graphql(`
  fragment AgentTermsFields on AgentTerms { program vendor verdict checkedOn url revision confirmedAt }
`);
const Terms = graphql(`
  query AgentTermsOn($device: ID) { agentTerms(device: $device) { ...AgentTermsFields } }
`);
const NamedTerms = graphql(`
  query AgentTermsOnDevice($device: ID!) {
    agentTerms(device: $device) { ...AgentTermsFields }
    device(id: $device) { name }
  }
`);
const Answer = graphql(`
  mutation AgentTermsAnswer($input: AgentTermsInput!) { answerAgentTerms(input: $input) { ...AgentTermsFields } }
`);

export type AgentTerms = AgentTermsFieldsFragment;

export interface PlaceTerms {
  /** The name of the device; null for the hub itself. */
  readonly name: string | null;
  readonly rows: readonly AgentTerms[];
}

export function agentTermsApi(hub: Pick<Hub, 'request'>) {
  return {
    async read(device: string | null): Promise<HubResult<PlaceTerms>> {
      if (device === null) {
        const result = await hub.request(Terms, { device });
        return result.ok ? { ok: true, value: { name: null, rows: result.value.agentTerms } } : result;
      }
      const result = await hub.request(NamedTerms, { device });
      return result.ok ? { ok: true, value: { name: result.value.device?.name ?? 'this device', rows: result.value.agentTerms } } : result;
    },
    async answer({ device, program }: AgentPlace, revision: string, answer: AgentTermsAnswer): Promise<HubResult<AgentTerms>> {
      const result = await hub.request(Answer, { input: { device, program, revision, answer } });
      return result.ok ? { ok: true, value: result.value.answerAgentTerms } : result;
    },
  };
}

export type AgentTermsApi = ReturnType<typeof agentTermsApi>;
