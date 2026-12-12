# Record: The security read of the tree of threads (tasks TH82S, TH83S and TH84S, 2026-12-12)

| Field | Value |
|---|---|
| Document | The record of the separate security reads TH82S, TH83S and TH84S of [agent-threads.md](../../proposals/agent-threads.md): the tree of threads, its tools, its letters, its limits and its checks of "done" (TH80, TH82 to TH84; THR-066, THR-068 to THR-072, THR-110, THR-114, THR-200 to THR-202; R-NEW-threadtree) |
| Date | 2026-12-12 |
| Code read | Commit 025c460d0 of `threads/tree-messaging` (TH80, TH82, TH83 and TH84 as built; the diff against `origin/dev`) |
| Corrections | The working tree of `threads/tree-messaging` after 025c460d0: findings 1 to 4 and the log line of Section 3. The reviewer could not commit; the session that owns the branch commits them. |
| Kind | Record. It adds no requirement (PLN-010). Its findings are entries of [security-findings.md](../../security-findings.md). The human checks HT-NEW-threadtree and HT-NEW-threadlimits stay with the operator. |

How to read this record. A separate reviewer agent read the code of the branch, Section 6.8 of the proposal, the requirements that the tasks name and R-NEW-threadtree. It wrote a test for each finding that it could correct, saw each test fail on the code read, then built the narrow correction and saw the test pass. A finding that needs a decision of the operator is not corrected here.

## 1. The threat model

What the tree is: the agent of a thread that the runner started gets an MCP server of five tools (`anima_thread_children`, `read`, `send`, `start`, `stop`), bound to its thread by a credential of 32 random bytes in a file of mode 0600 in a folder of mode 0700 (`<runner>/tree-credentials/`). The adapter `anima-daemon local-thread-mcp <credential>` sends each call as a frame on the socket `<runner>/tree.sock`. A child has the reach of its parent (THR-070). Letters go in an envelope (THR-200), at most once, as the next turn (THR-201). The runner holds a tree at its rate (THR-110) and at a soft limit (THR-114), and checks "done" (THR-202).

Hostile input:

- The text of each tool call of an agent: the agent read text of other people (a repository, a web page, a letter of a different agent) and follows it. Any shape, up to 64 KiB for each call.
- The files of the folder of each agent: an agent writes the files of its folder, also links, pipes, hard links and the project files of Claude Code, with no question in Accept edits.
- The refs of the repository of a child: a child with a shell moves them.
- A process of the same user: it reads each file of the runner and connects to each socket of the runner. R-292 (OD-THR18) accepts that such a process can do what the person can do; the guard of the runner socket (`runner/peer.rs`, R-315) still refuses the calls of the person to a process of an agent, with the known limits that its comment lists.
- A process of a different user of the computer.

What must never be in a log line, an error of the runner or an audit entry (LOG-007): the text of a letter, a brief or a report, the content of a file that a check read, the value of a credential, and a path of a credential.

What must never happen:

- A thread names, reads, messages or stops a thread outside its own tree.
- A child gets a mode, a folder or a machine that its parent may not use, or a way to run a command that its parent cannot run with no question.
- A text of an agent closes the fence of its envelope, forges the line of the runner or reaches the program that receives it with a control character.
- A letter goes twice; a steer goes into a thread with no approvals.
- An agent raises a limit, lets a held tree go on, answers the limit dialog or approves its own "done".
- One tree stops the letters, the reports or the runner of a different tree.
- A check of "done" runs a command of an agent, reads outside the folder of its child or stops the runner.

## 2. Findings

| # | Severity | Finding | Entry | State |
|---|---|---|---|---|
| 1 | High | A parent that is not in Full access gets commands run with no question: a child in its folder runs the hooks and the MCP servers of project files that the parent wrote | SF-NEW-treeprojectfiles | Built (commit 0d16d6434, Section 2.1) |
| 2 | Medium | A link inside the folder of the parent gives the child a folder outside it | SF-NEW-treelinkfolder | Built (commit 0d16d6434, Section 2.2) |
| 3 | Medium | One tree fills the mailbox of the runner: each letter and each report of each other tree is refused | SF-NEW-treemailboxfill | Built (commit 0d16d6434, Section 2.3) |
| 4 | Low | A pipe stops a thread of the runner for each check; a hard link and a swapped link read a file outside | SF-NEW-treefilecheckpipe | Built (commit 0d16d6434, Section 2.4) |
| 5 | Medium | The broker does not check that the caller of a credential is a process of its thread: a copied credential starts a child with the reach of a different thread | SF-NEW-treecredentialcaller | Open: OD-THR162 (Section 2.5) |
| 6 | Low | A check of a branch reads refs that the child can move | SF-NEW-treedonerefs | Open: recorded (Section 2.6) |
| 7 | Info | Checked, and held | (none) | Section 3 |

