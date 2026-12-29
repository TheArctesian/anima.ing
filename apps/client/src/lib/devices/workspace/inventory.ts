import type { Hub } from '$lib/hub/hub';

// Status, readings and heartbeats have streams. Configuration changes do not.
const listeners = new WeakMap<Hub, () => void>();

export function watchInventory(hub: Hub, changed: () => void): () => void {
  listeners.set(hub, changed);
  return () => { listeners.delete(hub); };
}

export function inventoryChanged(hub: Hub): void {
  listeners.get(hub)?.();
}
