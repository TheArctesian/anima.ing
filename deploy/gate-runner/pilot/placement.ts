// Only Anima's controller supplies these inputs. A workflow requests a gate, never a device.
export interface Host {
  name?: string;
  id: string;
  status: string;
  maintenance: boolean;
  metricsStale: boolean;
  work: {
    onAtMachine: boolean;
    onInHub: boolean;
    excluded: boolean;
    heldOffUntil: string | null;
  } | null;
}

export interface Account {
  enabled: boolean;
  excluded: ReadonlySet<string>;
}

export interface Guest {
  id: number;
  status: string;
  busy: boolean;
  labels: { name: string }[];
}

export interface Inventory {
  observedAt: number;
  hosts: Host[];
  guests: Guest[];
  // Bound at JIT registration by the trusted controller, never inferred from a name or label.
  registrations: ReadonlyMap<number, string>;
}

export function available(host: Host, account: Account) {
  return account.enabled === true && !account.excluded.has(host.id)
    && host.status === "UP" && host.maintenance === false && host.metricsStale === false
    && host.work?.onAtMachine === true && host.work.onInHub === true
    && host.work.excluded === false && host.work.heldOffUntil === null;
}

export function fresh(inventory: Inventory | null, now: number): inventory is Inventory {
  return inventory !== null && Number.isSafeInteger(inventory.observedAt)
    && inventory.observedAt <= now && now - inventory.observedAt <= 15_000;
}

function compatible(g: Guest) {
  const required = ["self-hosted", "macOS", "ARM64", "anima-vm"];
  return Number.isSafeInteger(g.id) && g.id > 0 && g.status === "online" && g.busy === false
    && required.every(name => g.labels.some(label => label.name === name));
}

export function eligible(pool: Inventory | null, account: Account, now: number) {
  if (!fresh(pool, now)) return [];
  const allowed = new Set(pool.hosts.filter(h => available(h, account)).map(h => h.id));
  return pool.guests.filter(compatible).flatMap(g => {
    const host = pool.registrations.get(g.id);
    return host && allowed.has(host) ? [{ host, guest: g.id }] : [];
  });
}
