import { graphql } from '$lib/hub/generated';
import type {
  AgentThreadLaunchProgram, BotImportInput, BotInput, CodeBotFieldsFragment, CodeBotImportPreviewQuery, CodeBotTriggerFieldsFragment, CodeBotChoicesQuery, CodeHubRunnerQuery,
  CodeHubSignInsQuery, CodeSignInSourcesQuery,
} from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// The bots of Code (THR-261 to THR-284; K1 of R-768): the one GraphQL client of the domain `bots` in the client.

graphql(`
  fragment CodeBotFields on Bot {
    id
    name
    handle
    program
    projectId
    repositoryId
    place { anyDevice deviceId folder }
    instructions
    schedule { time days everyHours timeZone }
    events
    askers { account login }
    workers
    workerCaution
    state
    reason
    reasonUntil
    nextAt
    upcoming
    activeRun
    activeWorkers
    skippedWhilePaused
    terms { confirmedAt revision program place { anyDevice deviceId folder } }
    hubLoadWarning
    revision
    createdAt
    changedAt
  }
`);

graphql(`
  fragment CodeBotTriggerFields on BotTrigger {
    id
    bot
    kind
    reference
    repositoryId
    author
    authorLogin
    at
    outcome
    reason
    thread
  }
`);

const Bots = graphql(`
  query CodeBots {
    bots { ...CodeBotFields }
    devices(first: 200) { edges { node { id name } } }
  }
`);

const Triggers = graphql(`
  query CodeBotTriggers($bot: ID!) {
    botTriggers(bot: $bot, first: 100) { nodes { ...CodeBotTriggerFields } }
  }
`);

const Runner = graphql(`
  query CodeHubRunner {
    hubRunner { state version slots activeRuns programs { program version installed } memoryMib processors seenAt egress }
  }
`);

const SignIns = graphql(`
  query CodeHubSignIns {
    hubAgentSignIns { program deviceId copiedAt }
  }
`);

const Sources = graphql(`
  query CodeSignInSources($program: AgentThreadLaunchProgram) {
    agentSignInSources(program: $program) { deviceId program state copy reportedAt }
  }
`);

const Choices = graphql(`
  query CodeBotChoices {
    projects(first: 100) { edges { node { id name group { id name } repositories { id fullName archived gone } } } }
    devices(first: 200) { edges { node { id name os status } } }
    agentThreadStartTargets { device project folder program expiresAt }
  }
`);

const ImportPreview = graphql(`
  query CodeBotImportPreview($input: BotImportInput!) {
    botImportPreview(input: $input) {
      drafts { origin name program instructions schedule { time days everyHours timeZone } events leftOut }
      skipped { origin reason }
    }
  }
`);

const Export = graphql(`query CodeBotExport($id: ID!) { botExport(id: $id) }`);

const Make = graphql(`mutation CodeBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeBotFields } }`);
const Change = graphql(`
  mutation CodeBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeBotFields } }
`);
const Confirm = graphql(`
  mutation CodeBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeBotFields } }
`);
const Pause = graphql(`mutation CodeBotPause($id: ID!) { pauseBot(id: $id) { ...CodeBotFields } }`);
const Resume = graphql(`mutation CodeBotResume($id: ID!) { resumeBot(id: $id) { ...CodeBotFields } }`);
const Stop = graphql(`mutation CodeBotStop($id: ID!) { stopBot(id: $id) { ...CodeBotFields } }`);
const Delete = graphql(`mutation CodeBotDelete($id: ID!, $confirm: String!) { deleteBot(id: $id, confirm: $confirm) }`);
const Askers = graphql(`
  mutation CodeBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeBotFields } }
`);
const CopySignIn = graphql(`
  mutation CodeHubSignInCopy($program: AgentThreadLaunchProgram!, $device: ID!) { copyAgentSignInToHub(program: $program, device: $device) { program deviceId copiedAt } }
`);
const RemoveSignIn = graphql(`mutation CodeHubSignInRemove($program: AgentThreadLaunchProgram!) { removeHubAgentSignIn(program: $program) }`);

