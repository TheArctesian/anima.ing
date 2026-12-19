import { flushSync, mount, unmount } from 'svelte';
import MachineUpdatesSection from '../MachineUpdatesSection.svelte';
import { NOW, settled } from './machines.fixture';

let app: ReturnType<typeof mount> | undefined;

/** Mounts the section at the time NOW. The test file gives the hub through its mock of `$lib/hub/context`. */
export async function mountSection(localHub = false): Promise<HTMLElement> {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(MachineUpdatesSection, { target, props: { localHub, now: () => NOW } });
  flushSync();
  await settled();
  return target;
}

export async function unmountSection(): Promise<void> {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
}

export const button = (label: string, root: ParentNode = document.body): HTMLButtonElement => {
  const found = [...root.querySelectorAll('button')].find((each) => each.textContent.trim() === label);
  if (found === undefined) throw new Error(`no button ${label}`);
  return found;
};

export const text = (root: Element = document.body): string => root.textContent.replace(/\s+/g, ' ');

export const dialog = (): HTMLElement => {
  const found = document.querySelector<HTMLElement>('[role="dialog"]');
  if (found === null) throw new Error('no dialog');
  return found;
};
