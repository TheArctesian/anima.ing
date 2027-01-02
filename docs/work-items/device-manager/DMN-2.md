# DMN-2: Security checks of a device

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DMN-2 |
| Kind | Work item |
| Owner | [design-spec.md](../../spec/design-spec.md) (the device manager) and `contracts/daemon-push.md` (K8) |
| Serves | Work plan Section 4, tier 0 (finish the device manager) |
| Version | 1.0 |
| Date | 2027-01-02 |
| Origin | The operator, 2027-01-02 |

## Reason

Anima.ing shows if a computer is up and how busy it is. It does not show if the computer is safe: if its disk is encrypted, if its firewall is on, if it installs security updates, and if a person can sign in to it over SSH with a password.

## Scope

- The daemon reads four facts of its computer and sends only an identifier and a state for each: disk encryption, firewall, automatic updates, and SSH password sign-in.
- The hub keeps the newest report, and the command line, the MCP tools and the client show it.
- A fact that the daemon cannot read is "unknown". It is never "pass".
- Not in this item: a change of a setting on the computer, a query that a person writes, an alert, and a rule that keeps work away from a computer.

## Tasks

| Task | Content | State |
| --- | --- | --- |
| T1 | The requirement, the ruling and the contracts K1, K2, K3 and K8, with the wire types | Not started |
| T2 | The readers of the daemon for macOS, Linux and Windows, and their place in each batch | Not started |
| T3 | The hub: the table, the intake of a batch, and the reads of K1 | Not started |
| T4 | The command `anima device` and the MCP tools | Not started |
| T5 | The client: the card of a device and the list of the devices with a failed check | Not started |