export type Bot = CodeBotFieldsFragment;
export type BotTrigger = CodeBotTriggerFieldsFragment;
export type HubRunner = CodeHubRunnerQuery['hubRunner'];
export type HubSignIn = CodeHubSignInsQuery['hubAgentSignIns'][number];
export type SignInSource = CodeSignInSourcesQuery['agentSignInSources'][number];
export type BotChoices = CodeBotChoicesQuery;
export type BotImportPreview = CodeBotImportPreviewQuery['botImportPreview'];
export type BotImportDraft = BotImportPreview['drafts'][number];
export type { AgentThreadLaunchProgram, BotImportInput, BotInput };

function pick<T, K extends keyof T>(result: HubResult<T>, key: K): HubResult<T[K]> {
  return result.ok ? { ok: true, value: result.value[key] } : result;
}

/** What the screens of bots ask of the hub. Each call answers with the hub's words on a refusal; none logs. */
export function botsApi(hub: Pick<Hub, 'request'>) {
  return {
    /** The bots, and the names of the nodes that their rows name. */
    bots: async () => {
      const result = await hub.request(Bots, {});
      if (!result.ok) return result;
      const nodes = new Map(result.value.devices.edges.map(({ node }) => [node.id, node.name]));
      return { ok: true as const, value: { bots: result.value.bots, nodes } };
    },
    triggers: async (bot: string) => {
      const result = await hub.request(Triggers, { bot });
      return result.ok ? { ok: true as const, value: result.value.botTriggers.nodes } : result;
    },
    runner: async () => pick(await hub.request(Runner, {}), 'hubRunner'),
    /** Person only: the hub refuses an API key and a command-line token (R-771). */
    signIns: async () => pick(await hub.request(SignIns, {}), 'hubAgentSignIns'),
    choices: () => hub.request(Choices, {}),
    /** Reads the bots of another app (THR-292): the hub gives drafts and makes nothing. The file text goes only to the hub. */
    importPreview: async (input: BotImportInput) => pick(await hub.request(ImportPreview, { input }), 'botImportPreview'),
    /** One bot as an Anima bot file (anima.bot/1): never a sign-in, the askers, the place or the repository. */
    exportFile: async (id: string) => pick(await hub.request(Export, { id }), 'botExport'),
    make: async (input: BotInput) => pick(await hub.request(Make, { input }), 'makeBot'),
    change: async (id: string, revision: number, input: BotInput) => pick(await hub.request(Change, { id, revision, input }), 'changeBot'),
    confirm: async (id: string, revision: number, hubLoad: boolean) => pick(await hub.request(Confirm, { id, revision, hubLoad }), 'confirmBotTerms'),
    pause: async (id: string) => pick(await hub.request(Pause, { id }), 'pauseBot'),
    resume: async (id: string) => pick(await hub.request(Resume, { id }), 'resumeBot'),
    stop: async (id: string) => pick(await hub.request(Stop, { id }), 'stopBot'),
    remove: async (id: string, confirm: string) => pick(await hub.request(Delete, { id, confirm }), 'deleteBot'),
    /** Person only, in the app (THR-268, R-771): numeric GitHub account IDs as digits. */
    askers: async (id: string, revision: number, accounts: readonly string[]) => pick(await hub.request(Askers, { id, revision, accounts: [...accounts] }), 'setBotAskers'),
    /** Person only: the nodes that report this program, and whether the hub can copy its sign-in (K8 Section 14.2). */
    sources: async (program: AgentThreadLaunchProgram) => pick(await hub.request(Sources, { program }), 'agentSignInSources'),
    /** Person only: the hub asks the node and keeps a sealed copy; it waits at most 20 seconds (K8 Section 14, R-770). */
    copySignIn: async (program: AgentThreadLaunchProgram, device: string) => pick(await hub.request(CopySignIn, { program, device }), 'copyAgentSignInToHub'),
    /** Person only, in the app (R-771). */
    removeSignIn: async (program: AgentThreadLaunchProgram) => pick(await hub.request(RemoveSignIn, { program }), 'removeHubAgentSignIn'),
  };
}

export type BotsApi = ReturnType<typeof botsApi>;
