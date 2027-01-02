import { visit, type DocumentNode } from 'graphql';
import { graphql } from '$lib/hub/generated';
import type {
  AgentThreadLaunchProgram, BotImportInput, BotInput, CodeBotFieldsFragment, CodeFixedBotFieldsFragment, CodeBotImportPreviewQuery, CodeBotTriggerFieldsFragment, CodeBotChoicesQuery, CodeHubRunnerQuery,
  CodeHubSignInsQuery, CodeHubSignInSubscription, CodeSignInSourcesQuery,
} from '$lib/hub/generated/graphql';
import type { Hub, HubResult, Sink } from '$lib/hub/hub';

// The bots of Code (THR-261 to THR-284; K1 of R-768): the one GraphQL client of the domain `bots` in the client.

graphql(`
  fragment CodeFixedBotFields on Bot {
    id
    name
    handle
    program
    projectId
    repositoryId
    place { deviceId folder }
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
    terms { confirmedAt revision program place { deviceId folder } }
    hubLoadWarning
    revision
    createdAt
    changedAt
  }
`);

graphql(`
  fragment CodeBotFields on Bot {
    ...CodeFixedBotFields
    hubAccount: account
    localModel
    pauseCause
    pauseReason
    place { anyDevice }
    terms { place { anyDevice } }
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
const FixedBots = graphql(`
  query CodeFixedBots {
    bots { ...CodeFixedBotFields }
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
const FixedMake = graphql(`mutation CodeFixedBotMake($input: BotInput!) { makeBot(input: $input) { ...CodeFixedBotFields } }`);
const Change = graphql(`
  mutation CodeBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeBotFields } }
`);
const FixedChange = graphql(`
  mutation CodeFixedBotChange($id: ID!, $revision: Int!, $input: BotInput!) { changeBot(id: $id, revision: $revision, input: $input) { ...CodeFixedBotFields } }
`);
const Confirm = graphql(`
  mutation CodeBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeBotFields } }
`);
const FixedConfirm = graphql(`
  mutation CodeFixedBotConfirm($id: ID!, $revision: Int!, $hubLoad: Boolean!) { confirmBotTerms(id: $id, revision: $revision, hubLoad: $hubLoad) { ...CodeFixedBotFields } }
`);
const Pause = graphql(`mutation CodeBotPause($id: ID!) { pauseBot(id: $id) { ...CodeBotFields } }`);
const FixedPause = graphql(`mutation CodeFixedBotPause($id: ID!) { pauseBot(id: $id) { ...CodeFixedBotFields } }`);
const Resume = graphql(`mutation CodeBotResume($id: ID!) { resumeBot(id: $id) { ...CodeBotFields } }`);
const FixedResume = graphql(`mutation CodeFixedBotResume($id: ID!) { resumeBot(id: $id) { ...CodeFixedBotFields } }`);
const Stop = graphql(`mutation CodeBotStop($id: ID!) { stopBot(id: $id) { ...CodeBotFields } }`);
const FixedStop = graphql(`mutation CodeFixedBotStop($id: ID!) { stopBot(id: $id) { ...CodeFixedBotFields } }`);
const Delete = graphql(`mutation CodeBotDelete($id: ID!, $confirm: String!) { deleteBot(id: $id, confirm: $confirm) }`);
const Askers = graphql(`
  mutation CodeBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeBotFields } }
`);
const FixedAskers = graphql(`
  mutation CodeFixedBotAskers($id: ID!, $revision: Int!, $accounts: [ID!]!) { setBotAskers(id: $id, revision: $revision, accounts: $accounts) { ...CodeFixedBotFields } }
`);
const CopySignIn = graphql(`
  mutation CodeHubSignInCopy($program: AgentThreadLaunchProgram!, $device: ID!) { copyAgentSignInToHub(program: $program, device: $device) { program deviceId copiedAt } }
`);
const RemoveSignIn = graphql(`mutation CodeHubSignInRemove($program: AgentThreadLaunchProgram!) { removeHubAgentSignIn(program: $program) }`);
const SignIn = graphql(`
  subscription CodeHubSignIn($program: AgentThreadLaunchProgram!) { hubAgentSignIn(program: $program) { session state url code expiresAt } }
`);
const SignInReply = graphql(`mutation CodeHubSignInReply($session: ID!, $code: String!) { replyHubAgentSignIn(session: $session, code: $code) }`);

export type Bot = CodeBotFieldsFragment;
export type BotTrigger = CodeBotTriggerFieldsFragment;
export type HubRunner = CodeHubRunnerQuery['hubRunner'];
export type HubSignIn = CodeHubSignInsQuery['hubAgentSignIns'][number];
export type HubSignInStep = CodeHubSignInSubscription['hubAgentSignIn'];
export type SignInSource = CodeSignInSourcesQuery['agentSignInSources'][number];
export type BotChoices = CodeBotChoicesQuery & { supportsAnyDevice?: boolean };
export type BotImportPreview = CodeBotImportPreviewQuery['botImportPreview'];
export type BotImportDraft = BotImportPreview['drafts'][number];
export type { AgentThreadLaunchProgram, BotImportInput, BotInput };

function pick<T, K extends keyof T>(result: HubResult<T>, key: K): HubResult<T[K]> {
  return result.ok ? { ok: true, value: result.value[key] } : result;
}

// Before TH221, null deviceId meant the hub. Only apply this conversion to the older selection.
function fixedBot(bot: CodeFixedBotFieldsFragment): Bot {
  return {
    ...bot, hubAccount: null, localModel: null, pauseCause: null, pauseReason: null, place: { ...bot.place, anyDevice: false },
    terms: bot.terms === null ? null : { ...bot.terms, place: { ...bot.terms.place, anyDevice: false } },
  };
}

function fixedAnswer(result: HubResult<CodeFixedBotFieldsFragment>): HubResult<Bot> {
  return result.ok ? { ok: true, value: fixedBot(result.value) } : result;
}

function fixedInput(input: BotInput): BotInput {
  const copy = { ...input };
  delete copy.anyDevice;
  return copy;
}

/** The fields that an older hub does not serve, newest first, and the name of the query without them. */
const LATER = [
  // Hubs before TH255 hold one sign-in for each program.
  { query: 'CodeOneAccountBots', fields: ['hubAccount'] },
  // Hubs before TH235 do not say why they paused a bot.
  { query: 'CodeUnpausedBots', fields: ['hubAccount', 'pauseCause', 'pauseReason'] },
  // Hubs between TH221 and CH23 support automatic placement. Preserve it when reading or changing bots there.
  { query: 'CodeAnyBots', fields: ['hubAccount', 'pauseCause', 'pauseReason', 'localModel'] },
] as const;

// Only drop the output selection, never the requested model in variables.
function without<T extends DocumentNode>(document: T, { query, fields }: (typeof LATER)[number]): T {
  const left: readonly string[] = fields;
  return visit(document, {
    Field: (field) => left.includes((field.alias ?? field.name).value) ? null : undefined,
    Name: (name) => name.value === 'CodeBots' ? { ...name, value: query } : undefined,
  });
}

// Keep the working query for this page and hub. Only a successful older read selects fixed placement.
function destinations(hub: Pick<Hub, 'request'>) {
  let fixedOnly = false;
  let older: (typeof LATER)[number] | null = null;
  function selection<T extends DocumentNode>(document: T): T {
    return older === null ? document : without(document, older);
  }
  /** The bots with the most fields that this hub serves. */
  async function newest() {
    let result = await hub.request(selection(Bots), {});
    if (older !== null) return result;
    for (const later of LATER) {
      if (result.ok || result.error.code !== 'unserved') return result;
      result = await hub.request(without(Bots, later), {});
      if (result.ok) older = later;
    }
    return result;
  }
  return {
    fixed: () => fixedOnly, selection,
    /** The bots, and the names of the nodes that their rows name. */
    bots: async () => {
      if (!fixedOnly) {
        const result = await newest();
        if (result.ok) {
          const nodes = new Map(result.value.devices.edges.map(({ node }) => [node.id, node.name]));
          return { ok: true as const, value: { bots: result.value.bots, nodes } };
        }
        if (result.error.code !== 'unserved') return result;
      }
      const result = await hub.request(FixedBots, {});
      if (!result.ok) return result;
      fixedOnly = true;
      const nodes = new Map(result.value.devices.edges.map(({ node }) => [node.id, node.name]));
      return { ok: true as const, value: { bots: result.value.bots.map(fixedBot), nodes } };
    },
    choices: async (): Promise<HubResult<BotChoices>> => {
      const result = await hub.request(Choices, {});
      return result.ok ? { ok: true, value: { ...result.value, supportsAnyDevice: !fixedOnly } } : result;
    },
  };
}

/** What the screens of bots ask of the hub. Each call answers with the hub's words on a refusal; none logs. */
export function botsApi(hub: Pick<Hub, 'request'>) {
  const { bots, choices, fixed, selection } = destinations(hub);
  const unsupported: HubResult<Bot> = { ok: false, error: { code: 'unserved', message: 'Choose the hub or a specific device. This hub cannot choose a device automatically.' } };
  return {
    bots, choices,
    triggers: async (bot: string) => {
      const result = await hub.request(Triggers, { bot });
      return result.ok ? { ok: true as const, value: result.value.botTriggers.nodes } : result;
    },
    runner: async () => pick(await hub.request(Runner, {}), 'hubRunner'),
    /** Person only: the hub refuses an API key and a command-line token (R-771). */
    signIns: async () => pick(await hub.request(SignIns, {}), 'hubAgentSignIns'),
    /** Reads the bots of another app (THR-292): the hub gives drafts and makes nothing. The file text goes only to the hub. */
    importPreview: async (input: BotImportInput) => pick(await hub.request(ImportPreview, { input }), 'botImportPreview'),
    /** One bot as an Anima bot file (anima.bot/1): never a sign-in, the askers, the place or the repository. */
    exportFile: async (id: string) => pick(await hub.request(Export, { id }), 'botExport'),
    make: async (input: BotInput) => {
      if (!fixed()) return pick(await hub.request(selection(Make), { input }), 'makeBot');
      if (input.anyDevice === true) return unsupported;
      return fixedAnswer(pick(await hub.request(FixedMake, { input: fixedInput(input) }), 'makeBot'));
    },
    change: async (id: string, revision: number, input: BotInput) => {
      if (!fixed()) return pick(await hub.request(selection(Change), { id, revision, input }), 'changeBot');
      if (input.anyDevice === true) return unsupported;
      return fixedAnswer(pick(await hub.request(FixedChange, { id, revision, input: fixedInput(input) }), 'changeBot'));
    },
    confirm: async (id: string, revision: number, hubLoad: boolean) => {
      if (!fixed()) return pick(await hub.request(selection(Confirm), { id, revision, hubLoad }), 'confirmBotTerms');
      return fixedAnswer(pick(await hub.request(FixedConfirm, { id, revision, hubLoad }), 'confirmBotTerms'));
    },
    pause: async (id: string) => {
      if (!fixed()) return pick(await hub.request(selection(Pause), { id }), 'pauseBot');
      return fixedAnswer(pick(await hub.request(FixedPause, { id }), 'pauseBot'));
    },
    resume: async (id: string) => {
      if (!fixed()) return pick(await hub.request(selection(Resume), { id }), 'resumeBot');
      return fixedAnswer(pick(await hub.request(FixedResume, { id }), 'resumeBot'));
    },
    stop: async (id: string) => {
      if (!fixed()) return pick(await hub.request(selection(Stop), { id }), 'stopBot');
      return fixedAnswer(pick(await hub.request(FixedStop, { id }), 'stopBot'));
    },
    remove: async (id: string, confirm: string) => pick(await hub.request(Delete, { id, confirm }), 'deleteBot'),
    /** Person only, in the app (THR-268, R-771): numeric GitHub account IDs as digits. */
    askers: async (id: string, revision: number, accounts: readonly string[]) => {
      if (!fixed()) return pick(await hub.request(selection(Askers), { id, revision, accounts: [...accounts] }), 'setBotAskers');
      return fixedAnswer(pick(await hub.request(FixedAskers, { id, revision, accounts: [...accounts] }), 'setBotAskers'));
    },
    /** Person only: the nodes that report this program, and whether the hub can copy its sign-in (K8 Section 14.2). */
    sources: async (program: AgentThreadLaunchProgram) => pick(await hub.request(Sources, { program }), 'agentSignInSources'),
    /** Person only: the hub asks the node and keeps a sealed copy; it waits at most 20 seconds (K8 Section 14, R-770). */
    copySignIn: async (program: AgentThreadLaunchProgram, device: string) => pick(await hub.request(CopySignIn, { program, device }), 'copyAgentSignInToHub'),
    /** Person only, in the app (R-771). */
    removeSignIn: async (program: AgentThreadLaunchProgram) => pick(await hub.request(RemoveSignIn, { program }), 'removeHubAgentSignIn'),
  };
}

/** The sign-in of the hub itself (IT-3, K12 Section 8.4). Person only, in the app or a browser. The hub ends it when the reader stops. */
export function hubSignInApi(hub: Pick<Hub, 'request' | 'subscribe'>) {
  return {
    /** Never tried again by itself: a second try is a new sign-in, which the person starts. */
    start: (program: AgentThreadLaunchProgram, sink: Sink<HubSignInStep>) =>
      hub.subscribe(SignIn, { program }, { next: (step) => sink.next(step.hubAgentSignIn), error: sink.error, complete: sink.complete }, { retry: false }),
    reply: async (session: string, code: string) => pick(await hub.request(SignInReply, { session, code }), 'replyHubAgentSignIn'),
  };
}

export type BotsApi = ReturnType<typeof botsApi>;
