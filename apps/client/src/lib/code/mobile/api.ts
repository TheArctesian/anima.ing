import { afterTerms, confirmTerms } from '$lib/code/terms/gate.svelte';
import type { AgentPlace } from '$lib/code/terms/place';
import { withNativeFiles, type Transfer } from './files/native';
import { graphql } from '$lib/hub/generated';
import type {
  AgentSessionStartInput, AgentThreadPartInput, AgentThreadAnswerInput, AgentThreadPromptInput, AgentThreadStartInput, AgentThreadStopInput,
  MobileRemoteControlQuery, MobileRemoteTargetsQuery, MobileLaunchReceiptFragment, MobileCommandReceiptFragment,
} from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

export { mobileCodeApi } from '$lib/agent-threads/hub/api';
export type { MobileCodeApi, ThreadEntry, ThreadSnapshot, ThreadSummary } from '$lib/agent-threads/hub/api';

const Connection = graphql(`
  query MobileCodeConnection($device: ID!) {
    agentThreadConnection(device: $device) { lastPollAt fresh files }
  }
`);

export async function codeConnection(hub: Hub, device: string) {
  const status = await hub.request(Connection, { device });
  return status.ok ? status.value.agentThreadConnection ?? null : null;
}

const Upload = graphql(`
  mutation MobileRemotePart($input: AgentThreadPartInput!) {
    uploadAgentThreadPart(input: $input)
  }
`);

graphql(`
  fragment MobileLaunchReceipt on AgentThreadLaunchReceipt {
    launch state cause thread binding firstCommand
  }
`);

graphql(`
  fragment MobileCommandReceipt on AgentThreadCommandReceipt {
    command state cause
  }
`);

const Operator = graphql(`
  query MobileRemoteOperator {
    me { id }
  }
`);

// Probe separately so a hub before TH231 can still offer temporary checkouts.
const Workspaces = graphql(`
  query MobileHubWorkspaces {
    hubRunner { persistentWorkspaces }
  }
`);

export async function canKeepWorkspace(hub: Hub): Promise<boolean> {
  const result = await hub.request(Workspaces, {});
  return result.ok && result.value.hubRunner.persistentWorkspaces;
}

const HubStart = graphql(`
  mutation MobileHubStart($input: AgentSessionStartInput!) {
    startAgentSession(input: $input) { ...MobileLaunchReceipt }
  }
`);

const Targets = graphql(`
  query MobileRemoteTargets {
    agentThreadStartTargets { nativeProfile device project folder program expiresAt }
  }
`);
const LegacyTargets = graphql(`
  query MobileLegacyTargets {
    agentThreadStartTargets { device project folder program expiresAt }
  }
`);

const LocalModels = graphql(`
  query MobileRemoteModels($device: ID!) {
    agentThreadLocalModels(device: $device)
  }
`);

export async function remoteModels(hub: Hub, device: string) {
  return select(await hub.request(LocalModels, { device }), 'agentThreadLocalModels');
}

const Launch = graphql(`
  query MobileRemoteLaunch($launch: ID!) {
    agentThreadLaunch(launch: $launch) { ...MobileLaunchReceipt }
  }
`);

const Command = graphql(`
  query MobileRemoteCommand($command: ID!) {
    agentThreadCommand(command: $command) { ...MobileCommandReceipt }
  }
`);

const Control = graphql(`
  query MobileRemoteControl($thread: ID!) {
    agentThreadControl(thread: $thread) {
      thread
      offer {
        process revision actions
        stopTargets { kind process turn }
        requests {
          kind id subject details decisions rules { selector label }
          questions { key text choices { id label } many freeText }
        }
      }
    }
  }
`);

const Start = graphql(`
  mutation MobileRemoteStart($input: AgentThreadStartInput!) {
    startAgentThread(input: $input) { ...MobileLaunchReceipt }
  }
`);

const Prompt = graphql(`
  mutation MobileRemotePrompt($input: AgentThreadPromptInput!) {
    sendAgentThreadPrompt(input: $input) { ...MobileCommandReceipt }
  }
`);

