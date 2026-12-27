# A sign-in of the hub itself for a coding agent (draft)

Status: **draft, not approved (CON-001).** Task IT-3 of [extensions-plan.md](../../docs/plans/extensions-plan.md). Do not build from it before a ruling of its own.
It changes K1 ([schema.graphql](../schema.graphql)), K2 ([database.md](../database.md)) and K12 ([hub-runner.md](../hub-runner.md)). The task that builds it moves each part there and deletes this file.

## 1. What the person gets

In Settings, Integrations, the detail of Claude Code or Codex has the button "Sign in". The person opens the page of the vendor, approves, and the hub has a sign-in of its own.
No computer is necessary, and the sign-in of each computer stays as it is. "Copy from a computer" stays as the second way.

| Program | What the person does |
| --- | --- |
| Codex | Opens the page of OpenAI and enters the one-time code that Anima shows |
| Claude Code | Opens the page of Anthropic, approves, and pastes the code that the page shows |

These are the two flows that a managed workspace has today (`managedCodeProviderLogin`). The vendor's own program does the sign-in. Anima never asks for a password.

## 2. The rules

1. Only a person starts a sign-in, in the app or a browser. An API key, a command-line token, an AI agent and an MCP tool cannot (as R-771, MCP-004).
2. The address of the vendor comes from a fixed list in the client. The client shows no other address as a link.
3. The code of the vendor, the pasted code and the login file are in no log, event, audit entry, error, notification, backup or `Debug` output (LOG-007). The two codes are only in memory.
4. The old sign-in stays until the new one works. A cancelled, failed or expired sign-in changes nothing.
5. The hub holds one sign-in for each program. A new one replaces it, from a computer or from this flow.

**This needs an exception to BOT-020.** That rule lets Anima hold a copy that comes from a computer (R-766). Here the login is made on the hub. It is one login of one person for the bots and sessions of that person, not a pool (THR-273).

## 3. K1

```graphql
extend type Subscription {
  "Sign the hub in to a program. Ends the sign-in when the client ends the subscription. Person only, in the app or a browser. CONFLICT while a different sign-in of that program is open. UNAVAILABLE when the hub has no runner that is ready. No MCP tool (MCP-004)."
  hubAgentSignIn(program: AgentThreadLaunchProgram!): HubAgentSignInStep!
}

extend type Mutation {
  "Give the code that the page of the vendor showed. Only the session that opened the sign-in. False when the sign-in ended."
  replyHubAgentSignIn(session: ID!, code: String!): Boolean!
}

type HubAgentSignInStep {
  session: ID!
  state: HubAgentSignInState!
  "With CHALLENGE only: the page of the vendor."
  url: String
  "With CHALLENGE only, for a program that shows a code to enter there."
  code: String
  expiresAt: DateTime!
}

enum HubAgentSignInState { STARTING INSTALLING CHALLENGE CHECKING SUCCEEDED FAILED EXPIRED CANCELLED }
```

CHANGED: `HubAgentSignIn.deviceId` becomes `ID` with no `!`. Null means that the hub signed in itself. `copiedAt` is then the time of that sign-in.
A client of before shows "Copied from a node" for it, and works.

The command is `anima code bot sign-in <program>`. It prints the address of the Integrations page and starts nothing, because rule 1 keeps a command-line token out.

## 4. K2

The next free migration of the range 1100–1119 makes `bots.hub_sign_ins.device_id` nullable. The context of the seal is `bots.hub_sign_ins:<program>:hub` for such a row, and stays as it is for a copy.
The backup leaves the table out, as today.

## 5. K12

| Message | From | Members | What it does |
| --- | --- | --- | --- |
| `login` | hub | `login` (UUID), `program` | Starts the sign-in |
| `loginReply` | hub | `login`, `code` (1 to 1,024 characters of `A–Z a–z 0–9 _ . ~ # -`) | Gives the pasted code to the program |
| `loginCancel` | hub | `login` | Ends it |
| `loginStep` | runner | `login`, `state`, `url` and `code` with a challenge | The hub passes it to the client |
| `loginDone` | runner | `login`, `signIn` (as in `refresh`) | The hub checks the form, seals it and gives it the next revision |

- The sign-in runs as a user of its own, in a home of its own, with mode `0700`. It has no workspace, no git token and no prompt, and no run can read it. It takes no slot. One runs at a time.
- The runner starts the program with the fixed arguments of its recipe. When the program is not installed, the install of Section 6 of K12 goes first.
- It ends after 10 minutes, or 60 seconds after the client goes away. Then the runner ends its processes and deletes the home.
- The runner accepts an address only when its host is in the recipe of the program. Else the sign-in fails.
- These are new messages, so `protocol` goes up by one. A runner of before gives UNAVAILABLE with the words "Update the runner".

A sign-in of the hub ends only when the person removes it, or when the vendor ends it. A sign-out or a removal of a computer does not touch it (Section 8.3 of K12 is for a copy).

## 6. Audit

`agent.sign_in.create` with the program, the person and the revision. `agent.sign_in.refresh` and `agent.sign_in.remove` as today, with no device.

## 7. What stays possible

- Who controls the hub can use this sign-in, as with a copy.
- Who controls the hub can show the code of a sign-in that they started. The client tells the person to check that the page names the right program.
- A run on the hub uses the account of the person at the vendor, with its limits and its cost.

## 8. Tests

- Each state for each program, with a fake program: success, a wrong code, a cancel, the end of the time, a lost channel, and a client that goes away.
- An API key, a command-line token and an AI agent get FORBIDDEN. A second session cannot reply.
- A failed sign-in leaves the old one, and its bots go on.
- An address that is not in the recipe ends the sign-in and is not sent to the client.
- The codes and the login file are in no log, error or audit entry.
- A sign-out on a computer leaves a sign-in of the hub, and still deletes a copy that came from that computer.
- A person tries both programs with a real account, before the release.
