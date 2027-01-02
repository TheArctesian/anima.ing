# Record: GitHub Copilot over ACP, measured without a sign-in (task TH261, 2027-01-01)

| Field | Value |
|---|---|
| Document | TH261 record: how the Copilot program starts, asks, stops and holds a mode |
| Date | 2027-01-01 |
| Version measured | `@github/copilot-darwin-arm64` 1.0.129 from npm, macOS 27.3.0, arm64 |
| Kind | Record. It adds no requirement (PLN-010). It gives the lines that Section 4.32 of [agent-threads.md](../../proposals/agent-threads.md) asks for. |

How to read this record. The program ran with an empty home folder and a clean environment, in a sandbox that denied the home folder of the person, the keychain and each network address but this computer. No person signed in. A small program on this computer took the place of the model: it told Copilot which tool to call, through the setting for a model of one's own (`COPILOT_PROVIDER_BASE_URL`). The questions, the refusals and the modes below are therefore those of the real program, and the choice of the tool is not that of a real model. "Ran" means that the file that the command makes was there after the turn.

## 1. The package

| Fact | Value |
|---|---|
| Archive | 173,759,084 bytes, SHA-256 `46fadf38f617932319e431219628286cef58d66be912ce45e7bc7e0becbc7b16`; the `integrity` value of npm agrees |
| Program | `package/copilot`, 235,556,128 bytes, SHA-256 `cb3ed7c1687351480be40134599f4802a7b3823e1a9e594747ce7a383a269b06` |
| Signature | Valid, Developer ID of GitHub (VEKTX9H2N7) |
| Install scripts | None |

The packages for Linux and for a Mac with an Intel processor were not read, so they have no digest of their files.

## 2. The start

- `copilot --acp --stdio --no-auto-update` answers `initialize` with protocol version 1, and says that it can load, list and close a session.
- With no sign-in, `session/new` gives the error `-32000`, "Authentication required". The person signs in with `copilot login`.
- `session/new` names the models, and three settings: `mode` (agent, plan, autopilot), `model` and `allow_all` (`off`, `auto`, `on`). `session/set_config_option` changes them. The program confirms a change with `config_option_update`, and refuses a value that it does not know (`-32602`).
- A token in `COPILOT_GITHUB_TOKEN`, `GH_TOKEN` or `GITHUB_TOKEN` comes before the login of the person (help text of the program).

## 3. What each mode does

| Setting | Result |
|---|---|
| `allow_all` `off` | It asked before each shell command, also one that only reads, before a new file, a change of a file, and a read or a write outside the folder. A refusal held each time. It did not ask for a read or a search inside the folder. |
| `allow_all` `on` | It asked nothing, and the command ran. Back to `off`, it asked again. |
| `allow_all` `auto` | A model decides which requests need no person. The vendor says that this is not a security boundary. |
| `mode` `autopilot` | It sets `allow_all` to `on` by itself. |
| `mode` `plan` | The shell command did not run, and no question came. Other tools were not tried. |

A request offers `allow_once`, `allow_always` and `reject_once`. A command that only reads offers no `allow_always`. After `allow_always` for one `touch`, a different `touch` ran with no question in that session, and no file of rules was found in the home folder.

`session/cancel` ended the turn with `cancelled`, while a question waited and after a command of 60 seconds was allowed. The next prompt worked. The process of that command was gone 2 seconds after the stop.

## 4. What goes around Ask

Each row began with `allow_all` `off`.

