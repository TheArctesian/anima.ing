// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

const tauri = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: () => true }));
vi.mock('@tauri-apps/api/core', () => tauri);

const { default: SetupNotice } = await import('./SetupNotice.svelte');
const { recallHostingSetup, setUpHosting, settleHostingSetup } = await import('./setup.svelte');

let app: ReturnType<typeof mount>;

beforeAll(() => {
  // jsdom has no Web Animations; the stand-in ends each fade at once.
  Element.prototype.animate = () => {
    const run = { onfinish: null as (() => void) | null, cancel: () => undefined, finish: () => undefined };
    queueMicrotask(() => run.onfinish?.());
    return run as unknown as Animation;
  };
});

beforeEach(() => {
  settleHostingSetup();
  tauri.invoke.mockReset();
  app = mount(SetupNotice, { target: document.body });
});

afterEach(async () => {
  await unmount(app);
  document.body.replaceChildren();
});

async function said(): Promise<string> {
  flushSync();
  await Promise.resolve();
  return document.querySelector('[role="status"]')?.textContent?.trim() ?? '';
}

const click = (label: string): void => {
  [...document.querySelectorAll('button')].find((button) => (button.ariaLabel ?? button.textContent).includes(label))?.click();
};

describe('the notice of a hosting setup that did not finish', () => {
  it('says why, and its button sets hosting up again', async () => {
    tauri.invoke.mockResolvedValueOnce('timed-out');
    await setUpHosting();
    expect(await said()).toContain('does not host applications yet');
    expect(await said()).toContain('took too long');
    tauri.invoke.mockResolvedValueOnce('on');
    click('Set up hosting');
    expect(tauri.invoke).toHaveBeenLastCalledWith('daemon_applications_turn', { on: true });
    await vi.waitFor(async () => { expect(await said()).toBe(''); });
  });

  it('stays silent after a success, and when the person closed the password window', async () => {
    for (const answer of ['on', 'declined']) {
      tauri.invoke.mockResolvedValueOnce(answer);
      await setUpHosting();
      expect(await said()).toBe('');
      await recallHostingSetup(() => Promise.resolve('off'));
      expect(await said()).toBe('');
    }
  });

  it('comes back at the next start of the app after a setup that the end of the app stopped, but not when hosting is on', async () => {
    void setUpHosting(() => new Promise(() => undefined));
    await recallHostingSetup(() => Promise.resolve('off'));
    expect(await said()).toContain('stopped before it finished');
    await recallHostingSetup(() => Promise.resolve('on'));
    expect(await said()).toBe('');
  });

  it('does not come back after the person closed it', async () => {
    tauri.invoke.mockResolvedValueOnce('failed');
    await setUpHosting();
    await said();
    click('Close');
    await recallHostingSetup(() => Promise.resolve('off'));
    expect(await said()).toBe('');
  });

  it('names the password window when a setup already runs', async () => {
    tauri.invoke.mockRejectedValueOnce({ code: 'busy', message: 'an install is already running' });
    await setUpHosting();
    expect(await said()).toContain('behind another one');
  });
});
