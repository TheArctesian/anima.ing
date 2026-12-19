# DEF-NEW-keyrollbacklimit: a rollback that an API key queues is outside the per-key limit and is ordered as login work

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-keyrollbacklimit |
| Kind | Defect |
| Owner | [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) task H91 (roll back an image); the rule is K10 Section 4 of [work-route.md](../../../contracts/work-route.md) |
| Serves | Row 4.9 of the work plan (hosted applications) |
| Version | 1.0 |
| Date | 2026-12-18 |
| Origin | The review of task H179 (finding F6 of [h179-change-review.md](../../research/hosting/h179-change-review.md)), on the branch `hosted/h179-change-review`, from a read of the code at `8ea4e6c44` and a test with a disposable PostgreSQL. Not a GitHub issue (PLN-012). |

## What is wrong

K10 Section 4 gives two rules for container items. In one class of the order of the claim, an item
of a login is before an item of an API key. The Hub makes at most 6 container items in a minute,
and holds at most 12 that are not final, for one API key and one machine. `application_back` is a
container type (K10 Section 6.4.9), and an API key may ask for it (Section 6.4.12, R-818).

The Hub does not keep the name of the key on a rollback. Thus:

- The per-key limit never counts a rollback. The key can queue more rollbacks and more container
  items than the limit permits.
- The claim order puts the rollback of a key in the class of login work, before each item of an API
  key that was queued earlier.

## Cause, from the code

Read in the code at `8ea4e6c44`.

- `crates/hub/src/work/jobs/hosting/back.rs:31`: `admit` returns the name of the API key, and the
  rollback discards it. `admit` checks the limit for the rollback itself with that name.
- `crates/hub/src/work/jobs/hosting/back.rs:39`: `store::insert(&mut tx, &job, None)` writes
  `host_api_key` as null. Compare `enqueue.rs` (`insert_queued`), which writes the name for a
  container action.
- `crates/hub/src/work/jobs/store/hosting.rs:44-62` (`key_has_room`) counts only the rows whose
  `host_api_key` is the name of the key.
- `crates/hub/src/work/jobs/store/hosting.rs:108`: the claim orders by
  `(host_api_key IS NOT NULL)`, so a null name is ordered as login work.

## Effect

An MCP agent with a WRITE key calls `anima_application_back` (a tool of the kind Write) for each
application of one machine. The Hub queues each rollback. None of them counts toward the 6 items in
a minute or the 12 that are not final for that key and machine. Each rollback is claimed before
each item of an API key that was queued earlier, as if a person had asked for it. The key can then
still queue 6 container actions in the same minute.

The test
`h179_negative_control_a_key_rollback_is_outside_the_key_container_work_limit`
(`crates/hub/tests/it/jobs/application_apply/changes/back.rs`) shows the limit part: one key queues
a rollback and six container actions in one minute, and only a seventh container action is
refused. The mutant M3 of the record, which keeps the name, makes the sixth container action be
refused. No test shows the claim order part.

## Correction (proposed; not built)

- [ ] `enqueue_application_back` keeps the name that `admit` returns and passes it to
      `store::insert`, as the container action does.
- [ ] Invert the negative-control test: the rollback counts, so the sixth container action of the
      key in the same minute is refused. Rename it to say what it proves.
- [ ] A test of the claim order: a rollback of a key is claimed after a container item that a
      login queued later, in the same class of the order.
- [ ] Look again at `enqueue_application_remove` and `enqueue_adopted_apply`. They also write a null
      name. Today no name reaches them: their GraphQL roots refuse an API key (Section 6.4.12).
