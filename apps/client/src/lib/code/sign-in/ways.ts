import type { ProviderKey, SignIn, SignInProgram, SignInWith } from '$lib/agent-threads/live/wire/sign-in';
import { programName } from '$lib/agent-threads/thread';

/** A sign-in on the page of a vendor. */
export interface Way {
  readonly with: Exclude<SignInWith, ProviderKey>;
  readonly name: string;
  /** What the sign-in covers. */
  readonly line: string;
  readonly vendor: string;
  /** Anima shows a code that the person enters at the vendor. */
  readonly givesCode: boolean;
}

export const WAYS: Readonly<Record<SignInProgram, readonly Way[]>> = {
  copilot: [{ with: 'github_copilot', name: 'GitHub', line: 'The models of your Copilot plan', vendor: 'GitHub', givesCode: false }],
  opencode: [
    { with: 'opencode_account', name: 'OpenCode account', line: 'OpenCode Go and the paid models of OpenCode Zen', vendor: 'OpenCode', givesCode: false },
    { with: 'github_copilot', name: 'GitHub Copilot', line: 'The models of your Copilot plan', vendor: 'GitHub', givesCode: true },
  ],
};

/** The providers of OpenCode that have no sign-in in a browser. */
export const KEYS: readonly { readonly with: ProviderKey; readonly name: string }[] = [
  { with: 'anthropic_key', name: 'Anthropic' },
  { with: 'gemini_key', name: 'Google Gemini' },
  { with: 'openrouter_key', name: 'OpenRouter' },
];

export function vendorOf({ program, with: way }: Pick<SignIn, 'program' | 'with'>): string {
  return WAYS[program].find((each) => each.with === way)?.vendor ?? KEYS.find((each) => each.with === way)?.name ?? programName(program);
}

/** What the sign-in says now, when no page waits for the person. */
export function wordsOf(now: SignIn): string {
  const name = programName(now.program);
  const keyed = KEYS.some((each) => each.with === now.with);
  switch (now.phase) {
    case 'waiting':
      return '';
    case 'starting':
      return keyed ? `Saving the key in ${name}…` : 'Starting the sign-in…';
    case 'checking':
      return `Checking with ${name}…`;
    case 'signed_in':
      return keyed ? `${name} keeps the key. Anima has no copy.` : `Signed in to ${name}.`;
    case 'already_signed_in':
      return `${name} is signed in on this computer.`;
    case 'no_models':
      return keyed ? `${name} has the key, but it offers no models with it.` : `The sign-in worked, but this account has no models for ${name}.`;
    case 'cancelled':
      return 'Sign-in cancelled.';
    case 'expired':
      return 'The sign-in ended after 10 minutes. Start it again.';
    case 'refused':
      return `${vendorOf(now)} did not approve the sign-in.`;
    case 'failed':
      return keyed ? `${name} did not take the key. Try again.` : 'The sign-in did not complete. Try again.';
  }
}
