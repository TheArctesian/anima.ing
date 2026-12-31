# Offline macOS Profiles fixture

From apps/client after the workspace bootstrap, run these local checks in order.

```sh
node_modules/.bin/svelte-kit sync
node_modules/.bin/vitest run --config tests/mac-profiles/vite.config.ts
node_modules/.bin/svelte-check --tsconfig tests/mac-profiles/tsconfig.json --fail-on-warnings
sh tests/mac-profiles/package.sh
```

Packaging creates a new temporary directory and prints its path. It does not start the app.
Use only a clean revision and retain revision.txt, client-status.txt and sha256.txt with the result.
A populated client-status.txt means the package is unsuitable for revision-specific evidence.

In an approved free Mac GUI session, start the executable inside the temporary directory
as `ProfilesFixture.app/Contents/MacOS/ProfilesFixture sample`. Close the window between variants.
Each process has its own nonpersistent WebKit store. An empty window or unavailable storage is a failure.
Use real keyboard and pointer input at 1280 × 800. Open Profiles, then exercise the following checks.
Reopen by selecting Nodes then Profiles.

| Variant | Procedure and expected result |
| --- | --- |
| offline | Check Saved node offline and fallback explanation. Choose Workshop and reopen to confirm it remains selected. |
| sample | Measure. Confirm Workshop · 17 ms and reopen to verify Fastest measured in the last day. |
| unavailable, missing-key | Measure. Confirm No measurements available. or Connect this computer to Link first. Confirm Workshop remains selected. |
| paused, locked | Observe Measuring Workshop and try a second activation before Release sample. Check busy clears. In locked, measurement is disabled and disconnect guidance appears. |
| sample | Choose Local server for Workshop. Reopen and check the selection, then restore Automatic. |
| sample | Choose Amsterdam. In Nodes, Paris yields no matches and Amsterdam shows Workshop. Reopen and check the city. |
| sample | Toggle Trust Workshop as a backup. Reopen to check the state after each toggle. |

This is component-level evidence only. The bundle replaces desktop, hub, device and Link calls
with local doubles. Map, order, protection and availability panels are placeholders. It has no
Tauri command bridge, production session, provider, updater or signing identity. The production
client route, independent before/after comparisons, accessibility checks, traced native inputs,
approvals and revision-bound native proof remain separate requirements. A passing jsdom suite
or successful package build never supplies those results.

## Offscreen component checks

For one isolated run, use the executable with `--self-test sample`. Cases are
`offline`, `sample`, `unavailable`, `missing-key`, `paused`, `locked`, `type`, `city`, and `backup`.
The test process prohibits app activation, leaves the window hidden, and snapshots only the
fixture WebView. Fresh processes isolate scenarios. The three-resource custom scheme provides
HTML, CSS and JavaScript from memory without sharing file access with the web content process.
Each invocation prints a temporary results directory. Retain the exit status, stdout and stderr,
including any sandbox diagnostics. A nonzero exit, missing frame or missing state trace is a failure.
Compare before, during (where present) and after images with the JSON traces. These snapshots show
state transitions inside one build. They are not a comparison of two releases.
