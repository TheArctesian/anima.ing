# The models of voice control: how a computer keeps them loaded, and how the voice program uses them

Status: **accepted** (R-951, operator, 2026-12-25: "Approve and build"). Version 0.2, 2026-12-25.
R-944 permitted task VC9 of [voice-control-plan.md](../../docs/plans/voice-control-plan.md) to write it.
Code may be built from this text. Change it only through a programme ruling (CON-001). A separate security reviewer read
version 0.1 (AGT-004) and found 12 points, two of them High. Version 0.2 has a change for each. Nobody read version 0.2 again.

Requirements: VOC-004, VOC-005, VOC-007, VOC-008, VOC-022, VOC-041, VOC-042, VOC-044, VOC-045 of the voice plan;
CMP-006, CMP-007, CAP-010 to CAP-012 of [compute-plan.md](../../docs/plans/compute-plan.md); MET-020 and LOG-007 of the
design specification.

This file holds no secret, no token, no key and no example value of a secret.

## 0. The short form

1. A person turns voice models on **at the machine**. The daemon keeps that choice in a file of its own.
2. While it is on, the daemon loads the models by itself and keeps them loaded, also after a restart, also when the hub
   does not answer, and also on battery.
3. The daemon writes the address of each voice model to a private file. The voice program reads the file and sends its
   request directly to the model on the same computer. The hub and the model address (port 7342) are not in the path.
4. Speech is a new runtime, `anima_speech`, with one request: audio in, text out.

What stays as it is: the model address, its model key, its record of use, and each request of Chat and of an agent.

## 1. Terms

- **Voice program**: the part of Anima that hears or acts for voice control. It runs as the user of the daemon.
- **Speech copy**, **choice copy**: the copy (K11 Section 1) that hears, and the copy that picks an action.
- **K11**: [model-work.md](model-work.md). **Model address contract**: [model-request.md](model-request.md).

## 2. The switch at the machine

The file `voice-models` in the daemon folder, mode 0600, written as the work switch is (USE-004, SF-007):

```json
{ "version": 1, "on": true, "speech": null,
  "choice": { "copy": "<copy uuid>",
    "files": [ { "name": "<name>.gguf", "sizeBytes": 2740937888, "sha256": "<64 hexadecimal digits>" } ] } }
```

- `files` is the exact content that the person agreed to (VOC-022). `on` writes it from the files on the disk. The daemon
  compares it with the files before each load and each probe. A difference gives `stopped` with `copy_changed`, until a person
  runs `on` again. Without this, the hub could delete a copy and pull other files with the same identifier, and
  thus select the model that clicks and types.

- `speech` or `choice` is `null` when this machine does not do that job (VOC-042). With `on` true, one of them must be set.
- No file means off. A file that does not read, or that has an unknown member, means off, and the log says why.
- The commands are `anima voice models on [--speech <copy>] [--choice <copy>]`, `anima voice models off` and
  `anima voice models show`. The desktop application uses the same functions.
- The hub has no function that reads or writes this file. `show` gives the state of Section 5.
- There is no MCP tool for `on` and `off`, because only a person turns voice control on (VOC-001, VOC-033).
  The desktop application runs the daemon program with `--application`, after a click of the person.
  `on` refuses without an interactive terminal or the desktop application, and in a thread of an agent. That is a guard, not a
  boundary (VM-P3).
- `on` needs copies that are on this machine. It does not download: the pull is the one of K11, after the consent of
  VOC-022.

## 3. When the daemon keeps the models loaded

The daemon reads the switch at its start and each 15 seconds. It loads a voice copy when all of these are true:

- the voice switch is on, and the work switch of the machine is on (CMP-002);
- the policy of Section 4 permits it;
- the files are those of the switch (Section 2), and the checks of K11 Sections 2.2, 2.3 and 5 for a load pass;
- the runtime is installed. The daemon downloads nothing for this: the hub orders that before (VOC-044). A pull of an `onnx_transducer` model puts a `runtime_install` of `anima_speech` in the queue first, and only a machine that says that it takes that format gets it.

**Where it runs.**

