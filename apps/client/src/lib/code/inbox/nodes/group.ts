/** The inbox grouped by node (TH183, mockup code-bots, "grouped by node"). Pure. */
import type { InboxParts, InboxRow } from '../inbox';
import { isDown, type ListedNode } from './tag';

/** One node of the grouped list: its threads that are in the list (pinned, active, working), newest rules as in the parts. */
export interface NodeSection {
  readonly node: ListedNode;
  readonly rows: readonly InboxRow[];
}

function byName(a: ListedNode, b: ListedNode): number {
  return a.name.localeCompare(b.name) || a.id.localeCompare(b.id);
}

/**
 * The sections of the list: this computer first, then the other nodes by name. A node with no thread shows when it is
 * down, so a person sees that it is gone; this computer always shows. Settled and Snoozed stay below, not in a section.
 */
export function byNode(parts: InboxParts, nodes: readonly ListedNode[]): readonly NodeSection[] {
  const listed = [...parts.pinned, ...parts.active, ...parts.working];
  const known = new Map(nodes.map((node) => [node.id, node] as const));
  for (const { node } of listed) {
    if (node !== undefined && !known.has(node.id)) known.set(node.id, { ...node, os: null, distribution: null, status: null });
  }
  return [...known.values()]
    .map((node) => ({ node, rows: listed.filter((item) => item.node?.id === node.id) }))
    .filter(({ node, rows }) => rows.length > 0 || node.here || isDown(node))
    .sort((a, b) => Number(b.node.here) - Number(a.node.here) || byName(a.node, b.node));
}

/** The rows of the sections in the order of the list, for the keys. */
export function sectionRows(sections: readonly NodeSection[]): readonly InboxRow[] {
  return sections.flatMap(({ rows }) => rows);
}