const Answer = graphql(`
  mutation MobileRemoteAnswer($input: AgentThreadAnswerInput!) {
    answerAgentThreadRequest(input: $input) { ...MobileCommandReceipt }
  }
`);

const Stop = graphql(`
  mutation MobileRemoteStop($input: AgentThreadStopInput!) {
    stopAgentThread(input: $input) { ...MobileCommandReceipt }
  }
`);

function select<T, K extends keyof T>(result: HubResult<T>, key: K): HubResult<T[K]> {
  return result.ok ? { ok: true, value: result.value[key] } : result;
}

/** A start on the hub as the person chose it in the setup; the prompt comes later. */
export interface HubStart {
  readonly project: string;
  readonly program: AgentSessionStartInput['program'];
  readonly persistWorkspace?: true;
  /** An account of the hub, or `null` for the default (THR-342), and its name for the screen only. */
  readonly account?: string | null;
  readonly accountName?: string;
}
export type StartTarget = Omit<MobileRemoteTargetsQuery['agentThreadStartTargets'][number], 'nativeProfile'> & { nativeProfile?: boolean };
export type ControlOffer = NonNullable<MobileRemoteControlQuery['agentThreadControl']['offer']>;
export type LaunchReceipt = MobileLaunchReceiptFragment;
export type CommandReceipt = MobileCommandReceiptFragment;

export function remoteCodeApi(hub: Hub) {
  const upload = async (input: AgentThreadPartInput) => select(await hub.request(Upload, { input }), 'uploadAgentThreadPart');
  return {
    async operator() {
      return select(await hub.request(Operator, {}), 'me');
    },
    async targets() {
      const result = await hub.request(Targets, {});
      return result.ok ? select(result, 'agentThreadStartTargets') : select(await hub.request(LegacyTargets, {}), 'agentThreadStartTargets');
    },
    async launch(launch: string) {
      return select(await hub.request(Launch, { launch }), 'agentThreadLaunch');
    },
    async command(command: string) {
      return select(await hub.request(Command, { command }), 'agentThreadCommand');
    },
    async control(thread: string) {
      const result = await hub.request(Control, { thread });
      if (!result.ok) return result;
      const view = result.value.agentThreadControl;
      return { ok: true as const, value: view.thread === thread ? view.offer ?? null : null };
    },
    async startHub(input: AgentSessionStartInput) {
      return select(await afterTerms(hub, () => hub.request(HubStart, { input })), 'startAgentSession');
    },
    async start(input: AgentThreadStartInput, transfer?: Transfer) {
      return withNativeFiles(upload, transfer, async (extra) => select(await afterTerms(hub, () => hub.request(Start, { input: { ...input, ...extra } })), 'startAgentThread'));
    },
    /** `at` is the agent that reads the prompt: a thread from before the confirmation asks for it once here. */
    async prompt(input: AgentThreadPromptInput, transfer?: Transfer, at?: AgentPlace) {
      const confirmed = at === undefined ? null : await confirmTerms(hub, at);
      if (confirmed?.ok === false) return confirmed;
      return withNativeFiles(upload, transfer, async (extra) => select(await hub.request(Prompt, { input: { ...input, ...extra } }), 'sendAgentThreadPrompt'));
    },
    async answer(input: AgentThreadAnswerInput) {
      return select(await hub.request(Answer, { input }), 'answerAgentThreadRequest');
    },
    async stop(input: AgentThreadStopInput) {
      return select(await hub.request(Stop, { input }), 'stopAgentThread');
    },
  };
}

export type RemoteCodeApi = ReturnType<typeof remoteCodeApi>;

export const toolList = graphql(`
    query PhoneCodeTools($device: ID!) {
      agentThreadTools(device: $device) { name version source sha256 }
    }
  `);
export const installTool = graphql(`
    mutation PhoneInstallTool($device: ID!, $sha256: String!) {
      installAgentThreadTool(device: $device, sha256: $sha256)
    }
  `);
