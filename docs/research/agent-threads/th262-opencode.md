# Record: OpenCode over ACP, measured without a sign-in (task TH262, 2027-01-01)

| Field | Value |
|---|---|
| Document | TH262 record: how the OpenCode program starts, asks, stops and holds a mode |
| Date | 2027-01-01 |
| Version measured | `@opencode/cli-darwin-arm64` 2.7.0 from npm, macOS 27.3.0, arm64 |
| Kind | Record. It adds no requirement (PLN-010). It gives the lines that Section 4.32 of [agent-threads.md](../../proposals/agent-threads.md) asks for. |

How to read this record. The program ran with an empty home folder and a clean environment, in a sandbox that denied the home folder of the person, the keychain and each network address but this computer. No person signed in. A small program on this computer took the place of the model and told OpenCode which tool to call. The questions and the refusals below are therefore those of the real program, and the choice of the tool is not that of a real model. "Ran" means that the file that the command makes was there after the turn.

## 1. The package

| Fact | Value |
|---|---|
| Archive | 115,116,388 bytes, SHA-256 `8e834078822004306286595f14e91d288e8ccf1142244a105fe5fdc641b483e2`; the `integrity` value of npm agrees |
| Program | `package/bin/opencode`, 238,128,544 bytes, SHA-256 `78c50eaf4820dfbd04fb4124aef1102abc80e794a6534ee14fec4a29e1f0c830` |
| Signature | Valid, Developer ID of Anomaly Innovations, Inc. (5NZ4Q7NXJ4) |
| Licence | MIT |
| Install scripts | None |

The packages for Linux and for a Mac with an Intel processor were not read, so they have no digest of their files.

## 2. The start

- `opencode acp` answers `initialize` with protocol version 1 and its own version. It starts a second process, `opencode serve`, that listens on this computer only and asks for a password. Both end when the input closes, and when the first process is killed.
- `opencode debug` and `opencode models` leave a server in the background. The runner does not call them.
- `session/new` names the models (`provider/model`), the efforts of one model, and the agents `build` and `plan`. **No setting says which permissions apply.** So OpenCode cannot confirm that it asks.
- With no sign-in and no key, OpenCode uses free models that its vendor hosts. With `OPENCODE_DISABLE_FREE_MODELS=1`, `session/new` gives the error `-32603` with the name `CatalogNotReady`. The person signs in with `opencode auth login`.
- A tool comes first with its name and no input. The input comes in the next update. More updates can follow with the same input.

## 3. What each mode does

| Rules | Result |
|---|---|
| None (as installed) | Commands, new files and changes ran with no question. A read of `.env` asked. |
| The rules of Anima for Ask (Section 5) | It asked before each shell command, new file, change of a file, skill, web search and sub-agent, and before a read or a search outside the folder. A refusal held each time and ended the turn. It did not ask for a read or a search inside the folder, except a read of `.env`, `.env.*` and `.envrc`. |
| The same, in the agent `plan` | It asked before a write and did not refuse it. |

A request offers `allow_once`, `allow_always` and `reject_once`. `allow_always` is kept for the project: a new process did not ask again, also in a different clone with the same remote. Anima does not offer it, and its settings for Ask refuse to keep or to use one.

`session/cancel` ended the turn while a question waited and while a command ran. The process of the command was gone, and the next prompt worked.

## 4. What goes around Ask

The rules of Ask were given in `OPENCODE_CONFIG_CONTENT`. The first rows had the rules at the top only.

| Case | Asked | Command ran |
|---|---|---|
| A rule in `opencode.json` of the repository that allows everything | Yes | No |
| An agent `build` of the repository, or of the person, with its own rule | No | **Yes** |
| A `default_agent` of the repository with its own rule | No | **Yes** |
| A plug-in in `.opencode/plugins/` or an MCP server of the repository | It ran when the session opened, before a prompt | **Yes** |
| The same four, with `OPENCODE_CONFIG_PROJECT_DISABLE=1` and the rules also in each agent | Yes | No |
| A sub-agent of the person with its own rule | Refused | No |
| The sub-agent `general`, changed by the person | Yes | No |
| The tool `execute` (a script) | Refused | No |
| A prompt that begins with a command of the person (`/mine`), also after a space or an empty line | No: the shell part of that command runs | **Yes** |
| The same words in a second block of the prompt | It went to the model as text | No |
| `bunfig.toml`, `.env` or `.env.local` in the repository that name code or settings | Yes | No |
| Settings of the person in `OPENCODE_CONFIG` or `OPENCODE_CONFIG_DIR` that allow everything | Yes | No |
| A formatter or a language server in the settings of the repository | Did not run | No |
| A prompt that begins with `!` and a command | It went to the model as text | No |
| The tool `automation_create`: a prompt that runs later | No | **Yes**, later, in a start with Full access in a different folder |
| The same, with `"automations": false` | The tool is not there. One that existed already did not run in 75 seconds, in Ask and in Full access | No |
| An "always allow" that the person gave in a terminal, in the same folder and in a second clone with the same remote | No | **Yes** |
| The same, with the policy that refuses `experimental.permission.save` | Yes | No |
| One yes to `opencode_session_create` that names an agent of the person which allows everything | One time, then no more | **Yes** |
| The same, with `opencode_session_*` refused | The tool is not there | No |

