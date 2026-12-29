# Research: Factory AI and HumanLayer, and what Anima.ing can take

Progress: a record (PLN-010). It adds no requirement. The owner of each result is in Section 4.

| Item | Value |
| --- | --- |
| Date | 2026-12-28 |
| Asked by | The operator, 2026-12-28: look at Factory Workstreams, look at all the work of Factory, miss nothing, then write plans |
| Compared with | Anima.ing on `origin/dev` at `f5de52fd16`; the plans were written on `3c31545c93` |
| Method | Read only. No program of a vendor was started. A number of a vendor is a claim of that vendor |

## 1. What was read

| Source | Read | Not read |
| --- | --- | --- |
| The site of Factory: product, news, changelog, benchmark pages | 254 pages as text | Two white papers behind a form, one press article (403), images, careers, legal pages, about 4,681 generated wiki pages |
| The documentation of Factory | 157 pages | The source pages in Japanese |
| Video and talks | The Workstreams video and two talks, by their captions and pictures | |
| The 24 public repositories of Factory | The behaviour of review, CI, approval, handoff and verification, with their tests | Of 228 test files of `droid-action`, 58 were read as text, 4 in part and 142 by name; 24 are helpers. Renderer modules, most benchmark tasks and most adapters for other forges were not read. Two repositories are empty |
| HumanLayer (Factory bought it, 2026-11-04): daemon, API, client, plugins, skills | By behaviour, not each file. The client has 1,591 files, and less than 10 percent were opened | Most screens, 144 migrations by body, `linear-cli` |

"Factory has no X" is therefore a result of a search, and not a proof.

## 2. Licences

| Repository and commit | Licence | Use |
| --- | --- | --- |
| `Factory-AI/migrate-post-quantum@167a601`, `skills@21a74de` | MIT | Port with the notice |
| `Factory-AI/droid-sdk-python@e68f6c5`, `droid-sdk-typescript@96711bf`, `legacy-bench@12fa7cf` | Apache-2.0 | Port with the notice |
| `Factory-AI/vfs@4852148` | MIT in the manifest, no licence file | Ideas only until the file exists |
| `Factory-AI/droid-action@15d0788`, `factory-plugins@6be7ba1`, `factory@712696a` | None | Ideas only. Copy no text and no code |
| `humanlayer/humanlayer@4537129` | Apache-2.0 with a NOTICE. The package `effect-proper-lockfile` has an MIT notice that the NOTICE does not name | Port with the notice. Examine the folder of each port for its own notice |
| `humanlayer/fold@4bd8c58`, `agentlayer@6f853b3`, `skills@4d69d20` | MIT | Port with the notice |
| `humanlayer/12-factor-agents@d20c728` | Code Apache-2.0, text CC BY-SA 4.0 | Ideas only |
| `Factory-AI/pb-gdal-fable@fd67f6a` | The mixed licence list of GDAL | Ideas only |
| `humanlayer/advanced-context-engineering-for-coding-agents@da16ab7` | None | Ideas only |

## 3. What the products do

**Workstreams** is a standing goal with one lead agent, more agents under it, a shared folder, and automations that wake the lead. A person sets a level: at level 1 the lead
stops at the specification, the pull request and the merge; at level 4 it also merges. The owner raises the level by hand. The signal is the share of merged changes that needed no
revert and no later fix. The state of a task and the stop for an approval are instructions to the model, and the product does not enforce them.

What the vendors changed after use:

- Factory dropped a graph of tasks as too rigid. In one case the work grew from 60 to more than 200 functions, because a hard review after each milestone added more.
- Factory reports that the agent believed that it succeeded in 97 percent of the failures of one benchmark, and that work mostly in series was better than wide parallel work.
- Factory compared one agent with a system of separate roles, in which one role first wrote a standard that a computer can run. The median went from 56.7 to 89.3, from 45.1 to 75.4 and from 48.6 to 66.2 for three models. It is one run for each of 24
  selected tasks. The time went from 8.5 to 96 hours for the first model. It did not measure a separate checker alone.
- HumanLayer stopped its practice "read the specification and not the code" after about the third incident. One of the founders then wrote the patterns again by hand for two weeks.

Faults that this record found in their code or documents, so that Anima.ing does not copy them:

