// What `EXPLAIN (ANALYZE, BUFFERS, FORMAT JSON)` of one statement says (pure).

interface PlanNode {
  "Node Type": string;
  "Relation Name"?: string;
  "Actual Rows"?: number;
  "Actual Loops"?: number;
  "Rows Removed by Filter"?: number;
  "Shared Hit Blocks"?: number;
  "Shared Read Blocks"?: number;
  Plans?: PlanNode[];
}

export interface Plan {
  ms: number;
  /** Rows that the statement gave back. */
  returned: number;
  /** Rows that the scans gave to the delete. */
  deleted: number;
  /** Rows that all scans looked at, those of the parent table included. */
  read: number;
  /** Pages of 8 KB that the statement asked for, and those that were not in the shared buffers. */
  pages: number;
  pagesFromDisk: number;
  /** The scans, as `type of table`, with how many of each. */
  scans: Record<string, number>;
}

function nodesOf(node: PlanNode): PlanNode[] {
  return [node, ...(node.Plans ?? []).flatMap(nodesOf)];
}

const loops = (node: PlanNode): number => node["Actual Loops"] ?? 1;

export function planOf(text: string): Plan {
  const [explained] = JSON.parse(text) as { Plan: PlanNode; "Execution Time": number }[];
  if (explained === undefined) throw new Error("bench: EXPLAIN gave no plan");
  const root = explained.Plan;
  const scans = nodesOf(root).filter((node) => /Scan$/.test(node["Node Type"]) && node["Node Type"] !== "Bitmap Index Scan");
  const kinds: Record<string, number> = {};
  for (const scan of scans) {
    const kind = `${scan["Node Type"]} of ${(scan["Relation Name"] ?? "?").replace(/_\d{8}$/, "")}`;
    kinds[kind] = (kinds[kind] ?? 0) + 1;
  }
  return {
    ms: explained["Execution Time"],
    returned: (root["Actual Rows"] ?? 0) * loops(root),
    deleted: (root.Plans ?? []).reduce((total, node) => total + (node["Actual Rows"] ?? 0) * loops(node), 0),
    read: scans.reduce((total, node) => total + ((node["Actual Rows"] ?? 0) + (node["Rows Removed by Filter"] ?? 0)) * loops(node), 0),
    pages: (root["Shared Hit Blocks"] ?? 0) + (root["Shared Read Blocks"] ?? 0),
    pagesFromDisk: root["Shared Read Blocks"] ?? 0,
    scans: kinds,
  };
}