- The speech copy has a server of its own. The choice copy goes on the managed router, whose server identifier is the
  device identifier, with `contextTokens` 4096. The daemon starts that router itself, only from an installed release. If Chat
  uses the same copy with the same settings, there is one copy in memory for both.
- A voice copy runs **only on `llama_server` or `anima_speech` of this machine**. It is never split with a peer (C3-POOL),
  because the peer can learn from the words. It is never on a private worker. If the copy runs in such a way when voice models
  go on, the daemon unloads it and loads it here before it publishes it.
- The router loads a voice copy with its prompt cache in memory off (VOC-005).
- With the `sandbox` setting on (K11 Section 10.1), the managed router does not start today. The choice is then `stopped` with
  `isolation`, until the router can run in the sandbox. The daemon never turns the sandbox off for voice.

**How long it stays.**

- It is held as a pinned copy (K11 Section 11.1): idle time does not unload it, and a different load can take its memory
  only by step 3 of "Room for a load". It then returns by the rules of a pin, with the policy of Section 4 in place of
  the permission of the hub. A `model_keep` of the hub does not end this pin while voice models are on.
- The first load after a start of the daemon does not wait for the hub. This changes "it loads nothing by itself" of K11
  Section 11.1 and MW-P5, for voice copies only.
- When a condition above ends, the daemon publishes `stopped` at once, lets a request that runs end in at most 60 seconds (CAP-013), and
  then unloads the copy. When the voice switch goes off, it does the same, and the choice copy gets its own `keep` again.
- After `load_crash`, `probe_failed` or `copy_changed` there is no new load by itself until the person runs `on` again or the runtime
  changes. After a different failure, the next try waits for the interval of a pin, or until a person asks for the model
  (R-NEW-socketread): the desktop application runs `anima-daemon voice-models again --application` when the person holds the
  talk key and the reason is `load_failed` or `memory_busy`. The daemon sees it in at most 15 seconds and tries once. It changes
  no other condition of this section, unloads nothing that the next try would not, and `again` has the guard of `on` (Section 2).
- An order of the hub to unload, stop or delete a voice copy is obeyed (`stopped_by_hub`). The daemon keeps that state in its state folder,
  also after a restart, until a person runs `on` again or the hub orders a load of the copy.

**The check of a copy.** A voice copy must be validated on this runtime version and backend, with these file hashes
(CMP-006). The daemon keeps that result in its state folder. If it has none, for example after an update of the runtime,
it runs the fixed probe itself (Section 7) before it publishes the copy. It needs no hub for that.

**What the hub sees.** The runtime report says that a voice copy is loaded, and its memory. It gives `ready` in place of `active`, and it
leaves out the time of the last use, the requests in progress and the speed. Else the hub could see when a person speaks (VOC-034).

## 4. Battery, and the policy when the hub does not answer

The hub holds the device policy. The daemon must know it when the hub is away, so `POST /work/v1/model-permit` gets a
second version. The daemon sends `{ "version": 2 }`, and the hub answers with status 200:

```json
{ "version": 2, "permitted": true, "memoryShare": 100,
  "quietHours": { "start": "22:00", "end": "07:00", "zone": "Europe/Paris" } }
```

- `permitted` is false when the operator set the device off in the hub (`off_in_hub`) or when the device is in maintenance
  (`maintenance`). The member `reason` then has that word. `memoryShare` is 1 to 100. `quietHours` is `null` when there are none.
- The daemon asks at its start and then each 5 minutes, only while voice models are on. It applies the quiet hours itself, by its own clock.
- **When the hub does not answer**, the last answer stays in force with no end date (VOC-044). The daemon keeps it in its state folder, with
  the origin of the hub and the device identifier.
- **When the hub answers that the token is refused**, or the enrolment ends, or the origin or the device changes, the daemon
  deletes the answer. Only silence keeps it.
- A machine with no kept answer loads no voice model (`policy_unknown`). A hub that does not know version 2 answers 204,
  which is no answer. Version 1 does not change.

