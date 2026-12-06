import { nodeCodeApi } from '../api';
import type { CodeMobileInventoryQuery, MobileInventoryState } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

export type MobileInventory = NonNullable<CodeMobileInventoryQuery['capabilities'][number]['mobileTools']>;
export type InventoryAnswer = { readonly kind: 'read'; readonly inventory: MobileInventory } | { readonly kind: 'empty' | 'failed' };

export async function readMobileInventory(hub: Hub, device: string): Promise<InventoryAnswer> {
  const result = await nodeCodeApi(hub).mobileInventory();
  if (!result.ok) return { kind: 'failed' };
  const inventory = result.value.capabilities.find(({ device: listed }) => listed.id === device)?.mobileTools;
  return inventory == null ? { kind: 'empty' } : { kind: 'read', inventory };
}

const words: Readonly<Record<MobileInventoryState, string>> = {
  READ: 'Reported',
  MISSING: 'Tool missing',
  UNSUPPORTED: 'Unsupported on this node',
  TIMED_OUT: 'Read timed out',
  EXITED: 'Read failed',
  INVALID_OUTPUT: 'Invalid response',
  TOO_LARGE: 'Response exceeded the size limit',
  UNKNOWN: 'Status unknown',
};

export function probeWords(state: MobileInventoryState): string {
  return words[state];
}
