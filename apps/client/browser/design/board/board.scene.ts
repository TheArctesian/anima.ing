import { mkdirSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import inventory from '../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { ENTRIES } from '../../../src/lib/catalogue/fixtures/entries';
import { installCodeAnswers } from '../../gallery/code-phone/answers';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../gallery/threads/scenario';
import { DEVICE_IDS } from '../../acceptance/screens';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const OUT = process.env['BOARD_OUT'] ?? 'gallery-shots/board';
const TREE = process.env['BOARD_TREE'] ?? 'dev';
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148';
const ago = (minutes: number): string => new Date(Date.now() - minutes * 60_000).toISOString();
type Answers = Record<string, (variables: Record<string, unknown>) => unknown>;

async function answer(page: Page, answers: Answers): Promise<void> {
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postDataJSON() as { query: string; variables: Record<string, unknown> };
    const found = answers[/(?:query|mutation) (\w+)/u.exec(body.query)?.[1] ?? ''];
    await (found === undefined ? route.fallback() : route.fulfill({ json: { data: found(body.variables ?? {}) } }));
  });
}
const button = (page: Page, name: string | RegExp) => page.getByRole('button', { name }).first();

const LIMITS = { currency: 'EUR', monthlyLimit: 40, mostServers: 6, monthlyCost: 12.4, unpricedServers: 0 };
const HETZNER = { id: 'a1', label: 'Studio', state: 'CONNECTED', fault: null, ...LIMITS, provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false } };
const HOME = { id: 'a2', label: 'Home lab', state: 'CONNECTED', fault: null, ...LIMITS, monthlyCost: 0, provider: { key: 'proxmox', name: 'Proxmox VE', sizedByHand: true } };
const server = (id: string, name: string, state: string, more: object = {}) => ({
  id, name, providerId: id, imported: false, location: 'fsn1', type: 'cx23', state, fault: null, deleteAt: null, idleMinutes: null, endFault: null, device: state === 'JOINED' ? { id: 'd1' } : null,
  account: { id: 'a1', label: 'Studio', provider: { name: 'Hetzner Cloud' } }, takesInstall: false, ...more,
});
const SIZE = { cores: 2, memoryMb: 4096, diskGb: 40 };
const cloud: Answers = {
  CloudAccounts: () => ({ cloudAccounts: [HETZNER, HOME] }),
  CloudServers: () => ({ cloudServers: [server('s1', 'web-1', 'JOINED'), server('s2', 'build-2', 'JOINED', { deleteAt: ago(-60 * 20) }), server('s3', 'worker-3', 'CREATED', { takesInstall: true })] }),
  CloudProviders: () => ({ cloudProviders: [{ key: 'hetzner', name: 'Hetzner Cloud', fields: [{ key: 'token', label: 'API token', secret: true, file: false, required: true, help: 'A Read & Write token.', link: 'https://console.hetzner.com/', choices: [] }] }] }),
  CloudAccountOptions: () => ({ cloudAccountOptions: {
    currency: 'EUR', locations: [{ id: 'fsn1', name: 'Falkenstein' }, { id: 'ash', name: 'Ashburn' }],
    types: [{ ...SIZE, id: 'cx23', name: 'CX23', prices: [{ location: 'fsn1', hourly: 0.0066, monthly: 4 }] }, { ...SIZE, id: 'cx33', name: 'CX33', cores: 4, prices: [{ location: 'fsn1', hourly: 0.012, monthly: 8 }] }],
    images: [{ id: 'ubuntu', name: 'Ubuntu 24.04', location: null }], sshKeys: [{ id: 'k1', name: 'laptop' }],
  } }),
  CloudFoundServers: () => ({ cloudFoundServers: [
    { id: '7', name: 'Shop front', suggestedName: 'shop-front', location: 'fsn1', type: 'cx33', state: 'RUNNING', device: null },
    { id: '8', name: 'mail', suggestedName: 'mail', location: 'fsn1', type: 'cx23', state: 'RUNNING', device: null },
  ] }),
};
async function openCloud(page: Page): Promise<void> {
  await answer(page, cloud);
  await page.goto(`${HUB_ORIGIN}/devices`);
  await page.getByRole('button', { name: 'Add device' }).first().click();
  await button(page, 'Server in your own cloud').click();
  await expect(page.getByRole('heading', { name: 'Accounts' })).toBeVisible();
}

