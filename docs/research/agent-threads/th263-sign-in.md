# Record: the sign-in of GitHub Copilot and OpenCode, measured without an account (task TH263, 2027-01-02)

| Field | Value |
|---|---|
| Document | TH263 record: how each program signs a person in, and what the vendors permit |
| Date | 2027-01-02 |
| Versions measured | `@github/copilot-darwin-arm64` 1.0.129 and `@opencode/cli-darwin-arm64` 2.7.0 from npm, macOS 27.3.0, arm64 |
| Kind | Record. It adds no requirement (PLN-010). THR-358 of [agent-threads.md](../../proposals/agent-threads.md) uses it. |

How to read this record. Each program ran with an empty home folder and a clean environment, in a sandbox that denied the home folder of the person, the keychain and each network address but this computer. No person signed in. For the end of a sign-in of OpenCode, a made server on this computer took the place of the vendor. A sign-in at GitHub, at OpenCode or with a real account was not measured.

## 1. GitHub Copilot

- `copilot login --web-flow` prints one address after about five seconds, then "Waiting for authorization...". It needs no terminal and no input. It gives no code.
- The address is `https://github.com/login/oauth/authorize` with the client `Ov23ctDVkRmgkPke0Mmm`, a state, a challenge (`S256`) and a return address on this computer, `http://127.0.0.1:<port>/callback`.
- It opens the browser by itself, with the program that `BROWSER` names, else with `open`.
- A refusal at GitHub ends it with the status 1 and the words "The user has denied". An answer with a wrong state changes nothing: it waits on. A signal ends it.
- It has no command that says who is signed in. `session/new` over ACP gives the error `-32000` when nobody is.
- Not measured: a company server of GitHub, which a person names with `COPILOT_GH_HOST`. Its address is not the one above, so Anima refuses it.

## 2. OpenCode

- `opencode serve --hostname 127.0.0.1 --port 0` prints its address. It takes a password from `OPENCODE_SERVER_PASSWORD`, and it refuses a call without it. It knows its providers about one second after the start.
- `POST /api/integration/<provider>/connect/oauth` starts a sign-in and gives an address, a line "Enter code: …" and an ID. `GET` with this ID says `pending`, `complete`, `failed` or `expired`. `DELETE` ends it. A refusal is `failed` with a message that ends in `access_denied`.
- The provider `opencode` gives an address that holds the code already. The server of the vendor chooses this address, and the program joins it to `https://opencode.ai/console/` (read in the program, not measured). Anima takes only the host `opencode.ai`. The provider `github-copilot` gives `https://github.com/login/device`, and the person types the code there.
- `POST /api/integration/<provider>/connect/key` with `{"key": …}` answers 204 for `anthropic`, `google` and `openrouter`. With made keys: the key was only in the database of OpenCode, and not in its log. A second key of one provider stays beside the first. OpenCode takes an empty key and checks no key, so the runner refuses a text that cannot be a key. Anthropic and Google have no sign-in in a browser in OpenCode.
- OpenCode writes the login itself. **`GET /api/credential` gives each login in clear text**, so Anima never makes that call.

## 3. What the vendors say, read on 2027-01-02

| Sign-in | What the source says | Result |
|---|---|---|
| GitHub Copilot in Copilot | The program is that of the vendor ([record of TH261](th261-github-copilot.md)) | Used |
| OpenCode account in OpenCode | The account of the vendor of the program | Used |
| GitHub Copilot in OpenCode | The [changelog of GitHub of 2026-01-16](https://blog.github.com/changelog/2026-01-16-github-copilot-now-supports-opencode/) says that a paid Copilot plan (Pro, Pro+, Business, Enterprise) signs in to OpenCode, with no more licence | Used (R-NEW-agentsignin) |
| ChatGPT in OpenCode | The help pages of OpenAI permit the use of a plan in open-source and locally hosted applications. The terms of Sign in with ChatGPT (effective 2026-11-04, Section 3.1) limit it to the connected application on the computer of the person. No page speaks of an application that starts OpenCode | Not built. BOT-078 does not permit it, and the operator left it out (R-NEW-agentsignin) |
| A key in OpenCode | The key is under the rules of its provider, which bills each request | Used for Anthropic, Google Gemini and OpenRouter (R-NEW-agentsignin) |

## 4. The security review, 2027-01-02

A separate agent read the branch and did not run it. It found no High, three Medium and six Low. Each is corrected, and the tests are named `th263_…`.

| Finding | What could happen | Correction |
|---|---|---|
| M1 | Two presses of "Send the prompt again" sent the prompt two times | The second press is refused. The old thread loses its prompt when the new one has it |
| M2 | "Cancelled" stood there, and OpenCode had the key or the login | The state is "checking" before the key goes. A cancel acts only before that. The app and the command show the state that came back |
| M3 | A version of OpenCode that ignores the password of its server would give each login to other users of the computer | Before anything else, one call without the password must get 401 (version 2.7.0 gives it, measured). Else the sign-in fails |
| L1 | A page of Copilot that the build does not know left the sign-in open for 10 minutes | It fails at once, and the program ends |
| L2 | The key stayed in memory while the runner asked for the models | It goes after the call that saves it |
| L3 | The new thread did not use the copy of the program that the person had named, and lost the agent that started it | It uses that copy. A thread that an agent started is refused |
| L4 | The files of the prompt went with the old thread | They move to the new thread first |
| L5 | After a hard end of the daemon the server of OpenCode ran on | Its input closes with the daemon, and then each of its processes ends |
| L6 | Each host below `opencode.ai` was taken | Only `opencode.ai` |

The same agent then read the corrections and found six smaller faults in them, which are corrected too: a start that the holder lost kept the prompt from going again (Medium); a shell with `TMOUT` ended the sign-in early (Medium); the watch of the daemon ended too early at a cancel; each address in the output of Copilot ended its sign-in, not only that of a sign-in page; the old row could stay with its button; and a second Ctrl-C did nothing in the command.

What stays: the vendor can finish in the half second before the runner looks again. A cancel in that time says "cancelled", and the program has the sign-in. The memory of a program that freed the key is not wiped in each place either (the line of the socket, the body of the call, the field of the web view). A person can see the log of their own OpenCode; version 2.7.0 writes no key to it, and other versions were not measured.
