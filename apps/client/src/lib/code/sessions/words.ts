/**
 * The words of the sessions of all computers (THR-286 to THR-288): the second line of an imported session, and why its
 * content shows or not. Pure. The title and the repository come from a node: the caller shows them as text (MCP-008).
 */
import type { AgentSessionReadState } from '$lib/hub/generated/graphql';
import type { SessionReference } from './api';

/** The name of the node of a session; a node that the hub does not name is "a computer". */
export function nodeName(reference: Pick<SessionReference, 'deviceId'>, nodes: ReadonlyMap<string, string>): string {
  return nodes.get(reference.deviceId) ?? 'a computer';
}

/** The program of a session in words; a program that Code does not know keeps its own name. */
export function programWords(program: string): string {
  if (program === 'claude_code') return 'Claude Code';
  if (program === 'codex') return 'Codex';
  return program;
}

/** The second line of an imported session: its node first (THR-286), then the repository, and a node that dropped it. */
export function sessionLine(reference: SessionReference, nodes: ReadonlyMap<string, string>): string {
  const parts = [nodeName(reference, nodes), reference.repository ?? programWords(reference.program)];
  if (!reference.listed) parts.push('no longer on the node');
  return parts.join(' · ');
}

/** Why the content of a session does not show; `null` when it shows (THR-288, R-769). */
export function readWords(state: AgentSessionReadState, node: string): string | null {
  switch (state) {
    case 'READ': return null;
    case 'NODE_DOWN': return `On ${node}, which is down`;
    case 'NOT_SHARED': return `Not shared on ${node}`;
    case 'GONE': return `${node} no longer has this session`;
    case 'UNAVAILABLE': return 'The hub cannot read this session now. Try again later.';
  }
}

/** The title of a session as a row shows it: the cleaned title of the hub, or words when it is empty. */
export function sessionTitle(reference: Pick<SessionReference, 'title'>): string {
  return reference.title.trim() === '' ? 'Untitled session' : reference.title;
}

/** The sessions grouped by their node, the nodes by name, each group newest first as the hub sent it. */
export function byNode(references: readonly SessionReference[], nodes: ReadonlyMap<string, string>): readonly { readonly node: string; readonly name: string; readonly references: readonly SessionReference[] }[] {
  const groups = new Map<string, SessionReference[]>();
  for (const reference of references) groups.set(reference.deviceId, [...(groups.get(reference.deviceId) ?? []), reference]);
  return [...groups].map(([node, list]) => ({ node, name: nodeName({ deviceId: node }, nodes), references: list })).sort((a, b) => a.name.localeCompare(b.name));
}
