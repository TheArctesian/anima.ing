/**
 * The nodes from which the hub can copy the sign-in of a program, in words (K8 Section 14.2, R-770): a node that cannot
 * give one is shown in grey with the sentence of the contract that says why. Pure.
 */
import type { AgentThreadLaunchProgram, SignInSource } from '../api';

export interface SourceChoice {
  readonly device: string;
  readonly node: string;
  /** The hub can ask this node for a copy now. */
  readonly enabled: boolean;
  /** Why the node cannot give a copy, or null. */
  readonly reason: string | null;
}

/** The word of the program in `anima-daemon sign-ins allow <program>` (K8 Section 14.1). */
const DAEMON_WORD: Readonly<Record<AgentThreadLaunchProgram, string>> = { claude_code: 'claude_code', codex: 'codex' };

function reasonOf(source: SignInSource, node: string, name: string): string | null {
  switch (source.copy) {
    case 'OFF':
      return `${node} does not permit a copy of ${name}. At that computer, run \`anima-daemon sign-ins allow ${DAEMON_WORD[source.program]}\`.`;
    case 'UNSUPPORTED':
      return source.program === 'claude_code'
        ? 'Claude Code on macOS keeps its sign-in in the Keychain, and a daemon that runs as a system service cannot read the sign-in of a person. Anima cannot copy it from this node.'
        : `The daemon of ${node} runs as a system service and cannot read the sign-in of a person.`;
    case 'PERMITTED':
      return source.state === 'SIGNED_OUT' ? `${name} is not signed in on ${node}.` : null;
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
      const reason = reasonOf(source, node, name);
      return { device: source.deviceId, node, enabled: reason === null, reason };
    })
    .sort((a, b) => Number(b.enabled) - Number(a.enabled) || a.node.localeCompare(b.node));
}