| Limit | For a voice model |
| --- | --- |
| Mains power only (CAP-011) | **Ignored** (VOC-045) |
| Not while the operator is active (CAP-012) | **Ignored**. A person who speaks is always active, so this limit would stop each voice request. This is an addition to VOC-045 (R-951) |
| Automatic hold of the hub for one hour, after failed work | **Ignored**. It protects the queue of the hub, and voice does not use it. This is also an addition to VOC-045 |
| Work switch, device off in the hub, maintenance, quiet hours, memory share | Apply. The machine then uses the fixed rules only and says why |

The exceptions are for the load, the pin, the probe and the voice requests of a voice copy. On battery, the hub still refuses
each other request for the same copy.

## 5. The file that the voice program reads

The daemon writes `voice.json` in the folder `model-address/` (Section 6 of the model address contract), with the same
owner, modes, atomic write and size limit as `servers.json`. It writes it after each change, and with no servers at its
start and its stop. A voice copy that is `ready` or `active`:

```json
{
  "version": 1,
  "device": "<uuid>",
  "written": "2026-12-25T10:00:00Z",
  "speech": { "state": "ready", "reason": null,
    "server": { "copy": "<uuid>", "runtime": "anima_speech", "port": 41004, "key": "<server key, base64>",
      "tree": { "processes": [ { "pid": 0, "started": "<time>" } ] } } },
  "choice": { "state": "stopped", "reason": "quiet_hours", "server": null }
}
```

- `state` is `off` (the voice switch is off, or this machine does not do that job), `loading`, `ready` or `stopped`. `server` is set only for `ready`. `tree` is as in `servers.json`.
- `reason` is set only for `stopped`: `switch_off` (the work switch), `off_in_hub`, `maintenance`, `quiet_hours`, `policy_unknown`,
  `stopped_by_hub`, `memory_busy`, `memory_share`, `copy_missing`, `copy_changed`, `runtime_missing`, `isolation`, `probe_failed` or
  `load_failed`.
- **Why a file of its own.** The reader of `servers.json` refuses the whole file when it finds a runtime that it does not
  know. The speech server in that file would stop Chat on each computer with an older `anima`. It is thus only in
  `voice.json`. The choice copy is in both files.

## 6. The path of a voice request

1. The voice program opens `voice.json` with the checks of Section 6 of the model address contract (owner, mode, no link,
   size, port range, key length, no unknown member). `runtime` must be `anima_speech` for speech and `llama_server` for the choice.
2. If the state is not `ready`, it sends nothing. On the target machine it uses the fixed rules only, and says why
   (VOC-042). On the speaking device it says why it cannot hear.
3. It connects to `127.0.0.1:<port>` and checks that the listener belongs to `tree`, before it writes a byte (Section 8,
   "The owner of a listener", of the model address contract). If the check fails, it closes the connection.
4. It sends the request of Section 6.1 or 6.2 with `Authorization: Bearer <server key>`.
5. A stop by the person (VOC-020) closes the connection. The server then stops its work.

The voice program and the daemon send nothing to the hub about a request: no text, no count and no record of use (VOC-044, RTR-037,
Section 3). The voice program never
writes the audio, the text, the list, the answer or the key to a log or a file (VOC-005, LOG-007).

### 6.1 Speech: audio in, text out

`POST /anima/v1/speech`, with `Content-Type: application/octet-stream`. The body is the samples only, with no file header:
16-bit signed little-endian integers, one channel, 16,000 for each second.

| Answer | Meaning |
| --- | --- |
| 200 `{ "text": "Open notes." }` | The words. An empty text means that it heard no words |
| 400 `audio_invalid` | No samples, or an odd number of bytes |
| 401 `key_wrong` | The key is missing or wrong |
| 413 `too_large` | More than 32 MiB, approximately 17 minutes. It is the body limit of the model address, not a limit on speech |
| 500 `speech_failed` | The model failed |

- An error has the form `{ "error": { "code": "..." } }`. It holds no words.
- The server does one request at a time, and the next one waits.
- The text is as the model gives it, with its capitals and punctuation. The rules of VOC-006 must ignore the punctuation at
  the end: one device heard "Go back." and another "Go back?".
- The first version sends the recording after the person lets the key go. It gives no words during the speech.

### 6.2 Choice: a list in, one letter out

