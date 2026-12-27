// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { failure, fakeHub, ok } from '$lib/access/access.fixture';
import { TOKEN_KEPT_AFTER_LOGOUT } from '$lib/access/sign-out';
import { markHosted } from '$lib/hosted/mark';
import { SETTINGS } from '$lib/nav/nav';
import { BROWSER, DESKTOP_MAC, MOBILE, MOBILE_APPLE } from '$lib/platform/answers.fixture';
import type { Capabilities } from '$lib/platform/platform';
import Page from './+page.svelte';

const mocks = vi.hoisted(() => ({
  hub: undefined as unknown,
  clearAccessToken: vi.fn(),
  goToSignIn: vi.fn(),
  loadClientAt: vi.fn(),
  platform: undefined as Capabilities | undefined,
}));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('$lib/desktop/token', () => ({ clearAccessToken: mocks.clearAccessToken }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => mocks.platform }));
vi.mock('$lib/access/navigation', () => ({ goToSignIn: mocks.goToSignIn, loadClientAt: mocks.loadClientAt }));
// Stand-ins for rows that need the shell's update store (UPD-006).
vi.mock('$lib/updates/UpdatesRow.svelte', async () => ({ default: (await vi.importActual<{ default: unknown }>('$lib/updates/tests/RowStub.svelte')).default }));
vi.mock('$lib/process-log/LogFolderRow.svelte', async () => ({ default: (await vi.importActual<{ default: unknown }>('$lib/updates/tests/LogRowStub.svelte')).default }));
vi.mock('$lib/builds/BuildsRow.svelte', async () => ({ default: (await vi.importActual<{ default: unknown }>('$lib/updates/tests/RowStub.svelte')).default }));
vi.mock('$lib/api-keys/ApiKeysSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/notifications/NotificationsSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/checks/defaults/DefaultsSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/retention/RetentionSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/extensions/ExtensionsSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/sources/SourcesSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/mcp/McpSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/stay-awake/StayAwakeRows.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/link/LinkDevicesSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/link/HubLinkRow.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/local-hub/LocalHubSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/vpn/VpnSection.svelte', () => ({ default: () => undefined }));

let app: ReturnType<typeof mount> | undefined;
let hub: ReturnType<typeof fakeHub>;
const consoleSpies = (['log', 'info', 'warn', 'error', 'debug'] as const).map((name) => vi.spyOn(console, name).mockImplementation(() => undefined));

