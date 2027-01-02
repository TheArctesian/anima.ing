/**
 * The nodes from which the hub can copy the sign-in of a program, in words (K8 Section 14.2, R-770): a node that cannot
 * give one says why in one line, with the way to change it. Pure.
 */
import type { AgentThreadLaunchProgram, SignInSource } from '../api';

export interface SourceChoice {
  readonly device: string;
  readonly node: string;
  /** The hub can ask this node for a copy now. */
  readonly enabled: boolean;
  /** Why the node cannot give a copy and what to do, or null. */
  readonly reason: string | null;
  /** The command that permits it at that computer, or null. */
  readonly command: string | null;
}

/** The word of the program in `anima-daemon sign-ins allow <program>` (K8 Section 14.1). */
const DAEMON_WORD: Readonly<Record<AgentThreadLaunchProgram, string>> = { claude_code: 'claude_code', codex: 'codex' };

function reasonOf(source: SignInSource, name: string): string | null {
  switch (source.copy) {
    case 'OFF':
      return 'It does not permit a copy. Run this command there:';
    case 'UNSUPPORTED':
      return source.program === 'claude_code'
        ? 'Anima cannot read it there: it is in the Keychain, or the daemon is a system service. Use the sign-in of the hub.'
        : 'Its daemon is a system service, which cannot read the sign-in of a person. Use the sign-in of the hub.';
    case 'PERMITTED':
      return source.state === 'SIGNED_OUT' ? `Not signed in to ${name}. Sign in there first.` : null;
  }
}

/** One choice for each node that reports `program`, the nodes that can give a copy first, then by name. */
export function sourceChoices(
  sources: readonly SignInSource[],
  program: AgentThreadLaunchProgram,
  name: string,
  nodes: ReadonlyMap<string, string>,
): SourceChoice[] {
  return sources
    .filter((source) => source.program === program)
    .map((source) => {
      const node = nodes.get(source.deviceId) ?? 'A node';
      const reason = reasonOf(source, name);
      return { device: source.deviceId, node, enabled: reason === null, reason, command: source.copy === 'OFF' ? `anima-daemon sign-ins allow ${DAEMON_WORD[source.program]}` : null };
    })
    .sort((a, b) => Number(b.enabled) - Number(a.enabled) || a.node.localeCompare(b.node));
}