- Factory drops an update of a pull request when the computer of the person is off.
- The retry limit of the Factory CI action is only text in a prompt, and protected files are examined after the push.
- HumanLayer ends the sessions of a machine after 120 seconds of silence, so a break in the network stops good work.
- In one adapter of the Factory review action, a result that could not be read still ended as a success.

## 4. The comparison

"Have" means built, or owned by a requirement that exists. "Take" means a draft requirement in the named owner.

| Mechanism | Result | Owner |
| --- | --- | --- |
| Agents on own computers, trees of agents, worktrees, handoff, side chats | Have | agent-threads.md THR-066 to THR-103 |
| Schedules, GitHub events, bots on any device | Have | agent-threads.md Sections 4.22 and 4.24 |
| A record of how each run ended; a pause after failures; missed runs; a try before the first run; a pace | Take. The hub keeps today only that a run started | agent-threads.md Section 4.26 |
| CI results go back to the agent, with a limit and no lost update | THR-099 is approved and not built. Take the details | agent-threads.md Section 4.27 |
| A repeated call, a tool that is open, a child that was interrupted, a report with evidence | Take | agent-threads.md Section 4.28 |
| "Since your last review", comments on a document that stay on their text | Take | agent-threads.md Section 4.29 |
| A review by a second agent | Take | agent-threads.md Section 4.30 |
| A separate checker, evidence that becomes old, hidden checks | Take | goals-with-proof.md Section 3.5 |
| A finish line that a computer can run, written before the work | Take. It is the best supported result of this study | goals-with-proof.md GOA-004 to GOA-006, GOA-029 |
| A repeated correction becomes a rule | Take, as a proposal to the person | layered-instructions.md AIN-023 to AIN-025 |
| A standing goal with a lead, a board, decisions and levels | Take, changed | workstreams.md |
| A merge with no person | Skip. A merge needs the login or browser token of a person (D-23, R-100), and no MCP tool merges | workstreams.md OD-WKS1 |
| A model that decides on which machine work runs | Skip (R-753, USE-003) | jobs.md |
| Shared memory of agents | Not now (R-766) | agent-memory.md OD-MEM1 |
| A lead that starts work that the person did not accept | Skip. The hub cannot know if the idea came from the text of a stranger | workstreams.md OD-WKS3 |
| A shared folder of a workstream | Not in the first version | workstreams.md OD-WKS5 |
| Pooled accounts, a cloud that holds the work, a graph of tasks | Skip | |
| The template that corrects known faults in packages (CVE) | Skip. The watch is owned; the correction has no plan | cve-watch-and-network-awareness.md |
| A score of how ready a repository is, a wiki that writes itself | Skip. Small value for one person | |
| Slack, Linear, Jira and a general webhook as a trigger | Out of scope | agent-threads.md Section 4.22.3 |
| A router that selects a model, a cheaper model at a limit | Parked | bots.md BOT-047 to BOT-057 |
| A sandbox for commands | Skip. Full access is decided (OD-THR134); THR-213 owns a ceiling | agent-threads.md |
| Rules for permissions with examples that are tested | Skip. No owner was found by search | |
| Many persons, profiles, single sign-on, reports for a company | Skip (R-111) | |
| Rented computers and environments | Owned | cloud-machines.md |
| Sessions from a terminal with control from both sides, a trailer in a commit, details of the client | Later | [deferred.md](../../deferred.md) area 3 |

## 5. Failure classes to test

The release notes of Factory and the tests of HumanLayer give these classes. Section 6.18 of agent-threads.md and Section 6 of workstreams.md name the classes that their tasks must test.

| Class | Example |
| --- | --- |
| Message | A message is lost, comes two times, or goes to a different thread |
| Run | One trigger starts two runs, or a retry makes a second thread |
| Question | A question comes again after its answer, or an answer goes to a turn that ended |
| Restart | An old state shows as active, or an old process writes over a new one |
| Compaction | The agent forgets which files it changed |
| Process | A child of a command stays, or holds the output open after the end |
| Permission | A resumed child gets tools that it did not have |
| Sleep | Each machine shows as off after the computer wakes |
| Neighbour | One refused request stops the other requests |
| False alarm | A tool that waits for a build shows as a loop |