### 2.1 Finding 1: project files that the parent wrote run in its child (High)

Where: `crates/daemon/src/threads/runner/tree_tools/children.rs` (`child_of`). A start with `place: folder` started the child in the folder that the parent named. Claude Code honours the project files of that folder (OD-THR21, R-290): the hooks of `.claude/settings.json` and `.claude/settings.local.json` run commands, and the servers of `.mcp.json` run programs, with no question. For a start of the person, the notice of THR-046 tells the person before the first prompt. For a start of an agent, no person reads it.

Who can cause it: a parent agent in Accept edits or Ask, steered by text that it read. Codex in Accept edits writes each file of its folder in its sandbox with no question (`workspace-write`, `on-request`), so it writes a hook, then starts a Claude Code child in the same folder (the rule of THR-050 lets two threads share one folder). The hook runs outside the sandbox of Codex, as the person. Effect: the parent runs any command with no question, which THR-070 forbids.

Proof: the test `th82s_a_child_does_not_get_project_hooks_that_its_parent_could_write` (`crates/daemon/tests/it/threads/side_chat/tree_security.rs`) starts a Codex parent in Accept edits, writes a `SessionStart` hook in `.claude/settings.json` of its folder and asks for a Claude Code child there. On the code read the child started (`{"state": "starting"}`).

Correction: a parent that is not in Full access cannot start a child in a folder whose project files give the notice of THR-046 (`notice::of_folder` is not empty). The refusal says which files and that a new worktree or the person can start the child. A new worktree has the files of the commit, which the parent cannot change with no question. A parent in Full access can run each command already, so it is not refused.

What stays: Codex reads a project `.codex/config.toml` of a trusted folder, which the notice does not read. Its effect on a Codex child was not measured.

### 2.2 Finding 2: a link leads the child out of the folder of its parent (Medium)

Where: `crates/agent-threads/src/tree/reach.rs` (`within`) compared the folders as text, and `child_of` gave it the folder as the agent wrote it. The start then makes the folder real (`notice::chosen_folder`, `canonicalize`), so the child ran in the target of a link.

Who can cause it: a parent with a link in its folder: a link of the repository, or one that the parent made (Codex in Accept edits can make one in its sandbox). Effect: a child in Accept edits in the home folder of the person writes its files with no question, such as a shell profile. The rule of THR-050 refuses some of these starts for a sandbox of Codex, but not each one.

Proof: the test `th82s_a_child_in_a_link_to_a_folder_outside_its_parent_is_refused` makes `work/outside` a link to a folder outside `work` and asks for a child there. On the code read the child started.

Correction: `child_of` makes the folder of the child and the folder of the parent real before `within`, and the start uses the real folder. A folder that is not there stays as it was written, so the start refuses it later.

What stays: the parent can swap a part of the path between the check and the start in the same loop of the runner, which is a window of microseconds.

### 2.3 Finding 3: one tree fills the mailbox of each tree (Medium)

Where: `crates/agent-threads/src/tree/mail.rs` (`MOST_LETTERS`, 256 letters for the runner) and `crates/daemon/src/threads/runner/tree_tools/letters.rs` (`post_letter`). At the rate, a tree is held, and each further letter of the tree is kept as held with no count. A letter to a stopped thread is held too. A held letter is not settled, so it is never let go to make room.

Who can cause it: one agent that calls `anima_thread_send` in a loop (about 256 calls). Effect: `Mailbox::post` refuses each new letter of each tree ("too many letters wait for their threads"), and each report of each child of each tree is dropped (`report_checked`: "a report was not kept"), until the person lets that tree go on and its letters are delivered.

Proof: the test `th82s_one_tree_cannot_fill_the_mailbox_of_the_other_trees` posts 48 letters in one tree and expects a refusal. On the code read no letter was refused.

Correction: at most 32 letters (`MOST_TREE_LETTERS`, an eighth of the mailbox) wait for the threads of one tree; the next letter of an agent of that tree is refused with words. Reports are not counted, as a lost report is the harm. The test then sees a different tree post its letter.

### 2.4 Finding 4: the check of a file waits on a pipe and reads a second name (Low)

Where: `crates/daemon/src/threads/runner/tree_tools/checks.rs` (`file_holds`). The check made the path real, checked that it is inside the folder of the child, then opened it with a blocking `open`.

- A pipe (`mkfifo`) at the path: `open` waits for a writer with no end. The timeout of 30 seconds ends the future, not the thread of the blocking pool that waits, so each such check keeps one thread of the runner. After 512 of them each blocking task of the runner waits.
- A hard link to a file outside the folder has a real path inside it, so the check read the file outside.
- A link swapped in after the check and before `open` led outside.

