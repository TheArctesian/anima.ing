# The copy of a sign-in from a node to the hub (K8 Section 14 and one K1 read), approved by R-770

Status: **approved under CON-001 by R-770 (2026-12-08), with OD-THR145 B, OD-THR146 A and OD-THR147 A.**
Task TH205 moved Section 14 into [daemon-push.md](daemon-push.md) (Section 14 there is the one text of it) and the K1
text below into [schema.graphql](schema.graphql), as TH31 did for R-460. What stays here is the table of the errors of
`copyAgentSignInToHub`, which schema.graphql cannot hold. This text changes only by a ruling.

Owner: task TH204 of [agent-threads.md](../docs/proposals/agent-threads.md) (its report: `copyAgentSignInToHub`
has no transport, and the daemon has no sign-out report). The rules that this text cannot hold, the threat model
and the open decisions are in Section 6.15.2 of that document. Decisions: OD-THR145 to OD-THR147 (decided, R-770). Each
line that comes from one of them names it.

Requirements: THR-264 (the hub copies the sign-in from a node that the person names, and deletes the copy when
the person signs out on that node), THR-273, THR-285, the exception of BOT-020 of
[bots.md](../docs/proposals/bots.md) (R-766, item 4), BOT-022 (the sign-in state comes from the status
command of the program, not from its login file), LOG-007, MCP-004. K1 `copyAgentSignInToHub`,
`removeHubAgentSignIn` and `hubAgentSignIns` are approved (R-768) and do not change here.

## 14. The copy of a sign-in

Moved to Section 14 of [daemon-push.md](daemon-push.md) by TH205.

## K1: the read of the sources and the errors of the copy

```graphql
extend type Query {
  "NEW. For each node, and each program that the node reports: its sign-in state and whether the hub can copy its sign-in (K8 Section 14.2). Person only. No MCP tool: it names the place of a sign-in (THR-281)."
  agentSignInSources(program: AgentThreadLaunchProgram): [AgentSignInSource!]!
}

"NEW. What one node reports about one program. No account, address, path or token."
type AgentSignInSource {
  deviceId: ID!
  program: AgentThreadLaunchProgram!
  state: AgentSignInState!
  copy: AgentSignInCopy!
  reportedAt: DateTime!
}

"NEW. From the status command of the program (BOT-022)."
enum AgentSignInState { SIGNED_IN SIGNED_OUT UNKNOWN }

"NEW. PERMITTED: the switch at the machine permits it (OD-THR145). OFF: it does not. UNSUPPORTED: Claude Code on macOS (the Keychain), or a daemon of the system unit."
enum AgentSignInCopy { PERMITTED OFF UNSUPPORTED }
```

`copyAgentSignInToHub` (approved, R-768) waits at most 20 seconds for the copy. Its errors are the codes of
K7; this draft adds no code. The messages are fixed sentences and name no value of the file:

| Result of the request | K1 error | Message (the client shows it) |
| --- | --- | --- |
| `sent` | none | — |
| The node is not up for copies (down, or its switch names no program), no answer in 20 seconds, or too many requests | `UNAVAILABLE` | "<node> is down, or it does not permit a copy. At that computer, run `anima-daemon sign-ins allow <program>`." |
| `off` | `VALIDATION`, field `device` | "<node> does not permit a copy of <program>. At that computer, run `anima-daemon sign-ins allow <program>`." |
| `unsupported` | `VALIDATION`, field `device` | Claude Code on macOS: "Claude Code on macOS keeps its sign-in in the Keychain. Anima cannot copy it. Name a Linux node." System unit: "The daemon of <node> runs as a system service and cannot read the sign-in of a person." |
| `missing` | `VALIDATION`, field `device` | "<program> is not signed in on <node>, or it keeps its sign-in in a place that Anima does not read." |
| `refused` | `VALIDATION`, field `device` | "The sign-in file of <program> on <node> has an owner, a mode or a link that Anima does not accept. It must be a plain file with mode 0600." |
| `too_large`, `unreadable` | `VALIDATION`, field `device` | "The sign-in file of <program> on <node> is not a sign-in that Anima can copy." |
| The device does not exist or is of a different account | `NOT_FOUND` | — |

The client reads `agentSignInSources` before it offers a node: a node with `UNSUPPORTED` shows in grey with the
sentence of its row, and a node with `OFF` shows the command that turns it on. It never shows a path or an account.
