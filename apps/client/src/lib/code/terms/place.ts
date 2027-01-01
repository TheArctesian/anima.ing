import type { AgentTermsProgram } from '$lib/hub/generated/graphql';

/** One agent program on one device, or on the hub itself (`device` null). */
export interface AgentPlace {
  readonly device: string | null;
  readonly program: AgentTermsProgram;
}

const PROGRAMS: readonly AgentTermsProgram[] = ['claude_code', 'codex', 'grok', 'copilot', 'opencode'];

/** The program when Anima.ing holds a terms row of it. */
export function termsProgram(word: string): AgentTermsProgram | null {
  return PROGRAMS.find((program) => program === word) ?? null;
}
