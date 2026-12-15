import type { ExitStatus } from '$lib/desktop/link/exit';
import type { LinkDevice } from '$lib/link/api';

export type Preferences = Record<string, string>;
export const key = (origin: string) => 'anima.vpn.last.' + origin;

export function read(origin: string, suffix: string): string {
  try { return localStorage.getItem(key(origin) + suffix) ?? ''; } catch { return ''; }
}

export function write(origin: string, suffix: string, text: string): void {
  try { localStorage.setItem(key(origin) + suffix, text); } catch { /* Local history is optional. */ }
}

export function preferences(origin: string): Preferences {
  try {
    const data: unknown = JSON.parse(read(origin, '.profiles'));
    if (data && typeof data === 'object' && !Array.isArray(data) && Object.values(data).every((v) => typeof v === 'string')) return data as Preferences;
  } catch { /* First use. */ }
  return {};
}

export function remember(origin: string, status: ExitStatus): void {
  if (status.action !== 'connect' || !status.options || status.options.hub !== origin) return;
  const id = status.options.target;
  write(origin, '.resume', id);
  const history = read(origin, '.recent').split(',').filter((s) => s && s !== id);
  write(origin, '.recent', [id, ...history].slice(0, 6).join(','));
  if (status.traffic?.latency) write(origin, '.rtt.' + id, Date.now() + '/' + status.traffic.latency);
}

export function latency(origin: string, id: string): number {
  const [at, ms] = read(origin, '.rtt.' + id).split('/').map(Number);
  return at > Date.now() - 86400000 && ms > 0 ? ms : 0;
}

export function fastest(origin: string, nodes: readonly LinkDevice[]): LinkDevice | undefined {
  const score = (node: LinkDevice) => latency(origin, node.key) || (node.path === 'DIRECT' ? 100000 : 200000);
  return [...nodes].sort((a, b) => score(a) - score(b) || a.streams - b.streams)[0];
}

export function online(nodes: readonly LinkDevice[], caller: string): LinkDevice[] {
  return nodes.filter((n) => n.key !== caller && n.lastPresent && Date.parse(n.lastPresent) > Date.now() - 45000);
}

// A pending purchase has one observer. The VPN page hands it to the app shell on navigation.
const panels = new Set<string>();
export function showPanel(origin: string): () => void {
  panels.add(origin);
  return () => panels.delete(origin);
}
export function background(origin: string): boolean {
  return !panels.has(origin);
}

let generation = 0;
export function invalidate(): void { generation++; }
export function pendingAttempt(): () => boolean {
  const ticket = generation;
  return () => generation !== ticket;
}