const CHAT = { model: 'qwen3-14b', cloud: TREE === 'dev' ? ['@claude/opus', '@claude/sonnet'] : ['@claude/opus', '@claude/sonnet', '@chatgpt/gpt-6.1-terra'], prompt: 'Which machine should run the nightly backup?',
  reply: 'Use **nas**. It is on all night and has the most free space.\n\n| Machine | Free | On at night |\n| --- | --- | --- |\n| nas | 6.2 TiB | Yes |\n| workbench | 410 GiB | No |\n\nKeep the job at 02:30, after the updates.' };
async function openChat(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Message' })).toBeVisible();
}
async function pickCloud(page: Page, name: RegExp): Promise<void> {
  await openChat(page);
  await button(page, /^Model, /).click();
  await page.getByRole('dialog', { name: 'Model' }).getByRole('option', { name }).click();
  await page.getByRole('textbox', { name: 'Message' }).fill(CHAT.prompt);
  await page.keyboard.press('Enter');
  await expect(page.getByRole('dialog', { name: /^Send to/ })).toBeVisible();
}

const NONE = { settledAt: null, unsettledAt: null, snoozedAt: null, snoozedUntil: null, wokeAt: null };
const row = ({ minutes, ...about }: { id: string; title: string; state: string; program: string; repository: string; minutes: number }) => ({
  ...about, deviceId: 'dev-2', onHub: false, activityAt: ago(minutes), promptedAt: ago(minutes + 4), question: null, marks: NONE });
const ROWS = [
  row({ id: 'grok-1', title: 'Tidy the order summary', state: 'idle', program: 'grok', repository: 'storefront', minutes: 5 }),
  row({ id: 'codex-1', title: 'Run the integration tests', state: 'working', program: 'codex', repository: 'storefront', minutes: 9 }),
  row({ id: 'claude-1', title: 'Read the audit and list the open points', state: 'idle', program: 'claude_code', repository: 'anima', minutes: 42 }),
];
const said = (sequence: number, text: string) => ({ sequence: String(sequence), content: { change: 'said', event: { kind: 'message', text } } });
const asked = (sequence: number, text: string) => ({ sequence: String(sequence), content: { change: 'prompt', text } });
const ENTRIES_OF = [asked(1, 'The order summary repeats the address. Tidy it.'), said(2, 'The address now shows once, under the name. I changed `OrderSummary.svelte` and its test.'), asked(3, 'Does it still fit a phone?'), said(4, 'Yes. I checked 390 and 320 px; the total stays on one line.')];
const threads: Answers = {
  MobileThreadInbox: () => ({ agentThreads: { nodes: ROWS, pageInfo: { hasNextPage: false, endCursor: null } } }),
  MobileThreadSnapshot: ({ id }) => ({ agentThread: { summary: ROWS.find((each) => each.id === id), entries: ENTRIES_OF, lastSequence: '4' } }),
  MobileThreadSummaryRefresh: ({ id }) => ({ agentThread: { summary: ROWS.find((each) => each.id === id), lastSequence: '4' } }),
};
async function openThreads(page: Page): Promise<void> {
  await answer(page, threads);
  await page.goto(`${HUB_ORIGIN}/code`);
  await expect(page.getByText('Tidy the order summary').first()).toBeVisible();
}

const update = { version: '10.11.4', revision: 7, notes: [{ version: '10.11.4', note: 'Fixes playback after a restart.' }, { version: '10.11.3', note: 'The cache moves to its own volume.' }],
  changes: [{ file: 'compose.yaml', diff: '--- installed\n+++ offered\n@@ -4,6 +4,7 @@\n   web:\n-    image: jellyfin/jellyfin:10.11.2\n+    image: jellyfin/jellyfin:10.11.4\n     volumes:\n       - config:/config\n+      - cache:/cache\n' }] };
