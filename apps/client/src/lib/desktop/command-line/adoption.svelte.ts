import { getContext, setContext } from 'svelte';

type Phase = 'waiting' | 'signing-in' | 'retrying' | 'complete' | 'failed' | 'signed-out';

interface CommandLineAdoption {
  phase: Phase;
  retry: number;
}

const ADOPTION = Symbol('command line adoption');

export function provideCommandLineAdoption(): void {
  const adoption = $state<CommandLineAdoption>({ phase: 'waiting', retry: 0 });
  setContext(ADOPTION, adoption);
}

export function useCommandLineAdoption(): CommandLineAdoption | undefined {
  return getContext<CommandLineAdoption | undefined>(ADOPTION);
}

export const adoptionMessage: Readonly<Record<Phase, string>> = {
  waiting: 'Waiting for the hub to sign in the command line.',
  'signing-in': 'Signing in the command line…',
  retrying: 'Retrying command-line sign-in…',
  complete: 'Command line signed in with this app.',
  'signed-out': 'Command-line sign-in stopped.',
  failed: 'Could not sign in the command line. Coding agents may report that Anima failed to start.',
};