async function settled(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

async function open(answers: Parameters<typeof fakeHub>[0]): Promise<HTMLElement> {
  hub = fakeHub(answers);
  mocks.hub = hub.hub;
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(Page, { target });
  flushSync();
  await settled();
  return target;
}

function signOutButton(target: HTMLElement): HTMLButtonElement {
  const button = target.querySelector<HTMLButtonElement>('section[aria-labelledby="settings-account"] button');
  if (button === null) throw new Error('no button');
  return button;
}

beforeEach(() => {
  history.replaceState(null, '', '/settings');
  mocks.platform = BROWSER;
  mocks.clearAccessToken.mockReset().mockResolvedValue(undefined);
  mocks.goToSignIn.mockReset();
  mocks.loadClientAt.mockReset();
  for (const spy of consoleSpies) spy.mockClear();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
  localStorage.clear();
});

it('SET-001: the nav link to Settings is /settings and the page renders the h1 "Settings"', async () => {
  const target = await open({ Me: ok({ me: { username: 'ann' } }) });
  expect(SETTINGS.href).toBe('/settings');
  expect(target.querySelector('h1')?.textContent).toBe(SETTINGS.label);
});

it('R-701: the iPhone app offers Delete account on a hosted hub only, and a computer and Android do not', async () => {
  const agent = vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Mozilla/5.0 (iPhone; CPU iPhone OS 27_0 like Mac OS X)');
  const account = async (platform: Capabilities, hosted: boolean): Promise<string> => {
    mocks.platform = platform;
    localStorage.clear();
    if (hosted) markHosted(localStorage, hub.hub.address.origin);
    const text = (await open({ Me: ok({ me: { username: 'ann' } }) })).querySelector('section[aria-labelledby="settings-account"]')?.textContent ?? '';
    if (app !== undefined) await unmount(app);
    app = undefined;
    return text;
  };
  try {
    hub = fakeHub({});
    const apple = await account(MOBILE_APPLE, true);
    expect(apple).toContain('Delete account');
    expect(apple).toContain('Privacy policy');
    const ownHub = await account(MOBILE_APPLE, false);
    expect(ownHub).not.toContain('Delete account');
    expect(ownHub).toContain('Privacy policy');
    expect(await account(MOBILE, true)).not.toContain('Delete account');
    agent.mockReturnValue('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)');
    const computer = await account(DESKTOP_MAC, true);
    expect(computer).not.toContain('Delete account');
    expect(computer).not.toContain('Privacy policy');
  } finally {
    agent.mockRestore();
  }
});

function sections(target: HTMLElement): HTMLElement[] {
  return [...target.querySelectorAll<HTMLElement>('section[aria-labelledby]')];
}

function sectionHeadings(target: HTMLElement): string[] {
  return sections(target).map((section) => section.querySelector(`h2[id="${section.getAttribute('aria-labelledby') ?? ''}"]`)?.textContent ?? '');
}

function readable(element: Element): string {
  const copy = element.cloneNode(true) as Element;
  for (const hidden of copy.querySelectorAll('[aria-hidden="true"]')) hidden.remove();
  return copy.textContent.trim();
}

function sectionTexts(target: HTMLElement, heading: string): string[] {
  const section = sections(target).find((each) => each.querySelector('h2')?.textContent === heading);
  if (section === undefined) throw new Error(`no ${heading} section`);
  return [...section.querySelectorAll('h2, p, label, span.name, button, option')].map(readable);
}

it('SET-004: search finds controls by their terms, opens only their category, and follows history', async () => {
  const target = await open({ Me: ok({ me: { username: 'ann' } }) });
  const visible = () => sections(target).filter((section) => section.closest('[hidden]') === null).map((section) => section.querySelector('h2')?.textContent);
  expect(visible()).toEqual(['Account']);
  const search = target.querySelector<HTMLInputElement>('input[type="search"]');
  if (search === null) throw new Error('Settings search missing');
  const group = [...target.querySelectorAll<HTMLButtonElement>('nav button')].find((button) => button.textContent.includes('This computer'));
  group?.click();
  flushSync();
  expect(group?.getAttribute('aria-expanded')).toBe('false');
  search.value = 'font';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  const appearance = target.querySelector<HTMLAnchorElement>('nav[aria-label="Settings sections"] a[href="#settings-appearance"]');
  expect(appearance).not.toBeNull();
  expect(target.querySelector('nav[aria-label="Settings sections"] a[href="#settings-account"]')).toBeNull();
  appearance?.click();
  flushSync();
  expect(visible()).toEqual(['Appearance']);
  expect(location.hash).toBe('#settings-appearance');
  history.replaceState(null, '', '#settings-account');
  window.dispatchEvent(new PopStateEvent('popstate'));
  flushSync();
  expect(visible()).toEqual(['Account']);
  search.value = 'no such setting';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  expect(target.querySelector('nav [role="status"]')?.textContent).toContain('No settings match');
});

it('SET-001, UPD-006, BLD-020: the desktop app adds the Updates section after Appearance, holding the update, log folder and Builds rows', async () => {
  mocks.platform = DESKTOP_MAC;
  const target = await open({ Me: ok({ me: { username: 'ann' } }) });
  expect(sectionHeadings(target)).toEqual(['Account', 'Hub', 'Notifications', 'Default check settings', 'Data retention', 'Machine updates', 'Remote access', 'Voice control', 'Stay awake', 'Appearance', 'Local models', 'App and tools', 'MCP', 'Code appearance', 'Code shortcuts', 'Code notifications', 'Integrations', 'API keys', 'VPN', 'Outside connections']);
  const search = target.querySelector<HTMLInputElement>('input[type="search"]');
  if (search === null) throw new Error('Settings search missing');
  search.value = 'updates';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  target.querySelector<HTMLAnchorElement>('nav a[href="#settings-updates"]')?.click();
  flushSync();
  const updates = target.querySelector('section[aria-labelledby="settings-updates"]');
  expect(updates?.closest('[hidden]')).toBeNull();
  expect(updates?.querySelectorAll('[data-stub]')).toHaveLength(3);
});

it('AWK-004: the desktop app shows the Stay awake section first of the sections of this computer, and the web client shows none', async () => {
  const web = await open({ Me: ok({ me: { username: 'ann' } }) });
  expect(web.querySelector('section[aria-labelledby="settings-stay-awake"]')).toBeNull();
  if (app !== undefined) await unmount(app);
  mocks.platform = DESKTOP_MAC;
  const desktop = await open({ Me: ok({ me: { username: 'ann' } }) });
  const headings = sectionHeadings(desktop);
  expect(headings.indexOf('Stay awake')).toBe(headings.indexOf('Appearance') - 1);
});

it('CLI-003: Sign out calls logout, clears the token with hub.address, then goes to sign-in', async () => {
  mocks.platform = DESKTOP_MAC;
  const target = await open({ Me: ok({ me: { username: 'ann' } }), Logout: ok({ logout: true }) });
  signOutButton(target).click();
  await settled();
  expect(hub.sent.map((request) => request.operation)).toEqual(['Me', 'Logout']);
  expect(mocks.clearAccessToken).toHaveBeenCalledWith(hub.hub.address);
  expect(mocks.goToSignIn).toHaveBeenCalledOnce();
});

it('CLI-003: Sign out clears the token and goes to sign-in even when logout fails', async () => {
  mocks.platform = DESKTOP_MAC;
  const target = await open({ Me: ok({ me: { username: 'ann' } }), Logout: failure('unreachable') });
  signOutButton(target).click();
  await settled();
  expect(mocks.clearAccessToken).toHaveBeenCalledWith(hub.hub.address);
  expect(mocks.goToSignIn).toHaveBeenCalledOnce();
});

it('API-003: an UNAUTHENTICATED me result goes to sign-in', async () => {
  await open({ Me: failure('UNAUTHENTICATED') });
  expect(mocks.goToSignIn).toHaveBeenCalledOnce();
});

it('NET-004: an unreachable hub does not go to sign-in, shows a fixed message and keeps Sign out', async () => {
  const target = await open({ Me: failure('unreachable', 'secret hub text') });
  expect(mocks.goToSignIn).not.toHaveBeenCalled();
  expect(target.querySelector('[role="alert"]')?.textContent).toBe("Can't read who is signed in.");
  expect(readable(signOutButton(target))).toBe('Sign out');
});

it('LOG-007: nothing is written to the console while signing out', async () => {
  const target = await open({ Me: ok({ me: { username: 'ann' } }), Logout: ok({ logout: true }) });
  signOutButton(target).click();
  await settled();
  for (const spy of consoleSpies) expect(spy).not.toHaveBeenCalled();
});

it('SET-002: Sign out disables the button while the hub answers, so a second click sends no second logout', async () => {
  mocks.platform = DESKTOP_MAC;
  let release: (result: ReturnType<typeof ok>) => void = () => undefined;
  const pending = new Promise<ReturnType<typeof ok>>((resolve) => {
    release = resolve;
  });
  const target = await open({ Me: ok({ me: { username: 'ann' } }), Logout: pending });
  const button = signOutButton(target);
  button.click();
  flushSync();
  expect(button.disabled).toBe(true);
  button.click();
  await settled();
  expect(hub.sent.filter((request) => request.operation === 'Logout')).toHaveLength(1);
  release(ok({ logout: true }));
  await settled();
  expect(mocks.goToSignIn).toHaveBeenCalledOnce();
});

it('MOT-007: the name, the Sign out button and the alert line are laid out before the name arrives, and stay', async () => {
  let release: (result: ReturnType<typeof ok>) => void = () => undefined;
  const pending = new Promise<ReturnType<typeof ok>>((resolve) => {
    release = resolve;
  });
  const target = await open({ Me: pending });
  const account = () => target.querySelector('section[aria-labelledby="settings-account"]');
  const who = () => account()?.querySelector('p.who');
  const before = [who(), signOutButton(target), account()?.querySelector('[role="alert"]')];
  expect(before.every((element) => element !== null && element !== undefined)).toBe(true);
  expect(who()?.classList.contains('pending')).toBe(true);
  expect(who()?.querySelector('strong')?.textContent).toBe('');
  release(ok({ me: { username: 'ann' } }));
  await settled();
  const after = [who(), signOutButton(target), account()?.querySelector('[role="alert"]')];
  expect(after.every((element, index) => element === before[index])).toBe(true);
  expect(who()?.classList.contains('pending')).toBe(false);
});

it('NAV-005: the Sign out button is focusable by Tab in WebKit (tabindex 0)', async () => {
  const target = await open({ Me: ok({ me: { username: 'ann' } }) });
  expect(signOutButton(target).getAttribute('tabindex')).toBe('0');
});

function hubButton(target: HTMLElement, label: string): HTMLButtonElement {
  target.querySelector<HTMLAnchorElement>('nav a[href="#settings-hub"]')?.click();
  flushSync();
  const button = [...target.querySelectorAll('section[aria-labelledby="settings-hub"] button')].find((each) => each.textContent === label);
  if (button === undefined) throw new Error(`no ${label} button`);
  return button as HTMLButtonElement;
}

const hubStatus = (target: HTMLElement) => target.querySelector('section[aria-labelledby="settings-hub"] [role="status"]');

it('CLI-002, F-10: desktop shows Hub after Account and before Notifications, with the stored address and an empty status line', async () => {
  mocks.platform = DESKTOP_MAC;
  const target = await open({ Me: ok({ me: { username: 'ann' } }) });
  const headings = sectionHeadings(target);
  expect(headings.slice(0, 3)).toEqual(['Account', 'Hub', 'Notifications']);
  expect(sectionTexts(target, 'Hub')).toEqual(['Hub', 'The hub this app talks to.', `Hub address${hub.hub.address.origin}`, 'Test connection', 'Sign out and change hub', '']);
  expect(hubStatus(target)?.textContent).toBe('');
});

it('CLI-002: Test connection shows that the hub answered, also when it refuses an unsigned caller', async () => {
  mocks.platform = DESKTOP_MAC;
  const target = await open({ Me: failure('UNAUTHENTICATED') });
  hubButton(target, 'Test connection').click();
  await settled();
  expect(hubStatus(target)?.textContent).toBe('The hub answered.');
});

it('CLI-002, NET-004: Test connection failure shows a fixed sentence, never the hub text', async () => {
  mocks.platform = DESKTOP_MAC;
  const target = await open({ Me: failure('unreachable', 'secret hub text') });
  hubButton(target, 'Test connection').click();
  await settled();
  expect(hubStatus(target)?.textContent).toBe('The hub did not answer.');
  expect(target.textContent).not.toContain('secret hub text');
});

it('CLI-002, NET-004: a malformed answer shows a fixed sentence, never the hub text', async () => {
  mocks.platform = DESKTOP_MAC;
  const target = await open({ Me: failure('malformed', 'secret hub text') });
  hubButton(target, 'Test connection').click();
  await settled();
  expect(hubStatus(target)?.textContent).toBe('The hub sent an odd answer.');
  expect(target.textContent).not.toContain('secret hub text');
});

it('MOT-007: a busy Hub button is aria-disabled, keeps focus and sends no second request', async () => {
  mocks.platform = DESKTOP_MAC;
  let release: (result: ReturnType<typeof ok>) => void = () => undefined;
  const pending = new Promise<ReturnType<typeof ok>>((resolve) => {
    release = resolve;
  });
  const target = await open({ Me: pending });
  const button = hubButton(target, 'Test connection');
  button.focus();
  button.click();
  flushSync();
  expect(button.getAttribute('aria-disabled')).toBe('true');
  expect(button.getAttribute('aria-busy')).toBe('true');
  expect(button.disabled).toBe(false);
  expect(document.activeElement).toBe(button);
  expect(hubStatus(target)?.textContent).toBe('Testing the hub…');
  button.click();
  hubButton(target, 'Sign out and change hub').click();
  await settled();
  expect(hub.sent.filter((request) => request.operation === 'Me')).toHaveLength(2);
  expect(hub.sent.some((request) => request.operation === 'Logout')).toBe(false);
  release(ok({ me: { username: 'ann' } }));
  await settled();
  expect(button.getAttribute('aria-disabled')).toBe('false');
});

it('CLI-002, D-5, R-225: Change hub signs out, clears the token, forgets the address and starts again at the first-run choices', async () => {
  mocks.platform = DESKTOP_MAC;
  const target = await open({ Me: ok({ me: { username: 'ann' } }), Logout: ok({ logout: true }) });
  hubButton(target, 'Sign out and change hub').click();
  await settled();
  expect(hub.sent.map((request) => request.operation)).toEqual(['Me', 'Logout']);
  expect(mocks.clearAccessToken).toHaveBeenCalledWith(hub.hub.address);
  expect(mocks.loadClientAt).toHaveBeenCalledExactlyOnceWith('/welcome');
  expect(mocks.goToSignIn).not.toHaveBeenCalled();
});

it('CLI-002: Change hub stays put and shows the sign-out sentence when the token cannot be removed', async () => {
  mocks.platform = DESKTOP_MAC;
  mocks.clearAccessToken.mockRejectedValue(new Error('keychain secret'));
  const target = await open({ Me: ok({ me: { username: 'ann' } }), Logout: ok({ logout: true }) });
  hubButton(target, 'Sign out and change hub').click();
  await settled();
  expect(mocks.goToSignIn).not.toHaveBeenCalled();
  expect(hubStatus(target)?.textContent).toBe(TOKEN_KEPT_AFTER_LOGOUT);
});