`POST /v1/chat/completions` of `llama_server`. The voice program sets exactly these members:

```json
{ "model": "<choice copy>", "messages": [ { "role": "user", "content": "<the request and the lettered list>" } ],
  "temperature": 0, "max_tokens": 1, "stream": false, "cache_prompt": false,
  "chat_template_kwargs": { "enable_thinking": false }, "grammar": "root ::= [A-T]" }
```

- The list has 2 to 20 lines in all (VOC-007), each with one letter from `A`. The last letter of `grammar` is the last letter of the list.
  The grammar makes each other answer impossible, so the answer is the most probable item (VOC-008).
- The answer is `choices[0].message.content`: one letter of the list. Any other answer is a failure, and nothing is done.
- The list always has "none of these" and the question of VOC-016. A label of the screen is data (VOC-010).
- **No words stay (VOC-005).** Directly after the last choice of a request, also after a stop, the voice program sends one fixed text with no words of the
  person to the same copy. The server keeps only its last request in memory, so this text replaces the words.

## 7. The new runtime `anima_speech`

| Part | Rule |
| --- | --- |
| Program | A small server of Anima around the sherpa-onnx library. sherpa-onnx has no server with this request and a key. Anima builds it, and the signed daemon release has its entry with its SHA-256 in the default release sources (K11 Section 6) |
| Archive | `deploy/speech/archive.ts` builds it on a Mac with Apple silicon: the program, the two libraries of sherpa-onnx 2.0.4 with a pinned SHA-256, and the licence of each part. It also writes the entries for the default release sources (K11 Section 6) and for the signed list (K11 Section 9.1). It publishes nothing |
| Words | It writes no audio and no words to its output, a log or a file. It clears both from its memory after the answer |
| Where | macOS on Apple silicon, backend `cpu`. A Linux machine does not hear in the first version |
| Start | One copy for each server. It listens on `127.0.0.1` only. It gets its key in the environment, never in an argument. The isolation, the tree, the loopback check and the supervision of K11 Section 9 apply |
| Format | `onnx_transducer`: exactly `encoder.int8.onnx`, `decoder.int8.onnx`, `joiner.int8.onnx` and `tokens.txt`. Each other file is refused (`file_type`). Before a load, the daemon or the program refuses an ONNX file that names an external data file or an operator outside the built-in ones, and a `tokens.txt` larger than 4 MiB (`file_rejected`) |
| Capability | `transcription`, the word that LIBM-008 has already for speech recognition (VM-P7). The model is not in `/v1/models`, and a chat request to it gets `endpoint_unsupported` |
| Validation | Only the daemon does it, before it publishes the copy (Section 3). The hub refuses to order a validation of a speech copy, whose state in the hub stays `downloaded`. The probe `speech_short`: a short recording in the daemon program with fixed words. It is correct when the words agree, without capitals and punctuation. It must be a synthetic voice or a recording made for this use, never one of a person who tested |
| Attribution | The library shows the licence of Parakeet, CC-BY-4.0 (VOC-023) |

**The source of the model.** The repository `csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8` of Hugging Face has the
four files (approximately 672 MB). The operator approved it as the source of the speech model (R-957). Its organisation is not in the
trusted list, so each person confirms it when they add the model (LIBM-003). Its
`encoder.int8.onnx` is not the file of the first test: the author replaced it on 2026-12-24. The other three files are the same. VC9
repeated the measurement with revision `1b9656b62082e659d631466eedad15e7fa75b2e0`, and the result is the same
([vc1-models.md](../../docs/research/voice-control/vc1-models.md) Section 6). The author changes files in place, so a download must
always name the revision and the SHA-256 of each file.

## 8. Changes to other contracts that the ruling permits

- **K11.** The server key is also in `voice.json` (Section 2.1). The file kinds that a runtime can read (Section 9). The report of a voice copy (Section 8).
  Version 2 of `model-permit`, and its kept answer in place of the grant of 60 seconds, for voice copies only ("Automatic selection").
  The runtime `anima_speech`, the format `onnx_transducer` and the probe `speech_short` (Sections 1, 2 and 2.2); the
  loads that the daemon starts by itself (Section 11.1, MW-P5); the file `voice.json` (Section 10). A hub sends the new words only to
  a daemon that says that it knows them: the claim member `modelFormats` (K11 Section 3). A daemon names `onnx_transducer` only on
  macOS with Apple silicon.
