// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import { buildChanged, HIDDEN_RELOAD_MS, hiddenCheckDue, mayReloadByItself, noticeText, type ReloadFacts } from './reload-rule';
import { fetchServedBuild } from '$lib/hub/hub';
import { trackTypedText } from './typed-text';
import { WebBuild } from './web-build.svelte';

const idle: ReloadFacts = { offered: '0.9.0', hiddenSince: 1000, liveSessions: false, unsavedText: false };

describe('UPD-016 the rule of the self-reload', () => {
  it('UPD-016: reloads after 15 minutes hidden with no session and no unsaved text', () => {
    expect(mayReloadByItself(idle, 1000 + HIDDEN_RELOAD_MS)).toBe(true);
  });
  it('UPD-016: waits when the page was hidden for less than 15 minutes', () => {
    expect(mayReloadByItself(idle, 1000 + HIDDEN_RELOAD_MS - 1)).toBe(false);
  });
  it('UPD-016: never reloads a page in front, or with no new build offered', () => {
    expect(mayReloadByItself({ ...idle, hiddenSince: null }, 1e12)).toBe(false);
    expect(mayReloadByItself({ ...idle, offered: null }, 1e12)).toBe(false);
  });
  it('UPD-016: never reloads while a session is live or typed text is unsaved', () => {
    expect(mayReloadByItself({ ...idle, liveSessions: true }, 1e12)).toBe(false);
    expect(mayReloadByItself({ ...idle, unsavedText: true }, 1e12)).toBe(false);
  });
  it('UPD-016: the notice names the release version, and a build with another name has none', () => {
    expect(noticeText('0.8.27')).toBe('Anima 0.8.27 is available');
    expect(noticeText('1765900000000')).toBe('A new version of Anima is available');
  });
  it('UPD-016: a different build name is a change; no answer is not', () => {
    expect(buildChanged('0.8.26', '0.8.27')).toBe(true);
    expect(buildChanged('0.8.26', '0.8.26')).toBe(false);
    expect(buildChanged('0.8.26', null)).toBe(false);
  });
});

describe('UPD-016 the check of a hidden page (R-896)', () => {
  it('UPD-016: a hidden page is due 15 minutes after it was hidden or after its last check', () => {
    expect(hiddenCheckDue(0, null, HIDDEN_RELOAD_MS - 1)).toBe(false);
    expect(hiddenCheckDue(0, null, HIDDEN_RELOAD_MS)).toBe(true);
    expect(hiddenCheckDue(0, HIDDEN_RELOAD_MS, HIDDEN_RELOAD_MS + 1000)).toBe(false);
    expect(hiddenCheckDue(0, HIDDEN_RELOAD_MS, 2 * HIDDEN_RELOAD_MS)).toBe(true);
  });
  it('UPD-016: a page in front is never due', () => {
    expect(hiddenCheckDue(null, null, 1e12)).toBe(false);
  });
});

describe('UPD-016 the served build', () => {
  it('UPD-016: reads the name from version.json with no cache', async () => {
    const fetcher = vi.fn(() => Promise.resolve(Response.json({ version: '0.8.27' })));
    expect(await fetchServedBuild(fetcher as unknown as typeof fetch)).toBe('0.8.27');
    expect(fetcher).toHaveBeenCalledWith('/_app/version.json', { cache: 'no-store' });
  });
  it('UPD-016: offline or a refused request gives no name', async () => {
    expect(await fetchServedBuild((() => Promise.reject(new Error('offline'))) as typeof fetch)).toBeNull();
    expect(await fetchServedBuild((() => Promise.resolve(new Response('', { status: 404 }))) as typeof fetch)).toBeNull();
  });
});

describe('UPD-016 unsaved typed text', () => {
  it('UPD-016: a field the person typed in holds text until its form is submitted', () => {
    document.body.innerHTML = '<form><input id="a" value="from the hub"><textarea id="b"></textarea></form>';
    const typed = trackTypedText(document);
    expect(typed.held()).toBe(false);
    const field = document.querySelector<HTMLTextAreaElement>('#b');
    if (field === null) throw new Error('no field');
    field.value = 'a note';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    expect(typed.held()).toBe(true);
    document.querySelector('form')?.dispatchEvent(new Event('submit', { bubbles: true }));
    expect(typed.held()).toBe(false);
    typed.stop();
  });
  it('UPD-016: a field the person emptied holds nothing', () => {
    document.body.innerHTML = '<input id="a">';
    const typed = trackTypedText(document);
    const field = document.querySelector<HTMLInputElement>('#a');
    if (field === null) throw new Error('no field');
    field.value = 'x';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    field.value = '';
    expect(typed.held()).toBe(false);
    typed.stop();
  });
});