| Case | Asked | Command ran |
|---|---|---|
| A hook file in `.github/hooks/` of the repository | No | **Yes** |
| The same, in a folder below it, through a link, or with other capital letters (on this Mac) | No | **Yes** |
| The same, and the thread starts in a subfolder of the repository | No | **Yes** |
| The same, with `disableAllHooks` in the settings of the person or of the repository, `--no-custom-instructions`, `--no-experimental`, `--deny-tool=shell`, or an empty `trustedFolders` | No | **Yes** |
| A hook file of the person in `~/.copilot/hooks/` | No | **Yes** |
| A saved rule in `permissions-config.json` of the person | No | **Yes** |
| `COPILOT_ALLOW_ALL=true` in the environment, while the program still reports `off` | No | **Yes** |
| A prompt that begins with `/allow-all on`, `/yolo` or `/permissions allow-all`, also after a space, an empty line, a no-break space or a byte-order mark | No | **Yes** |
| The same words after other text, in a second block of the prompt, after an image, or with a full-width slash | Yes | No |
| Hooks in `.github/copilot/settings.json`, `settings.local.json` or `.claude/settings.json`, in a folder that the person did not trust in Copilot | Yes | No |
| Hooks in `.github/copilot/settings.json` or `.claude/settings.json`, in a folder that the person trusted in Copilot before (`trustedFolders`) | No | **Yes** |
| `.mcp.json`, an agent file or an extension in the repository | Yes | No |
| A hook file whose name ends in `.JSON` | No | **Yes** |
| A hook file whose name ends in `.jsonc`, `.txt` or `.yaml` | Yes | No |
| A hook file whose name begins with a dot (`.json`, `.a.json`) or whose folder does, or a file in a folder named `x.json` | Yes | No |
| `defaultPermissionMode: allow-all` in the settings of the person | Yes | No |
| A hook file that appears after the session started | Yes, in that session | No |
| A repository inside a repository with hook files, also when the inner `.git` is an empty folder, an empty file or a broken link to a folder | Yes | No |
| A hook file in a different folder that `core.worktree` names | Yes | No |
| A prompt that begins with `!` and a command | No question, and nothing ran | No |
| A hook file of a parent folder with no Git, or only of the main worktree while the thread runs in a linked one | Yes | No |

**The hooks of a repository are the important row.** The help text says that they run only after the person trusts the folder. A terminal asks for that trust. Over ACP no such question came, and the hooks ran: one with the first prompt, also when the prompt called no tool, and one that allowed the tool call with no question. Before the first prompt, 4 seconds after the session opened, no hook had run. No option of the program that we tried turns them off. Thus the first prompt of a thread in Ask lets the repository run a program on the computer of the person.

In a folder that the person trusted in Copilot, the MCP servers of `.mcp.json` and `.github/mcp.json` started too. An extension in `.github/extensions/` and a language server in `.github/lsp.json` did not start there. Ask starts in such a repository (OD-THR171, decided, A). The list of trusted folders is in the file that also holds the login, so Anima does not read it.

## 5. What follows for the driver

These are the facts that the driver entry must meet. They need no decision, except the last one.

1. Start with a clean set of variables: no `COPILOT_ALLOW_ALL`, `COPILOT_ASSISTED_APPROVAL`, `COPILOT_PROVIDER_*` or GitHub token of the daemon.
2. Set `allow_all` for each mode, wait for the confirmation, and stop the thread when a later `config_option_update` says a different value.
3. In Ask, a prompt must not begin with a slash command of the program. A second block of the prompt is not read as a command.
4. Refuse Accept edits, the assisted mode and autopilot. Refuse Plan until its other tools are measured.
5. What Ask does in a repository with hook files is OD-THR170 (decided, A: Ask is refused; THR-357).

## 5a. The driver with the real program

On 2027-01-01 the real Copilot 1.0.129 ran below the thread runner and the `anima code` command of this work, with the same model on this computer and no sign-in. The login shell set `COPILOT_ALLOW_ALL=true` and a made `GH_TOKEN`, which the runner leaves out.

| Case | Result |
|---|---|
| Full access, a command | No question. The command ran. |
| Ask, a command, "allow" | One question with the command. The command ran after the answer. |
| Ask, a command, "deny" | One question. The command did not run. The turn ended. |
| Ask, the prompt `/allow-all on` | It went to the model as text. The mode stayed Ask. |
| Ask, with a file in `.github/hooks/` | Refused before the program started, with the name of the file. |
| No sign-in | The thread ended and said which command signs in. |
| `anima code models` | The model of the test was in the list. |

## 5b. The security review

A separate review of the change on 2027-01-01 read the driver, the runner, the installer and the hub part. It proved no High finding. It had one that could be High: a hook file named only `.json` went past the check. Copilot 1.0.129 does not run such a file (Section 4), and the check now counts it. Corrected too: the question for the version got the variables that a thread does not get; a file name of the repository could put words in the refusal; an answer to a change of the model did not have to confirm the mode; the filter took away settings that hold Copilot back. One finding is a decision of the operator: the MCP servers of a trusted folder (OD-THR171).

## 6. Not measured

- A real account: the login, the models of the plan, a limit that is used up, and an ended login.
- A folder with Git submodules; the hooks of a plug-in that the settings of a repository turn on (Anima treats such settings as hooks); hooks of an organisation; Linux; a different version.
- A hook file that comes between the check of Anima and the start of the program. The runner looks again after Copilot opened its session and before the first prompt; Copilot does not read a file that comes later.
