import { mkdirSync, writeFileSync } from 'node:fs';
import { webkit, type Browser, type BrowserContext, type Page } from '@playwright/test';
import { expectPhoneFrame } from '../gallery/code-phone/phone-frame';
import { PAGE_ORIGIN } from './ports';

// Photographs every route of the design environment: `bun browser/design/capture.ts <folder> [name filter]`.

const folder = process.argv[2] ?? 'gallery-shots/design';
const only = process.argv[3];
/** `DESIGN_ORIGIN` points at `built.ts`, which answers faster than the development server. */
const ORIGIN = process.env.DESIGN_ORIGIN ?? PAGE_ORIGIN;
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148';
const DEVICE = (index: number): string => `/devices/0190a000-0000-7000-8112-${String(index).padStart(12, '0')}`;

interface View {
  readonly name: string;
  readonly path: string;
  /** Leaves the view out at the other size. */
  readonly on?: 'desktop' | 'phone';
  /** What the hub does in place of an answer. */
  readonly hub?: 'waits' | 'fails' | 'away';
  readonly act?: (page: Page) => Promise<unknown>;
}

const press = (name: string | RegExp) => (page: Page) => page.getByRole('button', { name }).first().click();
/** On the phone the tabs after the third are behind "More". */
const openTab = (name: string) => async (page: Page): Promise<void> => {
  const tabs = page.getByRole('main').getByRole('tab', { name: new RegExp(`^${name}`) }).or(page.getByRole('main').getByRole('link', { name: new RegExp(`^${name}$`) })).first();
  if (await tabs.isVisible()) {
    await tabs.click();
    return;
  }
  await page.getByRole('button', { name: /^More$/ }).last().click();
  await page.getByRole('menu').getByText(name, { exact: true }).first().click();
};
/** Presses one control after the other. */
const steps = (...names: (string | RegExp)[]) => async (page: Page): Promise<void> => {
  for (const name of names) {
    await page.getByRole('main').getByRole('button', { name }).or(page.getByRole('main').getByRole('tab', { name })).or(page.getByRole('main').getByRole('radio', { name })).or(page.getByRole('main').getByText(name, { exact: true })).first().click();
    await page.waitForTimeout(350);
  }
};
const SETTINGS = ['account', 'billing', 'hub', 'link-devices', 'notifications', 'check-defaults', 'retention', 'updates', 'remote-access', 'stay-awake', 'appearance', 'local-models', 'runner', 'mcp', 'code-appearance', 'code-shortcuts', 'code-notifications', 'integrations', 'api-keys', 'vpn'] as const;
const routes = (names: Record<string, string>): View[] => Object.entries(names).map(([name, path]) => ({ name, path }));