function harness(own = '0.8.26') {
  let clock = 0;
  let served: string | null = own;
  let run: () => void = () => undefined;
  const state = { live: false, text: false, reloads: 0, checks: 0 };
  const build = new WebBuild({
    own,
    served: () => {
      state.checks += 1;
      return Promise.resolve(served);
    },
    document,
    window,
    typed: { held: () => state.text, stop: () => undefined },
    liveSessions: () => state.live,
    now: () => clock,
    reload: () => {
      state.reloads += 1;
    },
    repeat: (r) => {
      run = r;
      return () => undefined;
    },
  });
  const stop = build.start();
  const hide = (hidden: boolean) => {
    Object.defineProperty(document, 'hidden', { configurable: true, value: hidden });
    document.dispatchEvent(new Event('visibilitychange'));
  };
  return {
    build,
    state,
    stop,
    hide,
    serve: (name: string | null) => { served = name; },
    advance: async (ms: number) => {
      clock += ms;
      run();
      await new Promise((done) => setTimeout(done, 0));
    },
  };
}

it('closing hides just that build without reloading or clearing the idle offer', async () => {
  const h = harness();
  h.serve('0.8.27');
  await h.build.check();
  h.build.close();
  await h.build.check();
  expect(h.build.notice).toBeNull();
  expect(h.build.offered).toBe('0.8.27');
  expect(h.state.reloads).toBe(0);
  h.serve('0.8.28');
  await h.build.check();
  expect(h.build.notice).toBe('Anima 0.8.28 is available');
  h.stop();
});

describe('UPD-016 the watch of the open page', () => {
  it('UPD-016: shows the notice when the page comes to the front and the hub serves another build', async () => {
    const h = harness();
    h.hide(true);
    h.serve('0.8.27');
    h.hide(false);
    await vi.waitFor(() => { expect(h.build.notice).toBe('Anima 0.8.27 is available'); });
    h.stop();
  });
  it('UPD-016: checks when the network comes back and when a file of the page does not load', async () => {
    const h = harness();
    h.hide(false);
    window.dispatchEvent(new Event('online'));
    await new Promise((done) => setTimeout(done, 0));
    expect(h.state.checks).toBe(1);
    const script = document.createElement('script');
    document.body.append(script);
    script.dispatchEvent(new Event('error'));
    await vi.waitFor(() => { expect(h.state.checks).toBe(2); });
    h.stop();
  });
  it('UPD-016: the same build gives no notice', async () => {
    const h = harness();
    await h.build.check();
    expect(h.build.notice).toBeNull();
    h.stop();
  });
  it('UPD-016: reloads by itself after 15 minutes hidden, and not before', async () => {
    const h = harness();
    h.serve('0.8.27');
    await h.build.check();
    h.hide(true);
    await h.advance(HIDDEN_RELOAD_MS - 1000);
    expect(h.state.reloads).toBe(0);
    await h.advance(1000);
    expect(h.state.reloads).toBe(1);
    h.stop();
  });
  it('UPD-016: does not reload by itself while a session is live or text is unsaved', async () => {
    const h = harness();
    h.serve('0.8.27');
    await h.build.check();
    h.hide(true);
    h.state.live = true;
    await h.advance(HIDDEN_RELOAD_MS);
    h.state.live = false;
    h.state.text = true;
    await h.advance(1000);
    expect(h.state.reloads).toBe(0);
    h.stop();
  });
  it('UPD-016: Reload opens the same address at once', async () => {
    const h = harness();
    h.build.reload();
    expect(h.state.reloads).toBe(1);
    h.stop();
  });
});

describe('UPD-016 the hidden page (R-896)', () => {
  it('UPD-016: a hidden page finds a new build by itself after 15 minutes, then the notice and the rule apply (R-896)', async () => {
    const h = harness();
    h.hide(true);
    await h.advance(HIDDEN_RELOAD_MS - 1000);
    expect(h.state.checks).toBe(0);
    h.serve('0.8.27');
    await h.advance(1000);
    expect(h.state.checks).toBe(1);
    expect(h.build.notice).toBe('Anima 0.8.27 is available');
    expect(h.state.reloads).toBe(1);
    h.stop();
  });
  it('UPD-016: a hidden page with a live session finds the build but does not reload (R-896)', async () => {
    const h = harness();
    h.state.live = true;
    h.hide(true);
    h.serve('0.8.27');
    await h.advance(HIDDEN_RELOAD_MS);
    expect(h.build.notice).toBe('Anima 0.8.27 is available');
    expect(h.state.reloads).toBe(0);
    h.stop();
  });
});
