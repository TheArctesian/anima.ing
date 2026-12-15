/** The mount, hooks and motion mock that each component test of a Code screen shares. */
import { flushSync, mount, unmount, type Component } from 'svelte';
import { afterEach, beforeEach, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';

/** The body of `vi.mock('motion', ...)`: the real module, with `animate` run by the test. */
export async function fakeMotion(original: () => Promise<typeof import('motion')>) {
  return { ...(await original()), animate: (await import('$lib/motion/engine.fixture')).fakeRun };
}

let app: ReturnType<typeof mount> | undefined;

/** Registers the hooks of one test file; returns the function that shows a component in the page. */
export function useScreen(): <Props extends Record<string, unknown>>(screen: Component<Props>, props: Props) => void {
  beforeEach(installAnimations);
  afterEach(async () => {
    if (app !== undefined) await unmount(app);
    app = undefined;
    document.body.innerHTML = '';
    vi.unstubAllGlobals();
  });
  return (screen, props) => {
    if (app !== undefined) void unmount(app);
    const target = document.createElement('div');
    document.body.append(target);
    app = mount(screen, { target, props });
    flushSync();
  };
}
