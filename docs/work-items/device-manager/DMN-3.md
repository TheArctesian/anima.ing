# DMN-3: Mark a computer as lost

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DMN-3 |
| Kind | Work item |
| Owner | [design-spec.md](../../spec/design-spec.md) (the device manager, access and sessions) |
| Serves | Work plan Section 4, tier 0 (finish the device manager) |
| Version | 1.0 |
| Date | 2027-01-02 |
| Origin | The operator, 2027-01-02 |

## Reason

When a computer is lost or stolen, the person must end its access in many places, one after the other. One action must do it.

## Scope

- One action in the app marks a computer as lost. It ends what the hub knows that the computer can use, and asks the computer to lock its screen.
- The hub says which parts ended, which wait, and what the person must still do.
- Not in this item: a wipe of the computer, its location, and phones (MOB-090 of [mobile-plan.md](../../plans/mobile-plan.md) can use the parts later).

## Tasks

| Task | Content | State |
| --- | --- | --- |
| DMN-3-T1 | A session ends when the sign-in that opened it ends, as K4 Section 14.5 says for a container terminal | Not started |
| DMN-3-T2 | The requirements, the ruling, the contracts and the wire types | Not started |
| DMN-3-T3 | The hub: the end of each part, the record of a lost computer, and the worker that completes it | Not started |
| DMN-3-T4 | The daemon: the lock of the screen on macOS, Linux and Windows | Not started |
| DMN-3-T5 | The client: the dialog, the result and "Found" | Not started |
