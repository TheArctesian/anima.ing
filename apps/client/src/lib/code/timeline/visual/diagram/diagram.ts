export const MERMAID_FENCE = 'mermaid';

const MAX_SOURCE = 9_000;
const MAX_NODES = 36;
const MAX_EDGES = 72;
const NODE_WIDTH = 152;
const NODE_HEIGHT = 44;
const COLUMN = 218;
const ROW = 100;
const PAD = 16;

interface NodeLabel {
  readonly id: string;
  readonly label: string;
}

interface Link {
  readonly from: string;
  readonly to: string;
  readonly label: string;
  readonly dashed: boolean;
}

interface Graph {
  readonly across: boolean;
  readonly reverse: boolean;
  readonly nodes: Map<string, NodeLabel>;
  readonly links: Link[];
}

interface NodePlacement extends NodeLabel {
  readonly x: number;
  readonly y: number;
}

interface EdgePlacement {
  readonly path: string;
  readonly label: string;
  readonly x: number;
  readonly y: number;
  readonly dashed: boolean;
}

export interface DiagramLayout {
  readonly width: number;
  readonly height: number;
  readonly nodeWidth: number;
  readonly nodeHeight: number;
  readonly nodes: readonly NodePlacement[];
  readonly edges: readonly EdgePlacement[];
  readonly description: string;
}

function nodeOf(text: string, nodes: Map<string, NodeLabel>): NodeLabel | null {
  const match = /^([A-Za-z0-9_]{1,32})(?:\[([^\]\n]{1,96})\]|\(([^)\n]{1,96})\)|\{([^}\n]{1,96})\})?$/.exec(text.trim());
  const id = match?.[1];
  if (id === undefined || ['end', 'subgraph', 'click', 'classDef', 'style', 'linkStyle'].includes(id)) return null;
  const declared = match?.[2] ?? match?.[3] ?? match?.[4];
  const label = declared?.trim().replace(/^"(.*)"$/, '$1') ?? nodes.get(id)?.label ?? id;
  if (label === '') return null;
  const node = { id, label };
  nodes.set(id, node);
  return node;
}

function addLine(graph: Graph, line: string): boolean {
  const parts = line.split(/\s*(-->|-\.->|==>)\s*(?:\|([^|\n]{1,48})\|\s*)?/);
  let from = nodeOf(parts[0] ?? '', graph.nodes);
  if (from === null) return false;
  for (let index = 1; index < parts.length; index += 3) {
    const to = nodeOf(parts[index + 2] ?? '', graph.nodes);
    if (to === null || to.id === from.id) return false;
    graph.links.push({ from: from.id, to: to.id, label: parts[index + 1]?.trim() ?? '', dashed: parts[index] === '-.->' });
    from = to;
  }
  return graph.nodes.size <= MAX_NODES && graph.links.length <= MAX_EDGES;
}

function parse(source: string): Graph | null {
  const sourceLines = source.split(/\r?\n/).map((line) => line.trim().replace(/;$/, ''));
  if (sourceLines.some((line) => line.startsWith('%%{'))) return null;
  const lines = sourceLines.filter((line) => line !== '' && !line.startsWith('%%'));
  const header = /^(?:flowchart|graph)\s+(TD|TB|BT|LR|RL)$/.exec(lines.shift() ?? '');
  const direction = header?.[1];
  if (direction === undefined || lines.length === 0) return null;
  const graph: Graph = {
    across: direction === 'LR' || direction === 'RL',
    reverse: direction === 'RL' || direction === 'BT',
    nodes: new Map(),
    links: [],
  };
  return lines.every((line) => addLine(graph, line)) ? graph : null;
}

function levels(graph: Graph): ReadonlyMap<string, number> | null {
  const inputs = new Map(Array.from(graph.nodes.keys(), (id) => [id, 0]));
  for (const link of graph.links) inputs.set(link.to, (inputs.get(link.to) ?? 0) + 1);
  const pending = [...inputs].filter(([, count]) => count === 0).map(([id]) => id);
  const rank = new Map(pending.map((id) => [id, 0]));
  for (const id of pending) {
    for (const link of graph.links) {
      if (link.from !== id) continue;
      rank.set(link.to, Math.max(rank.get(link.to) ?? 0, (rank.get(id) ?? 0) + 1));
      const left = (inputs.get(link.to) ?? 0) - 1;
      inputs.set(link.to, left);
      if (left === 0) pending.push(link.to);
    }
  }
  return pending.length === graph.nodes.size ? rank : null;
}

function edgeOf(graph: Graph, link: Link, positions: ReadonlyMap<string, NodePlacement>): EdgePlacement | null {
  const from = positions.get(link.from);
  const to = positions.get(link.to);
  if (from === undefined || to === undefined) return null;
  if (graph.across) {
    const x1 = from.x + (graph.reverse ? 0 : NODE_WIDTH);
    const x2 = to.x + (graph.reverse ? NODE_WIDTH : 0);
    const y1 = from.y + NODE_HEIGHT / 2;
    const y2 = to.y + NODE_HEIGHT / 2;
    const mid = (x1 + x2) / 2;
    return { path: `M${x1} ${y1} C${mid} ${y1} ${mid} ${y2} ${x2} ${y2}`, label: link.label, x: mid, y: (y1 + y2) / 2, dashed: link.dashed };
  }
  const x1 = from.x + NODE_WIDTH / 2;
  const x2 = to.x + NODE_WIDTH / 2;
  const y1 = from.y + (graph.reverse ? 0 : NODE_HEIGHT);
  const y2 = to.y + (graph.reverse ? NODE_HEIGHT : 0);
  const mid = (y1 + y2) / 2;
  return { path: `M${x1} ${y1} C${x1} ${mid} ${x2} ${mid} ${x2} ${y2}`, label: link.label, x: (x1 + x2) / 2, y: mid, dashed: link.dashed };
}

export function diagram(source: string, complete: boolean): DiagramLayout | null {
  if (!complete || source.length > MAX_SOURCE) return null;
  const graph = parse(source);
  if (graph === null) return null;
  const rank = levels(graph);
  if (rank === null) return null;
  const last = Math.max(0, ...rank.values());
  const counters = new Map<number, number>();
  const positions = new Map<string, NodePlacement>();
  for (const [id, node] of graph.nodes) {
    const level = rank.get(id) ?? 0;
    const main = graph.reverse ? last - level : level;
    const cross = counters.get(level) ?? 0;
    counters.set(level, cross + 1);
    positions.set(id, {
      ...node,
      x: PAD + (graph.across ? main : cross) * COLUMN,
      y: PAD + (graph.across ? cross : main) * ROW,
    });
  }
  const nodes = [...positions.values()];
  const edges = graph.links.flatMap((link) => {
    const edge = edgeOf(graph, link, positions);
    return edge === null ? [] : [edge];
  });
  const description = graph.links.length === 0 ? nodes.map((node) => node.label).join('. ')
    : graph.links.map((link) => `${positions.get(link.from)?.label} leads to ${positions.get(link.to)?.label}`).join('. ');
  return {
    width: Math.max(...nodes.map((node) => node.x)) + NODE_WIDTH + PAD,
    height: Math.max(...nodes.map((node) => node.y)) + NODE_HEIGHT + PAD,
    nodeWidth: NODE_WIDTH, nodeHeight: NODE_HEIGHT, nodes, edges, description,
  };
}