const VIEWS: readonly View[] = [
  ...routes({ 'devices-list': '/devices', 'devices-grid': '/devices?view=grid' }),
  { name: 'devices-no-map', path: '/devices', act: press('Map') },
  { name: 'devices-sort-menu', path: '/devices', act: press(/^Sort/) },
  { name: 'devices-tags-menu', path: '/devices', act: press('Tags') },
  { name: 'devices-set-location', path: '/devices', act: press('Set location') },
  { name: 'devices-logs-open', path: '/devices', act: press('Expand') },
  { name: 'devices-live-sessions', path: '/devices', act: press(/^Live sessions/) },
  { name: 'devices-add', path: '/devices', act: press('Add device') },
  { name: 'devices-no-match', path: '/devices?q=nothing' },
  { name: 'device-overview', path: DEVICE(3) },
  { name: 'device-down', path: DEVICE(1) },
  { name: 'device-hub', path: DEVICE(2) },
  ...['Containers', 'Checks', 'Sessions', 'Logs', 'Settings', 'Storage'].map((name): View => ({ name: `device-tab-${name.toLowerCase()}`, path: `${DEVICE(7)}?tab=${name.toLowerCase()}`, act: openTab(name) })),
  { name: 'menu-device-connect', path: DEVICE(7), act: press(/^(Ways in|More ways|Choose)/) },
  { name: 'menu-device-more-tabs', path: DEVICE(7), on: 'phone', act: press('More') },
  { name: 'device-edit', path: DEVICE(7), act: press('Edit') },
  { name: 'device-add-check', path: DEVICE(7), act: async (page) => { await openTab('Checks')(page); await press('Add check')(page); } },
  ...SETTINGS.map((name): View => ({ name: `settings-${name}`, path: `/settings#settings-${name}` })),
  ...Object.entries({
    'settings-add-channel': ['/settings#settings-notifications', 'Add channel'], 'settings-edit-channel': ['/settings#settings-notifications', 'Edit'], 'settings-delete-channel': ['/settings#settings-notifications', 'Delete'],
    'settings-create-key': ['/settings#settings-api-keys', 'Create API key'], 'settings-revoke-key': ['/settings#settings-api-keys', 'Revoke'], 'settings-invite-device': ['/settings#settings-link-devices', 'Invite device'],
    'settings-sign-out': ['/settings#settings-account', 'Sign out'], 'settings-leave-hub': ['/settings#settings-hub', 'Leave this hub'],
    'projects-by-group': ['/projects', 'Group'], 'projects-left-out': ['/projects', 'Left out'], 'projects-select': ['/projects', 'Select'],
    'library-films': ['/library', 'Films'], 'library-add-book': ['/library', 'Add book'], 'library-import': ['/library', 'Import'], 'library-scan': ['/library', 'Scan'],
    'vpn-locations': ['/vpn', 'Locations'], 'vpn-profiles': ['/vpn', 'Profiles'], 'vpn-orders': ['/vpn', 'Orders'], 'vpn-settings': ['/vpn', 'Settings'],
    'hosting-deploy-compose': ['/hosting', 'Deploy Compose'], 'hosting-containers': ['/hosting', 'Containers'], 'hosting-add-route': ['/hosting/routes', 'Add a route'],
    'menu-logs-source': ['/logs', 'Source'], 'device-images': [`${DEVICE(7)}?tab=containers`, 'Images'], 'device-metrics-week': [DEVICE(7), '7 days'],
  } as Record<string, [string, string]>).map(([name, [path, ...names]]): View => ({ name, path, act: steps(...names) })),
  {
    name: 'project', path: '/projects', act: async (page) => {
      await page.getByRole('main').getByText('anima', { exact: true }).first().click();
      await page.waitForTimeout(1200);
    },
  },
  { name: 'projects-list', path: '/projects', act: (page) => page.getByRole('radio', { name: 'List', exact: true }).click() },
  { name: 'extensions-list', path: '/extensions', act: steps('List') },
  ...routes({
    code: '/code', logs: '/logs', extensions: '/extensions', settings: '/settings', projects: '/projects', library: '/library', vpn: '/vpn', builds: '/builds', 'agent-usage': '/agents/usage',
    hosting: '/hosting', 'hosting-machines': '/hosting/machines', 'hosting-machine': `/hosting/machines/${DEVICE(7).split('/').at(-1) ?? ''}`, 'hosting-projects': '/hosting/projects', 'hosting-catalogue': '/hosting/catalogue',
    'hosting-routes': '/hosting/routes', 'hosting-domain': '/hosting/routes/domain', 'hosting-storage': '/hosting/storage', 'hosting-library': '/hosting/library', 'hosting-hugging-face': '/hosting/hugging-face',
    'hosting-models': '/hosting/models', 'hosting-builds': '/hosting/builds', 'hosting-install-history': '/hosting/install-history',
    'sign-in': '/sign-in', 'hub-sign-in': '/hub-sign-in', welcome: '/welcome', 'welcome-address': '/welcome/address', 'welcome-create': '/welcome/create', 'welcome-hosted': '/welcome/hosted', 'welcome-join': '/welcome/join',
    'device-approve': '/device', 'not-found': '/no-such-page', specimen: '/specimen',
  }),
  ...(['waits', 'fails', 'away'] as const).flatMap((hub) => Object.entries({ devices: '/devices', device: DEVICE(7), logs: '/logs', projects: '/projects', hosting: '/hosting', settings: '/settings#settings-notifications' })
    .map(([name, path]): View => ({ name: `state-${hub}-${name}`, path, hub }))),
  ...routes({ 'kit-code': '/code-kit', 'kit-composer': '/code-kit/composer', 'kit-git': '/code-kit/git', 'kit-palette': '/code-kit/palette', 'kit-panel': '/code-kit/panel', 'kit-timeline': '/code-kit/timeline' }),
];

const SIZES = { desktop: { width: 1440, height: 900 }, phone: { width: 390, height: 844 } } as const;
const TALLEST = 2600;
const PAGES = 5;

interface Shot { readonly file: string; readonly name: string; readonly size: string; readonly theme: string; readonly width: number; readonly height: number; readonly text: string; readonly problem?: string }
const shots: Shot[] = [];
const failures: { size: string; theme: string; name: string; problem: string }[] = [];

/** The picture once two in a row are the same: a busy computer can still be drawing or fading a page in. */
async function still(page: Page): Promise<Buffer> {
  let last = await page.screenshot();
  for (let turn = 0; turn < 12; turn++) {
    await page.waitForTimeout(500);
    const next = await page.screenshot();
    if (next.equals(last) && turn > 0) return next;
    last = next;
  }
  return last;
}

