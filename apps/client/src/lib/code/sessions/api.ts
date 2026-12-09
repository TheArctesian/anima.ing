import { graphql } from '$lib/hub/generated';
import type { AgentSessionStartInput, CodeSessionFieldsFragment, CodeSessionContentQuery, CodeSessionTargetsQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// The agent sessions of all computers in Code (THR-286 to THR-288; K1 of R-770): the one GraphQL client of the domain.

graphql(`
  fragment CodeSessionFields on AgentSessionReference {
    id
    deviceId
    program
    sessionId
    repository
    title
    startedAt
    activityAt
    importedAt
    listed
  }
`);

const References = graphql(`
  query CodeSessionReferences($imported: Boolean, $first: Int!, $after: String) {
    agentSessionReferences(imported: $imported, first: $first, after: $after) {
      nodes { ...CodeSessionFields }
      pageInfo { hasNextPage endCursor }
    }
    devices(first: 200) { edges { node { id name } } }
  }
`);

const Content = graphql(`
  query CodeSessionContent($id: ID!, $after: String) {
    agentSessionContent(id: $id, after: $after) {
      reference { ...CodeSessionFields }
      state
      entries { sequence content }
      more
    }
  }
`);

const Targets = graphql(`query CodeSessionTargets { agentThreadStartTargets { device project folder program expiresAt } }`);

const Import = graphql(`mutation CodeSessionImport($reference: ID!) { importAgentSession(reference: $reference) { ...CodeSessionFields } }`);
const Forget = graphql(`mutation CodeSessionForget($reference: ID!) { removeAgentSessionImport(reference: $reference) }`);
const Start = graphql(`
  mutation CodeSessionStart($input: AgentSessionStartInput!) { startAgentSession(input: $input) { launch state cause thread } }
`);

export type SessionReference = CodeSessionFieldsFragment;
export type SessionContent = NonNullable<CodeSessionContentQuery['agentSessionContent']>;
export type StartTarget = CodeSessionTargetsQuery['agentThreadStartTargets'][number];
export type { AgentSessionStartInput };

/** One page of references, and the names of the nodes that they name. */
export interface ReferencePage {
  readonly references: readonly SessionReference[];
  readonly nodes: ReadonlyMap<string, string>;
  readonly after: string | null;
}

/** What the screens of sessions ask of the hub. Each call answers with the hub's words on a refusal; none logs. */
export function sessionsApi(hub: Pick<Hub, 'request'>) {
  return {
    /** `imported` true: the sessions of the inbox; false: the others, to import; at most 200 in one page. */
    references: async (imported: boolean, after: string | null = null): Promise<HubResult<ReferencePage>> => {
      const result = await hub.request(References, { imported, first: 200, after });
      if (!result.ok) return result;
      const page = result.value.agentSessionReferences;
      const nodes = new Map(result.value.devices.edges.map(({ node }) => [node.id, node.name]));
      return { ok: true, value: { references: page.nodes, nodes, after: page.pageInfo.hasNextPage ? (page.pageInfo.endCursor ?? null) : null } };
    },
    /** Person only (THR-288): the content passes through the hub from the node; the hub keeps none of it. */
    content: async (id: string, after: string | null = null): Promise<HubResult<SessionContent | null>> => {
      const result = await hub.request(Content, { id, after });
      return result.ok ? { ok: true, value: result.value.agentSessionContent } : result;
    },
    targets: async (): Promise<HubResult<readonly StartTarget[]>> => {
      const result = await hub.request(Targets, {});
      return result.ok ? { ok: true, value: result.value.agentThreadStartTargets } : result;
    },
    import: async (reference: string): Promise<HubResult<SessionReference>> => {
      const result = await hub.request(Import, { reference });
      return result.ok ? { ok: true, value: result.value.importAgentSession } : result;
    },
    forget: async (reference: string): Promise<HubResult<boolean>> => {
      const result = await hub.request(Forget, { reference });
      return result.ok ? { ok: true, value: result.value.removeAgentSessionImport } : result;
    },
    start: async (input: AgentSessionStartInput) => {
      const result = await hub.request(Start, { input });
      return result.ok ? { ok: true as const, value: result.value.startAgentSession } : result;
    },
  };
}

export type SessionsApi = ReturnType<typeof sessionsApi>;
