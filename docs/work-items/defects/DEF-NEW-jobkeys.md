# DEF-NEW-jobkeys: an API key cannot run the job commands, because the CLI sends the whole job document

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-jobkeys |
| Kind | Defect |
| Owner | [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md) W3 (the `anima job` commands and their MCP tools); [cli-mcp-plan.md](../../plans/cli-mcp-plan.md) (CMD-030) |
| Serves | Row 3a of the work plan (Projects) |
| Version | 1.0 |
| Date | 2026-12-18 |
| Origin | Found by task A5f ([a5f-private-restore.md](../../research/builds/a5f-private-restore.md), finding F14) in a disposable hub test on the branch `projects/a5f-private-restore`, and confirmed by its independent review. Not a GitHub issue (PLN-012). |

## Cause

Read in the code at `ba08c95e1`.

- The CLI sends each GraphQL document whole. `graphql_client` puts the whole file into `QUERY`, and `crates/anima-cli/src/hub.rs` sends it with the name of the operation.
- `crates/anima-cli/src/jobs/work.graphql` holds the queries `JobList`, `JobDetail` and `JobProgress` and the mutations `JobStop`, `ProjectBuildQueue` and the job device mutations.
- The hub checks the roots of each operation of a document, not only the operation that runs (`roots_admitted` in `crates/hub/src/fleet/access/guard.rs`). `stopJob` is in `API_KEY_REFUSED_ROOTS` (`crates/hub/src/fleet/access/guard/refused.rs`).
- So the hub refuses each document of `work.graphql` for each API key, read or write, with FORBIDDEN "This token cannot do that. Sign in to the hub to do it.". This applies to `anima job list`, `anima job get`, and the MCP tools `anima_job_list`, `anima_job_get` and `anima_project_build_list`.
- The A5f test saw the refusal of `JobList` with a read key before any private store existed. The same key gets an answer for a document that holds only `JobList` or `JobDetail` and the fragment `JobView`.

## Correction

Not built. A possible correction: one document for each operation, or the hub checks only the operation that runs, with a test of each job command and tool with a read key and a write key. The A5f test `restore/clients.rs` sends the CLI's own files, so it changes with the correction.

## Check

No human check is necessary: a hub test with an API key can prove the correction.