const apply = (id: string, step: string | null, state: string, cancellable: boolean) => ({ id, applicationId: `0190a000-0000-7000-8002-0000000000${id}`, deviceId: inventory.readable.id, state, reason: null, health: null, queuedAt: ago(2), step, cancellable, cancel: null, name: 'jellyfin' });
const hosting: Answers = {
  HostingMachines: () => ({ devices: { edges: [inventory.readable].map((machine) => ({ node: { ...machine, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } } })), pageInfo: { hasNextPage: false, endCursor: null } } }),
  Containers: () => ({ containers: inventory.containers.slice(0, 5).map((member) => ({ ...member, image: 'example.invalid/mosaic:1', actionsAvailable: true, status: '', ports: [], createdAt: null, composeService: null, composeWorkingDir: null, composeFiles: [], composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [] })) }),
  HostingApplies: () => ({ applicationApplies: [apply('b1', 'pull_and_start', 'running', true), apply('b2', null, 'queued', true)] }),
  HostingCatalogueApplications: () => ({ catalogueApplications: [{ applicationId: inventory.managed, entryId: 'mosaic', name: 'Mosaic', version: '10.11.2', revision: 5, state: 'UPDATE', deprecated: null, update }] }),
};
async function openHosting(page: Page): Promise<void> {
  await answer(page, hosting);
  await page.goto(`${HUB_ORIGIN}/hosting`);
  await expect(button(page, /^mosaic on atlas/)).toBeVisible();
  await page.waitForTimeout(1200);
}
async function openApplication(page: Page): Promise<void> {
  await openHosting(page);
  await button(page, /^mosaic on atlas/).click();
  await expect(button(page, /^Update to 10\.11\.4/)).toBeVisible();
}
async function openEntry(page: Page): Promise<void> {
  const changed = ENTRIES.map((entry) => (entry.id === 'jellyfin' ? { ...entry, deprecated: { note: 'Its publisher ended this image in November 2026.', replacement: { id: 'owntracks-recorder', name: 'OwnTracks Recorder' } } } : entry));
  await answer(page, { ...hosting, CatalogueEntries: () => ({ catalogueEntries: changed }), CatalogueHardware: () => ({ capabilities: [{ device: { id: inventory.readable.id }, hardware: { systemMemoryBytes: 8589934592, dedicatedMemoryBytes: null, freeDiskBytes: 214748364800, backends: [] } }] }), CatalogueMachinePlatform: () => ({ catalogueEntry: { platformFit: { code: 'NOT_FOR_THIS_PROCESSOR', platform: 'linux/arm64', services: ['web'] } } }) });
  await page.goto(`${HUB_ORIGIN}/hosting/catalogue`);
  await button(page, 'View jellyfin recipe').click();
  await page.waitForTimeout(1200);
}

async function draftCard(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('button', { name: /Why does the gates run stop at limits/ }).first().click({ position: { x: 24, y: 12 } });
  await expect(page.getByRole('region', { name: 'Conversation' }).getByText(/So the way out of a failed limit/)).toBeVisible();
  const state = EVERY_STATE.running.find((each) => each['id'] === IDS.talked);
  const output = JSON.stringify({ draft: { name: 'Nightly gates', program: 'codex', instructions: 'Run the gates each night and open an issue when one fails.', schedule: { time: '02:30', days: ['MON', 'TUE', 'WED', 'THU', 'FRI'], timeZone: 'Europe/London' }, anyDevice: true }, missing: ['repository'] });
  await page.evaluate(({ thread, state, output }) => {
    const send = (detail: unknown): void => { window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail })); };
    const event = (seq: number, value: unknown): void => { send({ thread, seq, change: 'said', event: value }); };
    send({ thread, seq: 997, change: 'prompt', text: 'Make a bot that runs the gates each night.', source: 'person' });
    event(998, { kind: 'tool_call', id: 'd1', name: 'mcp__anima__anima_bot_draft', input: '{}', parent: null });
    event(999, { kind: 'tool_output', id: 'd1', output, failed: false, parent: null });
    event(1000, { kind: 'message', text: 'Here is a draft. It still needs a repository.', parent: null });
    event(1001, { kind: 'turn_ended', outcome: 'completed', detail: null });
    send({ thread, seq: 1002, change: 'state', state: 'idle', row: { ...state, state: 'idle', started: new Date(Date.now() - 60_000).toISOString() } });
  }, { thread: IDS.talked, state, output });
  await expect(page.getByRole('group', { name: 'Bot draft' })).toBeVisible();
}

