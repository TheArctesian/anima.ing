import type { BrowserContext } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';

// Invented bots, projects and offers for the phone pictures of the Code page (TH226); every other operation goes to the synthetic hub.

const DEVICES = [
  { id: 'dev-1', name: 'studio-mac', os: 'MACOS', status: 'UP' },
  { id: 'dev-2', name: 'build-box', os: 'LINUX', status: 'UP' },
];
const PROJECTS = [
  {
    id: 'p1', name: 'anima', group: { id: 'g1', name: 'Work' },
    repositories: [{ id: 'r1', fullName: 'acme/anima', archived: false, gone: false }, { id: 'r2', fullName: 'acme/anima-site', archived: false, gone: false }],
  },
];
const LATER = new Date(Date.now() + 3_600_000).toISOString();
const TARGETS = [
  { device: 'dev-1', project: 'github.com/acme/anima', folder: '/Users/you/anima', program: 'claude_code', expiresAt: LATER },
  { device: 'dev-2', project: 'github.com/acme/anima', folder: '/srv/work/anima', program: 'claude_code', expiresAt: LATER },
];
const edges = <T>(list: readonly T[]): { edges: { node: T }[] } => ({ edges: list.map((node) => ({ node })) });

function bot(change: Record<string, unknown>): Record<string, unknown> {
  const place = { anyDevice: false, deviceId: 'dev-1', folder: '/Users/you/anima' };
  return {
    id: 'bot-1', name: 'triage', handle: '@anima-triage', program: 'claude_code', projectId: 'p1', repositoryId: 'r1', place,
    instructions: 'Read the new issues and label them.', schedule: { time: '09:00', days: ['MONDAY', 'TUESDAY', 'WEDNESDAY', 'THURSDAY', 'FRIDAY'], everyHours: null, timeZone: 'UTC' },
    events: ['MENTION', 'ISSUE_OPENED'], askers: [{ account: '1001', login: 'octo' }], workers: 2, workerCaution: 16, state: 'ACTIVE', reason: null, reasonUntil: null,
    nextAt: LATER, upcoming: [LATER], activeRun: null, activeWorkers: 0, skippedWhilePaused: 0,
    terms: { confirmedAt: '2026-12-01T08:00:00Z', revision: 3, program: 'claude_code', place }, hubLoadWarning: false, revision: 3,
    createdAt: '2026-12-01T08:00:00Z', changedAt: '2026-12-01T08:00:00Z', ...change,
  };
}

export const THREAD = {
  summary: { id: 'attention', deviceId: 'dev-1', onHub: false, program: 'codex', state: 'idle', title: 'Review checkout changes before release', activityAt: new Date().toISOString(), repository: 'storefront', question: null },
  entries: [
    { sequence: '1', content: { change: 'prompt', text: 'Can you check the checkout flow on mobile?' } },
    { sequence: '2', content: { change: 'said', event: { kind: 'message', text: 'I found a layout issue in **Order summary**. The total wraps when a discount is applied.\n\nI adjusted `Checkout.svelte` and checked both phone sizes.' } } },
    { sequence: '3', content: { change: 'prompt', text: 'Did the tests pass?' } },
    { sequence: '4', content: { change: 'said', event: { kind: 'message', text: '**12 tests passed.** The total stays on one line at 390 and 720 px.' } } },
  ],
  lastSequence: '4',
};

