interface Node { sha: string; parents: readonly string[] }

// Pending parents keep their lanes until their commit arrives, including across page boundaries.
export function historyLanes(rows: readonly Node[]) {
  const lanes: (string | null)[] = [];
  function laneFor(sha: string) {
    const existing = lanes.indexOf(sha);
    if (existing >= 0) return existing;
    const free = lanes.indexOf(null);
    const index = free < 0 ? lanes.length : free;
    lanes[index] = sha;
    return index;
  }
  return rows.map(row => {
    const previous = lanes.indexOf(row.sha);
    const lane = laneFor(row.sha);
    const through = lanes.flatMap((sha,i) => sha !== null && i !== lane ? [i] : []);
    lanes[lane] = null;
    const parents = row.parents.map(laneFor);
    return {lane,through,parents, incoming: previous >= 0, width: lanes.length};
  });
}