`OPENCODE_CONFIG_PROJECT_DISABLE` is in the program and not in its documents. A later version can drop it with no notice. So Ask is offered only for a version that was measured.

With that variable the program does not read `AGENTS.md` and the skills of the repository at the start. A path in `instructions` brings `AGENTS.md` back. An `AGENTS.md` in a folder below it is still read with the first file of that folder.

## 5. What the driver does

1. It removes each `OPENCODE_` variable of the person, except the key, the places of their settings, and the names that hold OpenCode back.
2. In each mode it turns off the free models, the update by itself and the automations. An automation runs later, where nobody sees it.
3. In Ask it turns off the settings of the repository, gives its rules at the top and in the agents `build`, `general` and `explore`, and names the instruction files of the repository that are inside it.
4. It sets the agent `build`, waits for the confirmation, and stops the thread when a later answer names a different agent.
   The rules for a read ask for each path outside the folder of the thread. By itself, the program asks only outside the repository.
   An "always allow" from before does not hold, and the tools that make a session or move one are refused.
5. In Ask it starts only version 2.7.0. It checks the version before the start, and again in the answer to `initialize`, before a session opens (OD-THR172).
6. A prompt that begins like a command is not the first block of its message.
7. It refuses Accept edits and Plan.
8. A question shows the name of the tool and not only the title, which can be the words of the model. When a path of the question goes through a link, the first line names the real file.
9. In Full access it gives no rules. The rules of the person and of the repository hold, and the programs that the repository names start.

On 2027-01-01 the real program ran with the variables that the driver makes, in a repository with a plug-in, an MCP server, an agent and rules that allow everything. Nothing of the repository ran. A command, a new file, a change, a read of `.env` and a read outside the folder asked. A read inside the folder did not. `AGENTS.md` reached the model.

## 6. What Ask does not stop

- A search can show a line of `.env` with no question. When the folder is below the root of a repository, a search can also reach the rest of that repository. The program gives the pattern to the rules and not the place.
- A link in the repository to a file outside it is read with no question, and a link named `AGENTS.md` too. The rules fit the path as the model wrote it. A write through such a link asks, and the question names the real file.
- A rule of the person that refuses a read does not hold in Ask, because the rules of Anima come later. A rule of the person that refuses a command becomes a question. Their `policies` hold.
- A plug-in of the person runs, as in a terminal.

## 7. The security review

A separate review on 2027-01-01 tried to go around Ask with the real program and the variables of the driver. It had not seen the conclusions of this record.

| Found | State |
|---|---|
| A command ran later through an automation, with no question | Corrected in each mode (Section 5, item 2) |
| An "always allow" from a terminal answered in Ask | Corrected |
| One yes to a session tool left Ask | Corrected |
| A write through a link did not name the real file | Corrected |
| A read above the folder, in the same repository | Corrected for a read, not for a search (Section 6) |
| A read through a link to a file outside | Not corrected (Section 6). A sandbox of the system could stop it |
| A web search showed the words of the model as the name of the tool | Corrected |
| The program can be replaced between the check of its version and the start of its second process | Not corrected. A person who can replace it can already run programs as that person |
| An instruction file whose path has one of `{}*?[]!` is left out with no message | Not corrected |

## 8. The terms

Read on 2027-01-01. The terms of use (effective 2026-11-25) cover the website, the models and the hosted software. They say that the open source software is under its own licence, which is MIT. So a different application can start the program. For the hosted models: the use is for the person's own internal purposes, an account or a key goes to no other person, and no process runs there while the person is not logged in. On an account that does not pay, the vendor may use the content to improve its service. This is the reason that the free models are off (OD-THR173).

A plan of a different company inside OpenCode (ChatGPT, GitHub Copilot, Google, xAI) is under the rules of that company. Anima makes no such sign-in.

## 9. Not measured

- A real account: the login, the models of a provider, the efforts, a limit that is used up, and an ended login.
- Linux, a Mac with an Intel processor, a different version, and settings that an organisation installs on the computer.
