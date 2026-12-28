import type { DawarichInput, SourceAccount } from '../api';

/** The hub names an account after the origin of its address (`instance_key` in `account_key.rs`). */
function instanceOf(address: string): string | null {
  return URL.canParse(address.trim()) ? new URL(address.trim()).origin : null;
}

/**
 * The name to send. To connect a known address again replaces its key and its name on the hub, so with no name typed the
 * account keeps the name that it has.
 */
export function labelFor({ label, baseUrl }: Pick<DawarichInput, 'label' | 'baseUrl'>, accounts: readonly Pick<SourceAccount, 'instanceKey' | 'label'>[]): string {
  if (label.trim() !== '') return label.trim();
  const instance = instanceOf(baseUrl);
  return accounts.find((account) => account.instanceKey === instance)?.label ?? 'Dawarich';
}
