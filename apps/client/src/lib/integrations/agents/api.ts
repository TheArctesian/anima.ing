import { graphql } from '$lib/hub/generated';
import type { AgentThreadLaunchProgram, CodeHubAccountsQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult, Sink } from '$lib/hub/hub';
import type { HubSignInStep } from '$lib/code/bots/api';

// The accounts of the agent programs that the hub holds (THR-341 to THR-348). An older hub answers the read with `unserved`.

const Accounts = graphql(`
  query CodeHubAccounts {
    hubAgentAccounts { id program label kind deviceId isDefault state failure lastWorkedAt lastFailedAt testing addedAt signedInAt bots }
  }
`);
const Rename = graphql(`mutation CodeHubAccountRename($id: ID!, $label: String!) { renameHubAgentAccount(id: $id, label: $label) { id } }`);
const Default = graphql(`mutation CodeHubAccountDefault($id: ID!) { setDefaultHubAgentAccount(id: $id) { id } }`);
const Remove = graphql(`mutation CodeHubAccountRemove($id: ID!) { removeHubAgentAccount(id: $id) }`);
const Test = graphql(`mutation CodeHubAccountTest($id: ID!) { testHubAgentAccount(id: $id) { id } }`);
const Copy = graphql(`
  mutation CodeHubAccountCopy($program: AgentThreadLaunchProgram!, $device: ID!, $account: ID, $label: String) {
    copyAgentSignInToHub(program: $program, device: $device, account: $account, label: $label) { copiedAt }
  }
`);
const AddKey = graphql(`
  mutation CodeHubAccountKey($program: String!, $key: String!, $account: ID, $label: String) {
    addHubAgentAccountKey(program: $program, key: $key, account: $account, label: $label) { id }
  }
`);
const SignIn = graphql(`
  subscription CodeHubAccountSignIn($program: AgentThreadLaunchProgram!, $account: ID, $label: String) {
    hubAgentSignIn(program: $program, account: $account, label: $label) { session state url code expiresAt }
  }
`);
const Reply = graphql(`mutation CodeHubAccountSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }`);

export type HubAccount = CodeHubAccountsQuery['hubAgentAccounts'][number];

/** Where a new value goes: an account that exists, or a new one with this name. With neither, the default or first account of the program. */
export interface Target {
  readonly account?: string;
  readonly label?: string;
}

function pick<T, K extends keyof T>(result: HubResult<T>, key: K): HubResult<T[K]> {
  return result.ok ? { ok: true, value: result.value[key] } : result;
}

/** Each change is for a person only, in the app or a browser. A caller reads the list again after it. */
export function accountsApi(hub: Pick<Hub, 'request' | 'subscribe'>) {
  return {
    list: async () => pick(await hub.request(Accounts, {}), 'hubAgentAccounts'),
    rename: async (id: string, label: string) => pick(await hub.request(Rename, { id, label }), 'renameHubAgentAccount'),
    setDefault: async (id: string) => pick(await hub.request(Default, { id }), 'setDefaultHubAgentAccount'),
    remove: async (id: string) => pick(await hub.request(Remove, { id }), 'removeHubAgentAccount'),
    test: async (id: string) => pick(await hub.request(Test, { id }), 'testHubAgentAccount'),
    copy: async (program: AgentThreadLaunchProgram, device: string, target: Target) => pick(await hub.request(Copy, { program, device, ...target }), 'copyAgentSignInToHub'),
    /** The hub seals the key and never gives it back. It does not test it (THR-344). */
    saveKey: async (program: AgentThreadLaunchProgram, key: string, target: Target) => pick(await hub.request(AddKey, { program, key, ...target }), 'addHubAgentAccountKey'),
    signIn: (target: Target) => ({
      start: (program: AgentThreadLaunchProgram, sink: Sink<HubSignInStep>) =>
        hub.subscribe(SignIn, { program, ...target }, { next: (step) => sink.next(step.hubAgentSignIn), error: sink.error, complete: sink.complete }, { retry: false }),
      reply: async (session: string, code: string) => pick(await hub.request(Reply, { session, code }), 'replyHubAgentSignIn'),
    }),
  };
}

export type AccountsApi = ReturnType<typeof accountsApi>;
