// The hub owns user consent. Unknown or older hubs must never enable a Mac.
import type { Pilot } from "../pilot/store.ts";

function object(v: unknown): v is Record<string, unknown> {
  return v !== null && typeof v === "object" && !Array.isArray(v);
}

export function syncPolicy(store: Pilot, response: unknown) {
  const policy = object(response) && !response.errors && object(response.data) ? response.data.macTestBuilders : null;
  if (!object(policy) || typeof policy.enabled !== "boolean" || !Array.isArray(policy.excluded)
    || !policy.excluded.every((id: unknown) => typeof id === "string" && /^[a-f0-9-]{36}$/.test(id))) {
    store.setEnabled(false);
    return;
  }
  store.syncAccount(policy.enabled, new Set<string>(policy.excluded as string[]));
}
