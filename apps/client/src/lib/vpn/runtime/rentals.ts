import { cloud, type ExitHost, type ExitStatus } from '$lib/desktop/link/exit';
import { read, write } from './preferences';

export interface Rental {
  name: string;
  id: string;
  label: string;
  start: number;
  monthly: number;
  expiry: number;
  onDisconnect: boolean;
  connected?: boolean;
  failed?: boolean;
}

export function rentals(origin: string): Rental[] {
  try {
    const items: unknown = JSON.parse(read(origin, '.rentals'));
    if (Array.isArray(items)) return items.filter((row: Rental) => row?.id && row.name && row.label);
  } catch { /* No orders yet. */ }
  return [];
}

export function update(origin: string, id: string, row?: Rental): void {
  const next = rentals(origin).filter((r) => r.id !== id);
  if (row) next.push(row);
  write(origin, '.rentals', JSON.stringify(next));
}

export function cost(row: Rental, now: number): string {
  const hours = Math.max(1, Math.ceil((now - row.start) / 3600000));
  return (row.monthly * hours / 672).toFixed(3);
}

// A lost create reply is reconciled against the unique local order label.
// Never reissue a purchase or adopt another order with the same display name.
async function reconcile(origin: string, row: Rental): Promise<void> {
  if (Date.now() - row.start < 90000) return;
  try {
    const host = await cloud<ExitHost>({ action: 'status', name: row.name, label: row.label, vault: origin });
    if (!host.id) return;
    update(origin, row.id);
    update(origin, host.id, { ...row, id: host.id, failed: false });
  } catch {
    update(origin, row.id, { ...row, failed: true });
  }
}

function due(row: Rental, status: ExitStatus, current: boolean): boolean {
  if (row.expiry > 0 && Date.now() >= row.expiry) return true;
  return row.onDisconnect && !!row.connected && !current && (status.action === 'stop' || status.action === 'connect');
}

export async function cleanup(origin: string, status: ExitStatus): Promise<void> {
  if (status.options && status.options.hub !== origin) return;
  for (const row of rentals(origin)) {
    if (row.id.startsWith('pending:')) {
      await reconcile(origin, row);
      continue;
    }
    const current = status.value === row.label && status.action !== 'stop';
    if (current && !row.connected) {
      row.connected = true;
      update(origin, row.id, row);
    }
    if (!due(row, status, current)) continue;
    try {
      await cloud({ action: 'destroy', name: row.name, label: row.label, vault: origin, confirm: row.id });
      update(origin, row.id);
    } catch {
      update(origin, row.id, { ...row, failed: true });
    }
  }
}
