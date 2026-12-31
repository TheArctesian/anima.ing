// Dry run with a disposable account. No claim, dispatch, registration or policy change on either service.
import { MacTests } from "./controller.ts";
import { snapshot } from "./inventory.ts";
import { available } from "./placement.ts";
import { Pilot } from "./store.ts";

const inventory = snapshot(new Map());
const store = new Pilot(":memory:");
try {
  const preview = new MacTests(store, () => inventory);
  store.setEnabled(true);
  const policy = { enabled: true, excluded: new Set<string>() };
  const route = preview.request({ run: 1, attempt: 1, job: "macos", event: "workflow_dispatch",
    trusted: true, source: "a".repeat(40), base: "b".repeat(40) });
  console.log({
    mode: "preview",
    inventory: inventory ? "read" : "unknown",
    compatible: inventory?.hosts.length,
    eligibleBeforeRegistration: inventory?.hosts.filter(h => available(h, policy)).length,
    trustedBindings: store.bindings().size,
    route: route.phase,
    dispatched: false,
  });
} finally {
  store.close();
}
