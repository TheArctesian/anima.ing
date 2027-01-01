import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeAdd } from '../../adding/tests/adding.fixture';
import RoutesSection from '../../RoutesSection.svelte';
import { RoutesStore } from '../../store.svelte';
import { NOW, fakeCalls, type FakeCalls } from '../../tests/routes.fixture';
import { DomainsStore } from '../store.svelte';
import { fakeDns, type FakeDns } from './dns.fixture';

let app: ReturnType<typeof mount> | undefined;
export let calls: FakeCalls;
export let provider: FakeDns;

beforeEach(() => {
  installAnimations();
  calls = fakeCalls();
  provider = fakeDns();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

export async function settle(): Promise<void> {
  // A whole turn of the loop, because the first dialog that closes loads its motion.
  await new Promise((resolve) => { setTimeout(resolve); });
  flushSync();
}

export const text = () => document.body.textContent;
export const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]');
export const button = (label: string, within: ParentNode = document) =>
  [...within.querySelectorAll<HTMLButtonElement>('button')].find((each) => (each.getAttribute('aria-label') ?? each.textContent.trim()) === label);
export const row = (name: string) => [...document.querySelectorAll('tbody tr')].find((each) => each.querySelector('.source')?.textContent === name);

export async function press(label: string, within?: ParentNode): Promise<void> {
  const control = button(label, within);
  if (control === undefined) throw new Error(`no button ${label}`);
  control.click();
  await settle();
}

export function type(label: string, value: string): void {
  const id = [...(dialog()?.querySelectorAll('label') ?? [])].find((each) => each.textContent.trim() === label)?.htmlFor ?? '';
  const field = document.getElementById(id) as HTMLInputElement | HTMLSelectElement | null;
  if (field === null) throw new Error(`no field ${label}`);
  field.value = value;
  field.dispatchEvent(new Event(field instanceof HTMLSelectElement ? 'change' : 'input', { bubbles: true }));
  flushSync();
}

export async function open(view: 'hosts' | 'domains' = 'domains'): Promise<{ store: RoutesStore; dns: DomainsStore }> {
  const store = new RoutesStore(calls, false, () => NOW);
  const dns = new DomainsStore(provider);
  store.show(view);
  app = mount(RoutesSection, { target: document.body, props: { store, dns, origin: 'https://hub.example.test', adder: fakeAdd(), now: () => NOW } });
  await settle();
  return { store, dns };
}