const ANSWERS: Readonly<Record<string, Record<string, unknown>>> = {
  CodeBots: {
    bots: [
      bot({}),
      bot({ id: 'bot-2', name: 'release-notes', handle: '@anima-release-notes', activeRun: 'run-1', activeWorkers: 2, events: ['PULL_REQUEST_OPENED'] }),
      bot({ id: 'bot-3', name: 'nightly-dependency-review', handle: '@anima-nightly-dependency-review', state: 'PAUSED', place: { anyDevice: true, deviceId: null, folder: null } }),
    ],
    devices: edges(DEVICES),
  },
  CodeBotChoices: { projects: edges(PROJECTS), devices: edges(DEVICES), agentThreadStartTargets: TARGETS },
  CodeSessionStartChoices: { projects: edges(PROJECTS), devices: edges(DEVICES), agentThreadStartTargets: TARGETS },
  CodeHubRunner: {
    hubRunner: {
      state: 'READY', version: '0.8.40', slots: 2, activeRuns: 0, programs: [{ program: 'claude_code', version: '2.1.0', installed: true }, { program: 'codex', installed: true, version: '0.91.0' }],
      memoryMib: 4096, processors: 4, seenAt: new Date().toISOString(), egress: 'RESTRICTED',
    },
  },
  MobileHubWorkspaces: { hubRunner: { persistentWorkspaces: true } },
  CodeHubSignIns: { hubAgentSignIns: [{ program: 'claude_code', deviceId: 'dev-1', copiedAt: new Date().toISOString() }] },
  CodeSignInSources: { agentSignInSources: [{ program: 'codex', deviceId: 'dev-2', state: 'SIGNED_IN', copy: 'PERMITTED' }] },
  CodeBotTriggers: { botTriggers: { nodes: [] } },
  MobileThreadInbox: { agentThreads: { nodes: [
    { id: 'attention', deviceId: 'dev-1', onHub: false, program: 'codex', state: 'needs_you', title: 'Review checkout changes', activityAt: new Date().toISOString(), repository: 'storefront', question: null },
    { id: 'next', deviceId: 'dev-2', onHub: false, program: 'claude_code', state: 'working', title: 'Run integration tests', activityAt: new Date().toISOString(), repository: 'anima', question: null },
  ], pageInfo: { hasNextPage: false, endCursor: null } } },
  CodeWorkspaceInventory: { managedNodeWorkspaces: { device: 'dev-2', available: false, workspaces: [] } },
  CodeInboxNodes: { devices: { ...edges(DEVICES), pageInfo: { hasNextPage: false, endCursor: null } } },
  DeviceHosts: { devices: { ...edges(DEVICES), pageInfo: { hasNextPage: false, endCursor: null } } },
  PhoneCodeAttention: { agentThreads: { nodes: [{ id: 'attention' }] } },
  PhoneThreadComputer: {
    agentThread: THREAD,
    device: { ...DEVICES[0], kind: 'server', distribution: null, ssh: { enabled: true, hostKey: { fingerprintSha256: 'fixture' } },
      rdp: { enabled: true }, vnc: { enabled: true } },
  },
  MobileThreadSnapshot: { agentThread: THREAD },
  MobileThreadSummaryRefresh: { agentThread: THREAD },
  MobileRemoteControl: { agentThreadControl: { thread: 'attention', offer: { process: 'p1', revision: 1, actions: ['prompt'], requests: [], stopTargets: [] } } },
  MobileRemoteOperator: { me: { id: 'operator-a' } },
  MobileRemoteTargets: { agentThreadStartTargets: [
    ...TARGETS,
    { device: 'dev-1', project: 'p2', folder: '/Users/you/Anima-Workspaces', program: 'codex', expiresAt: LATER },
  ] },
  CodeBotImportPreview: {
    botImportPreview: {
      drafts: [
        { origin: '.claude/agents/code-reviewer.md', name: 'code-reviewer', program: 'claude_code', instructions: 'Review each pull request for correctness and style.', schedule: null, events: ['PULL_REQUEST_OPENED'], leftOut: ['model', 'tools', 'mcpServers'] },
        { origin: '.claude/agents/triage.md', name: 'triage', program: 'claude_code', instructions: 'Label new issues.', schedule: null, events: ['ISSUE_OPENED'], leftOut: [] },
        { origin: '.claude/agents/weekly-dependency-and-security-report.md', name: 'weekly-dependency-and-security-report', program: 'claude_code', instructions: 'Each Monday, read the dependency updates.', schedule: { time: '09:00', days: ['MONDAY'], everyHours: null, timeZone: 'UTC' }, events: [], leftOut: ['secrets.ANTHROPIC_API_KEY', 'schedule 0 9 * * 1'] },
      ],
      skipped: [{ origin: '.claude/agents/README.md', reason: 'No frontmatter with a name.' }],
    },
  },
};

/** Answers the operations above; the synthetic hub, installed first, answers the rest. */
export async function installCodeAnswers(context: BrowserContext, longName = false): Promise<void> {
  await context.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postDataJSON() as { query?: string } | null;
    const name = /^\s*(?:query|mutation)\s+(\w+)/.exec(body?.query ?? '')?.[1] ?? '';
    const data = longName && name === 'DeviceHosts'
      ? { devices: { ...edges([{ ...DEVICES[0], name: 'LongComputerNameWithoutSpacesForLayoutTesting' }]), pageInfo: { hasNextPage: false, endCursor: null } } }
      : ANSWERS[name];
    if (data === undefined) await route.fallback();
    else await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ data }) });
  });
}