async function shoot(context: BrowserContext, size: keyof typeof SIZES, theme: string, { name, path, hub, act }: View): Promise<void> {
  const { width, height: least } = SIZES[size];
  let page: Page | undefined;
  let problem: string | undefined;
  try {
    page = await context.newPage();
    if (hub !== undefined) await page.route('**/graphql', async (route) => {
      if (hub === 'away') await route.abort();
      if (hub === 'fails') await route.fulfill({ json: { data: null, errors: [{ message: 'The hub could not read its database.', extensions: { code: 'INTERNAL' } }] } });
    });
    await page.goto(`${ORIGIN}${path}`, { waitUntil: 'domcontentloaded' });
    await page.waitForTimeout(name.startsWith('devices') ? 3000 : 1800);
    if (size === 'phone' && name === 'code') {
      await page.getByRole('group', { name: 'Code workspace', exact: true }).waitFor({ state: 'visible' });
      await expectPhoneFrame(page);
    }
    if (act !== undefined) {
      await act(page).catch((error: unknown) => { problem = String(error).split('\n')[0]; });
      await page.waitForTimeout(700);
    }
    const whole = !name.startsWith('devices') && !name.startsWith('menu-');
    const tall = await page.evaluate(() => Math.max(document.documentElement.scrollHeight, ...[...document.querySelectorAll('main, main > *')].map((each) => each.scrollHeight)));
    const height = whole ? Math.min(TALLEST, Math.max(least, tall)) : least;
    if (height > least) {
      await page.setViewportSize({ width, height });
      await page.waitForTimeout(500);
    }
    const file = `${size}-${theme}/${name}.png`;
    writeFileSync(`${folder}/${file}`, await still(page));
    const text = (await page.evaluate(() => document.body.innerText)).replace(/\s+/g, ' ').slice(0, 260);
    shots.push({ file, name, size, theme, width, height, text, ...(problem === undefined ? {} : { problem }) });
  } catch (error) {
    failures.push({ size, theme, name, problem: String(error) });
  } finally {
    await page?.close().catch((error: unknown) => {
      failures.push({ size, theme, name, problem: 'Closing page failed. ' + String(error) });
    });
  }
}

async function capture(browser: Browser, views: readonly View[], size: keyof typeof SIZES, theme: 'light' | 'dark'): Promise<void> {
  const phone = size === 'phone';
  const context = await browser.newContext({
    viewport: SIZES[size], colorScheme: theme, reducedMotion: 'reduce', deviceScaleFactor: phone ? 2 : 1.5,
    ...(phone ? { userAgent: IPHONE, hasTouch: true, isMobile: true } : {}),
  });
  try {
    context.setDefaultTimeout(8000);
    await context.addInitScript((chosen) => { localStorage.setItem('anima.theme', chosen); }, theme);
    mkdirSync(`${folder}/${size}-${theme}`, { recursive: true });
    const waiting = views.filter(({ on }) => on === undefined || on === size);
    await Promise.all(Array.from({ length: PAGES }, async () => {
      for (let view = waiting.shift(); view !== undefined; view = waiting.shift()) await shoot(context, size, theme, view);
    }));
  } finally {
    await context.close();
  }
}

const THEMES = (process.env.DESIGN_THEMES ?? 'light,dark').split(',') as ('light' | 'dark')[];
mkdirSync(folder, { recursive: true });
try {
  const filter = only === undefined ? undefined : new RegExp(only);
  const views = VIEWS.filter(({ name }) => !filter || filter.test(name));
  if (views.length === 0) throw new Error('No views matched the requested filter.');
  const browser = await webkit.launch();
  try {
    for (const theme of THEMES) for (const size of ['desktop', 'phone'] as const) await capture(browser, views, size, theme);
  } finally {
    await browser.close();
  }
} catch (error) {
  failures.push({ size: 'all', theme: 'all', name: only ?? 'all', problem: String(error) });
}
writeFileSync(`${folder}/shots-${THEMES.join('-')}.json`, JSON.stringify(shots, null, 1));
for (const shot of shots) {
  const { size, theme, name, problem } = shot;
  if (problem !== undefined) failures.push({ size, theme, name, problem });
}
writeFileSync(`${folder}/failures-${THEMES.join('-')}.json`, JSON.stringify(failures, null, 1));
console.log(`${String(shots.length)} shots, ${String(failures.length)} capture failures`);
for (const { size, theme, name, problem } of failures) console.error(size, theme, name, problem);
if (failures.length > 0) process.exitCode = 1;
