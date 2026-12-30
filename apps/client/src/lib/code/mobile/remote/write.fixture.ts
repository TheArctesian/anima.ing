import { flushSync } from 'svelte';
import { vi } from 'vitest';

/** Adds the answers that each test needs: the operator, and an agent with no terms to confirm. */
export function answered(answers: Record<string, unknown>): void {
  answers['MobileRemoteOperator'] ??= { me: { id: 'operator-a' } };
  answers['AgentTermsOnDevice'] ??= { agentTerms: [], device: null };
}

export function button(text: string): HTMLButtonElement {
  const target = [...document.querySelectorAll('button')].find((element) => element.getAttribute('aria-label') === text || element.textContent?.trim() === text);
  if (target === undefined) throw new Error(`Missing button: ${text}`);
  return target;
}

export function select(index: number, option: number): void {
  const field = document.querySelectorAll('select')[index];
  if (field === undefined) throw new Error('Missing selection');
  field.selectedIndex = option;
  field.dispatchEvent(new Event('change', { bubbles: true }));
}

export function fill(text: string): void {
  const field = document.querySelector('textarea');
  if (field === null) throw new Error('Missing text field');
  field.value = text;
  field.dispatchEvent(new Event('input', { bubbles: true }));
}


export async function resumeStart(): Promise<void> {
  await vi.waitFor(() => { button('History'); });
  button('History').click();
  await vi.waitFor(() => { button('Check previous start'); });
  button('Check previous start').click();
}

export function selectSupervised(): void {
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  select(0, 1);
  flushSync();
  button('Done').click();
}
