// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeAll, describe, expect, it } from 'vitest';
import { daemonInstalledNow, showDaemonHere } from '../state.svelte';
import InstalledLine from './InstalledLine.svelte';

let app: ReturnType<typeof mount> | undefined;

beforeAll(() => {
  // jsdom has no Web Animations; the stand-in ends each fade at once.
  Element.prototype.animate = () => {
    const run = { onfinish: null as (() => void) | null, cancel: () => undefined, finish: () => undefined };
    queueMicrotask(() => run.onfinish?.());
    return run as unknown as Animation;
  };
});

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  daemonInstalledNow.shown = false;
  document.body.replaceChildren();
});

const said = (): string => document.querySelector('[role="status"]')?.textContent?.trim() ?? '';

describe('the line that tells the person the daemon was installed (R-382, HMD-057)', () => {
  it('says it once the app installed the daemon in this start, with what the daemon reports, until the person closes it', async () => {
    app = mount(InstalledLine, { target: document.body });
    showDaemonHere('installing');
    flushSync();
    expect(said()).toBe('');
    showDaemonHere({ kind: 'installed' });
    flushSync();
    expect(said()).toContain('Your daemon is installed');
    expect(said()).toContain('This computer');
    expect(said()).toContain('AI agent usage counts');
    expect(said()).toContain('metrics');
    document.querySelector('button')?.click();
    flushSync();
    await Promise.resolve();
    expect(said()).toBe('');
  });

  it('says nothing for a daemon that reported already, or an install that did not end', () => {
    app = mount(InstalledLine, { target: document.body });
    for (const did of [{ kind: 'present' }, { kind: 'not-ready' }, { kind: 'failed', step: 'copy' }] as const) showDaemonHere(did);
    flushSync();
    expect(said()).toBe('');
  });
});