let hub: Awaited<ReturnType<typeof installSyntheticHub>>;
async function located(page: Page): Promise<void> {
  for (const id of [DEVICE_IDS.macMini, DEVICE_IDS.nas]) hub.position(id, 51.51, -0.12);
  await page.goto(`${HUB_ORIGIN}/devices`);
  await expect(page.getByRole('button', { name: 'Set location', exact: true })).toBeVisible();
}
async function editLocation(page: Page): Promise<void> {
  await located(page);
  for (const id of [DEVICE_IDS.macMini, DEVICE_IDS.nas]) {
    await page.getByRole('button', { name: 'Set location', exact: true }).click();
    await page.getByLabel('Device', { exact: true }).selectOption(id);
    await page.getByLabel('Location name').fill('Studio');
    await page.getByLabel('Latitude').fill('51.51');
    await page.getByLabel('Longitude').fill('-0.12');
    await page.getByRole('button', { name: 'Save to hub' }).click();
    await expect(page.getByLabel('Device', { exact: true })).toBeHidden();
  }
  await page.getByRole('button', { name: 'Set location', exact: true }).click();
  await page.getByLabel('Device', { exact: true }).selectOption(DEVICE_IDS.macMini);
}

interface Scene { readonly name: string; readonly on?: 'desktop' | 'phone'; readonly tree?: string; readonly open: (page: Page) => Promise<unknown> }
const CLOUD: readonly Scene[] = [
  { name: 'cloud-servers', open: openCloud },
  { name: 'cloud-connect', open: async (page) => { await openCloud(page); await button(page, 'Connect account').click(); await expect(page.getByLabel(/API token/)).toBeVisible(); } },
  { name: 'cloud-new-server', open: async (page) => { await openCloud(page); await button(page, 'New server').click(); await expect(page.getByText('Delete it automatically')).toBeVisible(); } },
  { name: 'cloud-import', open: async (page) => { await openCloud(page); await button(page, 'Import server').click(); await expect(page.getByText('Shop front')).toBeVisible(); } },
];
const SCENES: readonly Scene[] = [
  ...CLOUD.map((scene) => ({ ...scene, tree: 'dev' })),
  { name: 'chat-empty', on: 'desktop', tree: 'dev', open: openChat },
  { name: 'chat-models', on: 'desktop', tree: 'dev', open: async (page) => { await openChat(page); await button(page, /^Model, /).click(); await expect(page.getByRole('dialog', { name: 'Model' })).toBeVisible(); } },
  { name: 'chat-reply', on: 'desktop', tree: 'dev', open: async (page) => { await openChat(page); await page.getByRole('textbox', { name: 'Message' }).fill(CHAT.prompt); await page.keyboard.press('Enter'); await expect(page.getByRole('cell', { name: '6.2 TiB' })).toBeVisible(); } },
  { name: 'chat-send-cloud', on: 'desktop', tree: 'dev', open: (page) => pickCloud(page, /Claude Opus/) },
  { name: 'phone-threads', on: 'phone', tree: 'dev', open: openThreads },
  { name: 'phone-thread', on: 'phone', tree: 'dev', open: async (page) => { await openThreads(page); await page.getByText('Tidy the order summary').first().click(); await expect(page.getByText(/the total stays on one line/)).toBeVisible(); } },
  { name: 'phone-snooze', on: 'phone', tree: 'dev', open: async (page) => { await openThreads(page); await button(page, /^Snooze Tidy/).click(); await expect(page.getByRole('dialog', { name: 'Snooze' })).toBeVisible(); } },
  { name: 'join-chat-models', on: 'desktop', tree: 'join', open: async (page) => { await openChat(page); await button(page, /^Model, /).click(); await expect(page.getByRole('option', { name: /GPT-6.1/ })).toBeVisible(); } },
  { name: 'join-chat-send', on: 'desktop', tree: 'join', open: (page) => pickCloud(page, /GPT-6.1/) },
  { name: 'join-cloud-servers', tree: 'join', open: openCloud },
  { name: 'join-hosting', tree: 'join', open: openHosting },
  { name: 'join-update', tree: 'join', open: async (page) => { await openApplication(page); await button(page, /^Update to 10\.11\.4/).click(); await expect(page.getByText('Fixes playback after a restart.')).toBeVisible(); } },
  { name: 'join-application', tree: 'join', open: openApplication },
  { name: 'join-entry', tree: 'join', open: openEntry },
  { name: 'join-entry-fit', tree: 'join', open: async (page) => { await openEntry(page); const fit = page.getByText(/Not for this processor/).first(); await expect(fit).toBeVisible(); await fit.scrollIntoViewIfNeeded(); } },
  { name: 'atlas-map', on: 'desktop', tree: 'atlas', open: located },
  { name: 'atlas-location', on: 'desktop', tree: 'atlas', open: editLocation },
  { name: 'atlas-pins', on: 'desktop', tree: 'atlas', open: async (page) => { await editLocation(page); await page.getByText(/Review manual pins/).click(); for (const name of [/^mac-mini/, /^nas/i]) await page.getByRole('checkbox', { name }).check(); } },
  { name: 'atlas-overview', tree: 'atlas', open: async (page) => { await located(page).catch(() => undefined); await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.macMini}`); await page.getByText('Device details', { exact: true }).first().click(); const part = page.getByText(/High confidence/).first(); await expect(part).toBeVisible(); await part.scrollIntoViewIfNeeded(); } },
  { name: 'bots-draft', on: 'desktop', tree: 'bots', open: draftCard },
  { name: 'bots-form', on: 'desktop', tree: 'bots', open: async (page) => { await draftCard(page); await button(page, 'Review in New bot').click(); await expect(page.getByRole('dialog')).toBeVisible(); } },
];

for (const size of ['desktop', 'phone'] as const) for (const theme of ['light', 'dark'] as const) test.describe(`${size}-${theme}`, () => {
  const phone = size === 'phone';
  test.use({ viewport: phone ? { width: 390, height: 844 } : { width: 1440, height: 900 }, colorScheme: theme, deviceScaleFactor: phone ? 2 : 1.5, ...(phone ? { userAgent: IPHONE, hasTouch: true } : {}) });
  for (const scene of SCENES.filter(({ on, tree }) => (on === undefined || on === size) && tree === TREE)) test(scene.name, async ({ context, page }) => {
    if (process.env['PROBE']) { page.on('console', (m) => { console.log('C', m.text().slice(0, 300)); }); page.on('pageerror', (e) => { console.log('E', String(e).slice(0, 400)); }); }
    await context.addInitScript((chosen) => { localStorage.setItem('anima.theme', chosen); }, theme);
    if (!phone) {
      await installDesktopShell(context, TREE === 'bots' ? { ...EVERY_STATE, running: EVERY_STATE.running.map((each) => (each['started'] === '@-0.7' ? { ...each, started: '@-1' } : each)) } : { ...EVERY_STATE, plainChat: CHAT });
      await context.addInitScript(() => { Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined }); });
    }
    if (scene.name.startsWith('phone-')) await installDesktopShell(context, EVERY_STATE);
    hub = await installSyntheticHub(context);
    if (scene.name.startsWith('phone-')) await installCodeAnswers(context);
    await hub.signIn();
    const folder = `${OUT}/${size}-${theme}`;
    mkdirSync(folder, { recursive: true });
    try { await scene.open(page); } catch (error) { await page.screenshot({ path: `${OUT}/fail-${size}-${theme}-${scene.name}.png` }); throw error; }
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(1500);
    await page.screenshot({ path: `${folder}/${scene.name}.png` });
  });
});
