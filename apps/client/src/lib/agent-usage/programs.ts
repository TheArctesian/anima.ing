import type { AgentSource } from '$lib/hub/generated/graphql';
import type { IconName } from '$lib/icons/icons';

/** The mark of each agent program (UI-014): Claude Code is Anthropic's Claude, Codex is OpenAI's; the icon set has no mark of Grok. */
const MARKS: Readonly<Partial<Record<string, IconName>>> = { CLAUDE_CODE: 'simple-icons:claude', CODEX: 'simple-icons:openai' };

/** A program that this client does not know, or the use with no program, has the plain code icon. */
export function programIcon(source: AgentSource | null): IconName {
  return (source === null ? undefined : MARKS[source]) ?? 'carbon:code';
}