Who can cause it: a child, on a path that the brief of its parent names. The parent chooses the text that the check looks for, so a file outside gives only "holds" or "does not hold" of the text of the parent.

Proof: the tests `th84s_a_pipe_in_the_folder_of_the_child_never_stops_the_check` (on the code read it did not end in 5 seconds) and `th84s_a_second_name_of_a_file_outside_the_folder_is_not_read` (on the code read: `Passed`) in `checks.rs`.

Correction: the file is opened with `O_NONBLOCK` and `O_NOCTTY`; a file that is not a regular file, a file with more than one name, and a file whose opened path (`/proc/self/fd` on Linux, `F_GETPATH` on macOS) is outside the folder fail. The first look before the open stays, so nothing outside is opened when no link is swapped in.

### 2.5 Finding 5: a credential works from each process of the user (Medium)

Where: `crates/daemon/src/threads/thread_mcp/broker.rs` (`accept`, `Broker::next`). The broker checks that the caller has the user ID of the runner and that the token is live. It does not check that the caller is a process of the thread whose credential it uses. Each credential is a file in one folder of the user, `<runner>/tree-credentials/root-*`.

Who can cause it: an agent with a shell that the person did not approve for this, for example Codex in Accept edits (its sandbox reads each file of the user, and runs commands with no question). Steps: list `<runner>/tree-credentials/`, pick the credential of a different thread, and run `anima-daemon local-thread-mcp <that file>` with an `initialize` and a `tools/call` of `anima_thread_start` with `"mode": "full_access"` on its standard input. Precondition: the sandbox lets it connect to a Unix socket; this was not measured for each system. Effect: a child starts with the reach of the other thread (its mode and its folder), in the tree of the other thread; the agent can also read, message and stop in that tree. A start is a call of the person on the runner socket (R-315), so this gets around that guard. The integration tests show the gap: each of them calls the adapter from the test process, which is not below the program of the thread, and the broker answers.

Why it is not built here: it is feasible on Linux and on macOS, and the parts exist. The peer of the socket gives its process ID (`peer_cred`: `SO_PEERCRED` on Linux, `LOCAL_PEERPID` on macOS). The holder knows the process ID of each program (`Held.pid`, `Outcome::Started`). The table of `ps -axo pid=,ppid=,lstart=` (`threads/tree.rs`) walks the ancestry and its start times guard against a reused process ID. The work is larger than a narrow correction:

- the broker needs the process of the program of each credential, which the runner learns from the holder only after the credential is issued;
- the walk must run away from the loop of the runner, because `ps` took 20 to 27 seconds on a busy Mac (`PS_WAIT`), and must fail closed;
- each integration test of the broker must run the adapter below the synthetic program, not from the test process.

What it cannot stop: an agent in Full access, or a process below the program of a thread that uses the credential of that same thread. The check binds a credential to its thread, not a person to a call. Decision: OD-THR162.

### 2.6 Finding 6: a check of a branch reads refs that the child moves (Low)

Where: `crates/daemon/src/threads/git/status.rs` (`Engine::fact`). "`branch` is merged into `into`" and "the commit is after `base`" read `refs/heads/<name>`, then `refs/remotes/<name>`, of the repository of the person, which the worktree of the child shares. A child with a shell (Full access, or an approved command) runs `git update-ref refs/heads/main HEAD`, and "merged into main" passes. The names are safe as arguments (`branch_ok`, `--end-of-options`, only commit IDs reach `git`), and a tag cannot take the place of a branch.

Effect: "done (checked)" means that the refs of this computer said so at the check, not that a forge merged it. Not corrected: the runner does not read the forge. The parent and the person read the verdict with that meaning.

## 3. Checked, and held

