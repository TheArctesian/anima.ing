# Hosting parity checks (H63)

H63 checks the entry points for the Hosting tasks in the [hosted applications plan](../../plans/hosted-applications-plan.md#hosting-workflows-for-agents). It checks the existing surfaces with a synthetic fixture. Each downstream task owns its full runtime acceptance.

## Discovery and runtime evidence

The [discovery inventory](../../../crates/anima-cli/tests/it/coverage/hosting.json) maps H65 to H126 to the known K1 roots, CLI paths, MCP tools, and UI actions. It records discovery, runtime evidence, or a known gap for each row. The documents gate compares the inventory to the plan table and checks the exact H72 and H78 evidence bindings. The checks compare the inventory to K1 and the GraphQL documents of the Hosting commands, the actual CLI help tree, and the actual MCP tool list. A missing expected operation or a discovered operation without a task fails. Each excluded entry in a shared namespace has an explicit reason. The inventory names the reviewed H16, H19, and H58 additions in the pending Hosting integration. When their K1 roots appear, the same test requires their CLI paths and MCP tools.

The [CLI and MCP tests](../../../crates/anima-cli/tests/it/containers/hosting.rs) run the real command and server against a loopback hub. They check the same full container and application IDs, running state, and per-device hub refusal. They parse the outgoing GraphQL and check the variable binding, exact target, and public fields. They check every request, including the MCP startup read. The successful fixture reply carries a synthetic private value. It stays out of CLI and tool output.

The [Applications UI test](../../../apps/client/src/lib/hosting/contracts/inventory.svelte.test.ts) mounts the production list with the real client adapter and executes its requests against K1. It uses the same fixture as the command and tools. A readable machine stays visible beside a denied machine. Details reads the exact device and container only after the signed-in operator selects the row. The detail response contains a synthetic marker so the test can detect a protected read during inventory loading.

The [Catalogue CLI and MCP tests](../../../crates/anima-cli/tests/it/catalogue/parity.rs) compare search, tier, class and exact tag filters, and the returned recipe details and requirements. The [Catalogue UI test](../../../apps/client/src/lib/catalogue/view.svelte.test.ts) exercises the filtered list and opens the available featured recipe. The Hub read acceptance checks the shipped catalogue data in the [Catalogue tests](../../../crates/hub/tests/it/catalogue.rs).

H130 extends H68. The [Hub read](../../../crates/hub/tests/it/daemon/surfaces.rs) checks the existing K1 device ID, metrics source, staleness and daemon version for a fleet reader. [CLI and MCP](../../../crates/anima-cli/tests/it/hosting/readiness.rs) report a separate `daemonVersion` observation. The version check uses the Hub’s stale flag for that read. The flag can change after the initial machine lookup. An older daemon can omit it. `DAEMON_STALE` and `NON_DAEMON_SOURCE` indicate unavailable evidence. The [machine detail](../../../apps/client/browser/gallery/hosting/machine-observations/machine-readiness.gallery.ts) keeps the Docker and Compose results on older Hubs. The version describes the last check and grants no execution rights.

## Authority and gaps

- **H65, H78**. The client transport and CLI preserve the hub's CONFLICT code for a missing SSH credential. The MCP error has the hub's reason in text. A structured error code and the cross-client handoff record remain open under H65.
- **H79, H80, H106, H109**. Direct container detail, raw logs, cleanup and route creation retain the operator boundary. The [D-23 test](../../../crates/hub/src/fleet/access/tests/key_roots.rs) requires FORBIDDEN for the named K1 roots with a write key. The MCP test requires direct execution calls to fail without a hub request under both a permissive operator login and a key with no extra permissions. H109 adds the scoped private route proposal and receipt through its dedicated opt-in. It uses working inventory and catalogue tool discovery as positive controls.
- **H74, H85 to H88**. Tool discovery and a job or source read leave submission authority undetermined. The access design in H64 and the operation scopes in H65 govern restricted work.
- **H76, H77, H90, H91**. The pending integration has per-machine apply recovery, operator step logs, adopted-project controls and status, and image rollback. The known entry points are in the discovery inventory. Actor-scoped recovery, safe control and rollback history still have their own tasks.
- **H104, H105**. Docker usage is available from the hub and MCP. CLI image and volume JSON omit the aggregate usage. Full mount details remain operator-only under H79.
- **H112**. Persisted route flags are serving guards. Trusted application membership and machine consent need their own end-to-end acceptance.
- **H115 to H127**. The customer-zone workflow and final journey remain to prove. H122 to H126 remain deferred.

The task rows in the plan state the remaining acceptance cases for each workflow. Verify the operation before reporting runtime parity. Missing or failing runtime evidence fails its check. Removing an assertion or adding an exception requires a reviewed baseline change.
