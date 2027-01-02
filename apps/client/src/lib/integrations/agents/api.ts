import { graphql } from '$lib/hub/generated';
import type { AgentThreadLaunchProgram, CodeHubAccountsQuery } from '$lib/hub/generated/graphql';
import { field, type Hub, type Sink } from '$lib/hub/hub';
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

/** Each change is for a person only, in the app or a browser. A caller reads the list again after it. */
export function accountsApi(hub: Pick<Hub, 'request' | 'subscribe'>) {
  return {
    list: () => field(hub, Accounts, 'hubAgentAccounts', {}),
    rename: (id: string, label: string) => field(hub, Rename, 'renameHubAgentAccount', { id, label }),
    setDefault: (id: string) => field(hub, Default, 'setDefaultHubAgentAccount', { id }),
    remove: (id: string) => field(hub, Remove, 'removeHubAgentAccount', { id }),
    test: (id: string) => field(hub, Test, 'testHubAgentAccount', { id }),
    copy: (program: AgentThreadLaunchProgram, device: string, target: Target) => field(hub, Copy, 'copyAgentSignInToHub', { program, device, ...target }),
    /** The hub seals the key and never gives it back. It does not test it (THR-344). */
    saveKey: (program: AgentThreadLaunchProgram, key: string, target: Target) => field(hub, AddKey, 'addHubAgentAccountKey', { program, key, ...target }),
    signIn: (target: Target) => ({
      start: (program: AgentThreadLaunchProgram, sink: Sink<HubSignInStep>) =>
        hub.subscribe(SignIn, { program, ...target }, { next: (step) => sink.next(step.hubAgentSignIn), error: sink.error, complete: sink.complete }, { retry: false }),
      reply: (session: string, code: string) => field(hub, Reply, 'replyHubAgentSignIn', { session, code }),
    }),
  };
}

export type AccountsApi = ReturnType<typeof accountsApi>;