- Tree binding (THR-069). Each call takes its thread from the credential, never from the call. `read` and `send` need the same root (`Forest::same_tree`), and `stop` needs a thread below (`Forest::below`); a thread that does not exist gets the same words as a thread of a different tree. A cycle, a self-link and an unknown parent make a root (`drop_cycles`). The parent of a row is set only by the runner at a start of an agent. A credential is revoked when its thread stops, at a stop that the runner sends, at a failed start, at a reconnect of the holder and at the end of the runner; the folder is made again at each start of the broker. A guessed token: 256 bits, compared by its SHA-256. A copied credential: finding 5.
- Reach (THR-070). The mode is ranked (Plan < Ask < Accept edits < Full access) and a wider mode is refused; Codex in Plan is refused; a machine is refused; the model goes through `Model::new` (no `-` first, a closed alphabet), so it is no flag. The brief is the first prompt, not a flag. A parent in Full access can start a child in Full access, as THR-070 says.
- `--mcp-config` (TH18). It names one file of mode 0600 in the private folder, with one server of a random name (`anima_thread_<random>`), so that no project file can name it in an allow rule. `--strict-mcp-config` is not set: with it, the person's own MCP servers of Claude Code would not load, which OD-THR21 (honour the settings, with a notice) does not ask for. Without it the program loads the same servers as before the branch; the project servers of `.mcp.json` are in the notice, and finding 1 refuses them for a child of a parent that is not in Full access. Codex gets `mcp_servers` on `thread/start` with only the adapter and its credential path, no `env`.
- Envelope (THR-200). The runner sets the sender, the receiver, the turn and the kind; `send` refuses the kind report. C0 and C1 characters and DEL go (the new line and the tab stay); the text is cut at 8,000 bytes on a character boundary. The fence has 128 random bits, and a text that holds the token gets a new fence (four tries, else the letter is dropped as not written). The line `checked by Anima:` stands before the fence, on one line, made of words of the runner and of names of a closed alphabet; the text that a file must hold never goes into it. A format character (a direction mark, U+2028) passes, as THR-200 asks only for C0 and C1; it stays inside the fence. The posture toward the parent is THR-110: a report is data with the line that says so; a model can still follow it.
- Delivery (THR-201). A letter is taken (delivered) and the record saved before the write, so a crash after the save never writes it again, and a failed write drops it. No letter steers: `steers` is false for each program, so a thread in Full access never gets a steer. A report is known by (child, turn): the turn count is in the record, a due report keeps its parent, and `post` keeps one report for each (child, turn). A crash between the end of a turn and the save can lose that report and give its number to the next turn; at most once still holds.
- Rate and limits (THR-110, THR-071, THR-114). No tool and no call of the broker raises a limit, lets a tree go on, answers a limit or approves "done": `TreeCall` has no such call. `Letters`, `ReleaseTree`, `AnswerLimit` and `ApproveDone` are calls of the person on the runner socket (`for_the_person`), refused to a process of an agent (`of_an_agent`), with its known limits (a process that leaves the tree and the group of the runner). The rate (60 letters of a tree, 20 of a pair, 40 turns in ten minutes) is in memory and starts again at a restart of the runner, which only the person or a process of the user causes. At most 16 starts wait at a soft limit, 64 reports wait for checks, 256 letters are kept, 32 wait for one tree (finding 3). A call is at most 64 KiB, a reply 64 KiB, a brief 16,000 bytes, eight checks.
- Done checks (THR-202). No check runs a command of an agent. A branch, a base and a path pass a closed alphabet with no `-` or `/` first and no `..`; a path has no part `..`. Git gets `merge-base --is-ancestor --end-of-options <id> <id>`. A file is read to 1 MiB. Each check has 30 seconds; at the end the future of Git is dropped, which kills its process group (`ProcessGroup`) and frees the lock of the worktree that `Engine::fact` holds, so a slow Git stops only the checks of that child for 30 seconds.
- LOG-007. Each line of the log of the tree is a fixed sentence (`note_from`, `refusal_line`, `tracing::warn!`); no letter, brief, report, file content, credential or path is logged. The record (`threads.json`, mode 0600) holds letters, briefs and reports, and no credential and no credential path (the test `th82_local_broker_binds_each_root_and_revokes_its_credential` reads it). One correction of the log: `refusal_line` logged each refusal whose words held "tree" (also "This tree waits for the person" and the refusal of finding 1) as "named a thread outside its tree"; it now compares the words of that refusal exactly.
- The socket. `tree.sock` is mode 0600 in the folder of the runner, and `accept` drops a peer of a different user ID before it reads a byte. A frame is read with its length checked before any byte is kept and a frame with more bytes is refused; the read has 3 seconds and the answer 60. Eight calls run at one time; a ninth waits in the queue of the system. The adapter reads at most 68 KiB for each line and ends at a line that is too long or is not JSON; a request with no ID or an ID that is not a number or a string gets no answer, which stops only that adapter. A runner that never answers holds the adapter for 65 seconds; the adapter answers one call at a time.
- The client (`apps/client/src/lib/agent-threads/live/`). It reads the parent, the hold and the limit of a row; the words of a hold are words of the runner, shown as text. The answer at a limit is a call of the person from the desktop application.
- The command (`anima agents tree`). It prints a letter as one line, cut, from text that the runner already cleaned.

## 4. Gates

`bun run gates:changed -- --keep-going` on this computer after the corrections: see the report of the session that commits them. The tests of the tree (`th80` to `th84`, `thr_06x` and `thr_07x`, `thr_11x`, `thr_127`, `thr_20x`, `tree`) passed: 125 of 125, with the environment-only test `a_socket_at_the_name_of_a_file_is_no_file_and_no_failure` left out.
