import type { Host, Guest, Inventory } from "./placement.ts";

// One query to Anima, including the older-hub work fields. Never connect to the hosts.
const QUERY = `query MacGateInventory {
  capabilities(buildTarget:"aarch64-apple-darwin") { device { id } architecture os }
  devices(first:100) {
    pageInfo { hasNextPage }
    edges { node { id name status maintenance metricsStale work { onAtMachine onInHub excluded heldOffUntil } } }
  }
}`;

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readHost(edge: unknown): Host | null {
  if (!record(edge) || !record(edge.node)) return null;
  const n = edge.node;
  const w = n.work;
  if (typeof n.id !== "string" || !n.id || typeof n.status !== "string") return null;
  return { id: n.id, ...(typeof n.name === "string" ? { name: n.name } : {}), status: n.status, maintenance: n.maintenance !== false, metricsStale: n.metricsStale !== false,
    work: record(w) && w.heldOffUntil === null ? {
      onAtMachine: w.onAtMachine === true, onInHub: w.onInHub === true,
      excluded: w.excluded !== false, heldOffUntil: null,
    } : null };
}

function appleSilicon(capabilities: unknown[]) {
  const compatible = new Set<string>();
  for (const c of capabilities) {
    if (!record(c) || !record(c.device) || typeof c.device.id !== "string") return null;
    if (c.os === "macos" && c.architecture === "aarch64") compatible.add(c.device.id);
  }
  return compatible;
}

export function macs(response: unknown): Host[] | null {
  if (!record(response) || response.errors || !record(response.data)) return null;
  const { devices, capabilities } = response.data;
  if (!record(devices) || !record(devices.pageInfo) || devices.pageInfo.hasNextPage !== false
    || !Array.isArray(devices.edges) || !Array.isArray(capabilities)) return null;
  const compatible = appleSilicon(capabilities);
  if (!compatible) return null;
  const hosts: Host[] = [];
  const seen = new Set<string>();
  for (const edge of devices.edges as unknown[]) {
    const host = readHost(edge);
    if (!host || seen.has(host.id)) return null;
    seen.add(host.id);
    if (compatible.has(host.id)) hosts.push(host);
  }
  return hosts;
}

function runners(response: unknown): Guest[] | null {
  if (!record(response) || !Array.isArray(response.runners) || response.runners.length !== response.total_count) return null;
  const seen = new Set<number>();
  const guests: Guest[] = [];
  for (const r of response.runners as unknown[]) {
    if (!record(r) || typeof r.id !== "number" || seen.has(r.id) || typeof r.status !== "string"
      || typeof r.busy !== "boolean" || !Array.isArray(r.labels)) return null;
    seen.add(r.id);
    const labels = (r.labels as unknown[]).flatMap(l => record(l) && typeof l.name === "string" ? [{ name: l.name }] : []);
    if (labels.length !== r.labels.length) return null;
    guests.push({ id: r.id, status: r.status, busy: r.busy, labels });
  }
  return guests;
}

function read(cmd: string[], input?: string): unknown {
  const result = Bun.spawnSync({ cmd, stdin: input ? Buffer.from(input) : "ignore", stderr: "ignore", timeout: 4500 });
  if (!result.success) return null;
  return JSON.parse(result.stdout.toString()) as unknown;
}

export function readMachines() {
  return macs(read(["anima", "--no-input", "api", "-"], QUERY));
}

export function snapshot(registrations: Inventory["registrations"], repository = "TheArctesian/anima.ing"): Inventory | null {
  const observedAt = Date.now();
  try {
    const hosts = readMachines();
    if (!hosts) return null;
    const guests = runners(read(["gh", "api", `repos/${repository}/actions/runners?per_page=100`]));
    return guests ? { observedAt, hosts, guests, registrations } : null;
  } catch {
    // An unavailable CLI or invalid JSON is unknown capacity, never permission to use a host.
    return null;
  }
}