- **The model address contract.** The server key can also go to the voice program of the same user, for a voice copy (Sections 3, 6
  and 13 there). Its listener does not change.
- **K1.** The new values of the lists of runtimes, formats and capabilities of the library.
- **CAP-011, CAP-012 and VOC-045.** The table of Section 4.

## 9. What was tested, and what was not

Tested on one Mac on 2026-12-25 with llama.cpp b13683 and Qwen3.5 4B (Q4_K_M):

- The request of Section 6.2, with a server key: 14 of 15 correct, with the same wrong choice as the earlier test. A request with no key got 401.
- It was as fast as the request form of the earlier test, when both ran in turn. The Mac was busy, so
  [vc1-models.md](../../docs/research/voice-control/vc1-models.md) keeps the better time.
- The load by the daemon itself, with no hub, after its processes ended and started again: ready in 3.9 seconds, 5 of 5 correct answers to one simple
  request, approximately 60 ms each after the first (420 ms). A request with no key got 401. This was not a restart of the computer.

Tested on one Mac on 2026-12-25 with `anima_speech`, sherpa-onnx 2.0.4 and the model files of the earlier test:

- 15 of 15 recorded phrases had the correct words, two times. The median was 52 ms for each on a quiet Mac, and 79 to 93 ms while
  the Mac built other programs. The program used 1.2 GB. The daemon keeps two times the size of the files for it.
- The load by the daemon itself, with its probe: ready in 6.2 seconds. After a restart of the daemon with no hub: 1.7 seconds. This was not a
  restart of the computer.
- The program listened on `127.0.0.1` only, wrote nothing to its output, and refused a request with a wrong key.

Not tested. VC9 must prove each of these:

- That the llama.cpp version of the daemon (`b13146`) runs this model and this request. If it does not, the pinned version must change.
- The speech model of the repository of Section 7. The tests ran with the encoder of the earlier test, which is a different file.
- A download of `anima_speech` by the daemon. The program is built and tested, but no release has its archive, so the default release
  sources have no entry for it.
- The first load after a restart of the computer with no hub, and a voice request on battery.
- That the fixed text of Section 6.2 removes the words from the memory of `llama_server`.
- A list of 20 lines with long labels.

## 10. Open points of this text

| Point | Question | Proposal |
| --- | --- | --- |
| VM-P1 | The two models keep approximately 4.2 GB in memory while voice models are on | Keep them loaded, so that the first request is fast. A load when voice control opens saves the memory and costs approximately 0.5 to 2.5 seconds. It can be a later setting |
| VM-P2 | A daemon of a system installation runs as a different user, so the voice program cannot read the file (MR-P1) | Not in the first version. `anima voice models on` refuses there and says why |
| VM-P3 | A program of the same user can read `voice.json` and change the switch. A thread of an agent is such a program, and the hub can start one where threads are on | The same limit as MR-P5 and SF-365. The checks protect against other users, web pages and a wrong listener, not against a program of the same user |
| VM-P4 | The router does one request at a time for each copy (`--parallel 1`). A long answer of Chat from the same copy thus holds a voice request until it ends | The voice program shows that the model is busy, and the person can stop the request. VC9 measures two parallel slots for a voice copy, and their memory. A different model for Chat has no such wait |
| VM-P5 | Section 3 says that the report leaves out the time of the last use. A hub of today refuses a report without `usedSecondsAgo` | The daemon always reports 0 for a voice copy. The value never changes, so it tells the hub nothing about when a person speaks. The operator confirms the words of Section 3 |
| VM-P6 | The hub can order the download of a speech model, but not of the program: no release of Anima holds `anima_speech` | The last part of VC9. Until then a person can place the program by hand for a test |
| VM-P7 | Section 7 of version 0.2 had a new capability `speech_recognition`. The library has `transcription` for the same thing, and it gives that tag to each speech recognition model of Hugging Face | Use `transcription`, and add no second word. It is built so |
