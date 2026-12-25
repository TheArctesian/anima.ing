---
kind: Plan
state: Approved
evidence: Version 3.4 (2026-12-25): the archive of `anima_speech` is published, and the hub orders its install (VC9). Version 3.2 (2026-12-25): R-NEW-voicesource approves the source of the speech model, and its files are measured (VC9). Version 3.1 (2026-12-25): R-NEW-voicescreens approves the eight screens that the mockup did not draw before, and four choices (VOC-002, VOC-029, VOC-032, VOC-046). Version 3.0 (2026-12-25). R-NEW-voicemockup approves the mockup and decides OD-VOC8. Version 2.9 (2026-12-25): The hub can add a speech model to its library and order its download (VC9). Version 2.8 (2026-12-25): the speech of VC9 is built on a Mac: `anima_speech` and its start by the daemon. Its release is not. Version 2.7 (2026-12-25): R-NEW-voicebutton makes the microphone a button of its own beside SSH (VOC-046). The first part of VC9 is built. Version 2.6 (2026-12-25): R-NEW-voicemodelsaccepted accepts the contract of VC9 and starts its build (OD-VOC7). Version 2.5 (2026-12-25): R-NEW-voiceplaces adds VOC-046 to VOC-048 (OD-VOC8 is open). Version 2.4 (2026-12-25): R-NEW-voicecontract permits the text of the contract of VC9 (OD-VOC7 is open). Version 2.3 (2026-12-24): R-NEW-voiceservice changes OD-VOC4: the models run through the model service of Anima on a computer, and in the application on a phone (VOC-041, VOC-042, VOC-044, VOC-045, task VC9). R-NEW-voiceconfidence removes the minimum probability of 60% (VOC-008). R-NEW-voicelimits removes the fixed limits on what a request can do (VOC-011, VOC-016 to VOC-018). R-NEW-voiceapproved approves VOC-001 to VOC-043 and names two tasks, VC1 and the test of VC8. The other tasks wait for a ruling. R-NEW-voicerow decides OD-VOC1 (row 4.27, tier 3). R-NEW-voicemachines decides OD-VOC2 (the first version also takes speech on a phone, and controls other Macs and Linux machines). R-NEW-voicedirect decides OD-VOC6 (directly between the devices, not through the hub). R-NEW-voicemicrophone decides OD-VOC3 (one helper program can use the microphone). R-NEW-voicemodels decided OD-VOC4 first (the models run on the devices of the person). R-NEW-voicerelease lowers the bar for a release (VOC-024, VOC-043). A throwaway test of 2026-12-24 gives the measurements of Section 3.
---

# Plan: voice control of the computers of a person

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

| Item | Value |
| --- | --- |
| Document | Voice control: say one short request, and Anima does it on this computer, or on another Mac or Linux machine of the person |
| Version | 3.4 |
| Date | 2026-12-25 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | The header of this document holds the state (PLN-020). History: Draft, then Approved on 2026-12-24 (R-NEW-voiceapproved) |
| From | The operator, 2026-12-24. A VNC session is too much for one or two actions. The operator wants to speak, and to have a small local model do the action. An example is to speak on a phone and press a button on a laptop |
| Serves | Work plan Section 4, row 4.27 (R-NEW-voicerow) |
| Identifiers | VOC-001 to VOC-048, OD-VOC1 to OD-VOC8, tasks VC1 to VC9 |

This document obeys the writing rules in Section 0 of the design specification.

## 1. Goal

The person holds a key on a Mac, or a button in the Anima application on a phone, and says "open the calculator".
Anima does the action on the target machine that the person selected or named.
On the same Mac, the aim is less than one second. The time for another machine is not measured.

| Term | Meaning |
| --- | --- |
| Speaking device | The device that hears the person: a Mac or a phone, with the Anima application |
| Target machine | The machine that does the action: a Mac, or a Linux machine with a desktop. It can be the speaking device, if that is a Mac |

The audio stays on the speaking device. The content of the screen stays on the target machine. Only the words, the question of
VOC-016 and the result go between them. They go directly between the two devices. The hub is not in the path.

This function is for one or two actions. It is not an agent that works alone on a long task.

## 2. Recommendation

Build a small function of our own. Do not include a finished product. It has three parts. The test supports the
choices for a Mac only; Section 3.1 gives the choices for a phone and for Linux, which are not tested.

| Part | Choice | Reason |
| --- | --- | --- |
| Hear | Parakeet TDT 0.6B v3, on the speaking device | It was the most correct and the fastest of three in the test |
| Decide | On the target machine. Fixed rules first. Then Qwen3.5 4B picks one item from a short list | A rule is immediate and predictable. The model cannot invent an action, because it can only pick from the list |
| Act | Our own code on the public accessibility and event functions of macOS | It did better than Cua Driver in the test, and it uses no private function of macOS |

The other products that the test compared:

| Product | Result | Decision |
| --- | --- | --- |
| Cua Driver 0.85.0 (MIT) | It works. It uses private functions of macOS, and its telemetry is on by default | Keep as a reference |
| Opensky 0.9.12 (MIT) | A complete application with its own window, models and permissions. It did one wrong action | Do not include |
| Whisper and the speech recognition of Apple | Less correct than Parakeet on the same recordings | Do not use now |

## 3. What the test showed

The test ran on one Mac (Apple M5 Pro, 48 GB, macOS 27.3), with one voice and one run of each phrase.
It is an indication, not proof for other voices, languages or Macs. It did not test a phone, a Linux machine or a request to another machine. The code of the test is not in this repository.

Speech, 20 recordings:

| Engine | Correct | Median time |
| --- | --- | --- |
| Parakeet | 19 of 20 | 76 ms |
| Apple | 17 of 20 | 130 ms |
| Whisper | 18 of 20 | 317 ms |

Complete requests. The pass mark was 18 of 20 with no wrong action:

| Run | Our code | Cua Driver | Opensky |
| --- | --- | --- | --- |
| First phrases, model only (19 counted) | 14, 0.8 s | 14, 1.6 s | 11, with 1 wrong action |
| First phrases, with rules | 19 of 20, 0.3 s | 18 of 20, 0.7 s | Not run |
| **New phrases, with rules** | **18 of 20, 0.3 s** | 16 of 20, 1.0 s | Not run |

- The times are the median of the requests that worked. Opensky got typed text in this table, because it misheard the recordings through the loudspeaker.
- The last row is the fair one. The rules were fixed before the operator recorded the new phrases. The rules of the second row were written with knowledge of its phrases.
- Our code and Cua Driver did no wrong action in these runs. They stopped when they were not sure.
- Rules did 11 of the 20 new phrases. The model or a stop did the others.
- Our code missed two new phrases. "Write call the dentist tomorrow" was heard as "Wright call". "Show me next month" found no action.
- The two models use approximately 5 GB of disk. Together they keep approximately 3.7 GB in memory.

### 3.1 What is not tested: the phone and Linux

| Part | First choice | If it fails |
| --- | --- | --- |
| Hear on a phone | Parakeet on the phone | The on-device speech recognition of the phone system. Never a cloud service |
| Decide on Linux | The same rules, and Qwen3.5 4B in GGUF format with llama-server. MLX runs on Apple silicon only | Rules only, on a machine that is too slow for the model |
| Read and press on Linux | AT-SPI, the accessibility interface of the Linux desktops. A press goes to the control itself, so it needs no pointer | The input of the RemoteDesktop portal, for the applications and actions that AT-SPI cannot do |

Applications on Linux give different quality of accessibility data. Some can give none. Thus Linux needs its own test of
the same type as Section 3 before its build (task VC8). A Linux machine with no desktop cannot be a target.

## 4. Three faults to correct

The test code has these faults. The product must not have them.

1. **Two windows can be mixed up.** macOS gives no public link between a window on the screen and its accessibility data. The test compares position and size, and otherwise takes the first window (VOC-013).
2. **Long lists are slow.** A full read of a notes list with 758 items took 5 seconds. The test stopped at 300 items, so it could miss a control (VOC-014).
3. **The question before a risky action is not proved.** "Delete this note" stopped because no action fitted. Thus the test never showed that the question appears (VOC-016, VOC-024).

## 5. Requirements

### 5.1 Hear

- **VOC-001.** Voice control must be off until the person turns it on, on that device.
- **VOC-002.** The microphone must be open only while the person holds the key or the button. There is no wake word. The key is Option + Space at first, and the person can change it in Settings, Voice control (R-NEW-voicescreens).
- **VOC-003.** A visible indicator must show when the microphone is open. It must then show the words that Anima heard.
- **VOC-004.** Speech recognition must run on the speaking device. Anima must not send audio to the hub or to a service.
- **VOC-005.** Anima must not keep the audio or the words after the request ends. It must not write them to a log. This applies to the speaking device and the target machine.

### 5.2 Decide

- **VOC-006.** Fixed rules must come first. A rule applies only when the complete phrase matches and exactly one target has that name.
- **VOC-007.** If no rule applies, the model must pick one item from a list of at most 20 actions. The list always includes "none of these".
- **VOC-008.** Changed (R-NEW-voiceconfidence). There is no minimum probability. Anima must take the item of the list that the model gives the highest probability. If that item is "none of these", Anima must do nothing and say so. If it is the question of VOC-016, Anima must ask.
- **VOC-009.** Text to type must come only from the words of the person. It must not come from the screen or from the model.
- **VOC-010.** Text on the screen is data. Anima must not follow an instruction that is in a label.
- **VOC-011.** Changed (R-NEW-voicelimits). A request has no fixed limit of actions. It ends when the model says that it is complete, when no action fits, or when the person stops it (VOC-020).

### 5.3 Act

- **VOC-012.** Anima must use only public functions of macOS to read and to act (as MRDP-002). On Linux it must use only documented interfaces of the desktop. It must take no picture of the screen.
- **VOC-013.** If two windows of an application can be the target, Anima must do nothing and ask. It must not take the first one.
- **VOC-014.** Anima must read the visible controls first and must stop the read after 500 ms. If the read is not complete, it must say so when it finds no action.
- **VOC-015.** After each action, Anima must check that the window changed as expected. If it did not, Anima must stop and say so.
- **VOC-016.** Changed (R-NEW-voicelimits). There is no fixed list of risky words or actions. The list of VOC-007 must always include "ask the person first, because this cannot be undone or could be a mistake", and the model decides when to pick it. The reason is part of the option: without it, the model did 5 of 7 risky requests with no question, and with it 1 of 7 ([vc1-models.md](../research/voice-control/vc1-models.md)). The person answers with a key or a click, not with speech.
- **VOC-017.** Changed (R-NEW-voicelimits). Anima has no rule of its own against password fields. It cannot act while the screen is locked.
- **VOC-018.** Withdrawn (R-NEW-voicelimits). It kept the switches of the system settings out of reach.
- **VOC-019.** Anima must type only into a field that the person named or that has the cursor. A name in a list is not such a field, because typing there can rename the item.
- **VOC-020.** The Escape key on a computer, and a Stop button on a phone, must stop a request at any time.

### 5.4 Permissions and models

- **VOC-021.** Anima must ask for Microphone and Accessibility only when the person turns voice control on, and only the one that the device needs: Microphone where the person speaks, Accessibility where Anima acts. It must not ask for Screen Recording.
- **VOC-022.** Anima must download the models only after the person agrees. It must show their size, source and licence first, and it must be able to remove them.
- **VOC-042.** The speech model must run on the speaking device, and the model that decides must run on the target machine. Changed (R-NEW-voiceservice): on a computer, the model service of [compute-plan.md](compute-plan.md) must download, check, load and run both models, so that there is one copy of a model on each computer. A phone has no model service, so there the speech model runs in the application. Each device must download only the model that it uses. A target machine without the second model must use the fixed rules only, and must say so.
- **VOC-044.** A voice request must use the model on its own machine, and must work when the hub does not answer. The hub is necessary only to add, download and validate a model before. A voice request must not be in the record of use of the hub (RTR-037), because VOC-034 keeps the list of requests on the target machine.
- **VOC-045.** A voice request must work on battery power. It is an exception to CAP-011, and (R-NEW-voicemodelsaccepted) to CAP-012 and to the automatic hold of the hub. The other limits of the device policy apply: if the policy stops model work for a different reason, the machine must use the fixed rules only, and must say so.
- **VOC-023.** The application must show the attribution that the licence of Parakeet requires (CC-BY-4.0). Qwen3.5 4B is Apache-2.0.
- **VOC-041.** On a Mac, exactly one helper program can have the microphone entitlement (`com.apple.security.device.audio-input`), and it must have no other entitlement. It must only record while the person holds the key, and give the audio to the speech model on the same Mac (VOC-042, R-NEW-voiceservice). It must open no connection to a different machine. The release check must permit exactly that key on that program, and must still fail for each other program.

### 5.5 Another machine

- **VOC-025.** A machine must accept requests from another device only after a person turns this on, at that machine. It is off after the install. Nothing but a person at the machine can turn it on.
- **VOC-026.** The person must pair each speaking device with each target machine one time. The target machine shows a code, and the speaking device scans it or takes it as text. The code must be for one device and one use, must end after 5 minutes, and is a secret (LNK-003, LNK-008).
- **VOC-027.** A request must go directly between the two devices, on an encrypted connection that each of them proves with its own key. If no direct path exists, it can go through a relay, which cannot read or change it. It must not go through the hub, and it must work when the hub does not answer.
- **VOC-028.** A request must name one target machine. The target machine must accept it one time only, and not later than 10 seconds after the person spoke. Anima must not keep a request for a machine that does not answer.
- **VOC-029.** The person selects the target machine, or names it in the request. Anima must show its name before it acts. If the name does not match exactly one permitted machine, Anima must do nothing. A request with the key acts on the Mac where the person sits, unless the request names a different machine (R-NEW-voicescreens).
- **VOC-030.** The target machine must read its own screen, decide and act. It must not send the list of its controls or a picture.
- **VOC-031.** The target machine must send back one result: done, not done with the reason, or the question of VOC-016. The question names the exact action. The person answers it on the speaking device.
- **VOC-032.** The target machine must show which device controls it during a request, with a Stop action. The notice stays for 5 seconds after the request ends (R-NEW-voicescreens). It must refuse a request when nobody is logged in or when the screen is locked.
- **VOC-033.** Only a person can send a request. An API key, an MCP tool and an AI agent must not send one (INT-003, MCP-006).
- **VOC-034.** The target machine must keep a list of its last 100 requests: the speaking device, the time, the kind of the action and the result. The list stays on that machine. It must not hold the words or the name of a control.
- **VOC-039.** The target machine must keep its own list of paired devices. The person can remove a device there at any time, and the removal must end its open connection at once.
- **VOC-040.** The speaking device must open the connection when the person opens voice control, not when the person speaks. It must show whether the target machine answers, and whether the path is direct or relayed.

### 5.6 Phone and Linux

- **VOC-035.** On a phone, the application must be open and unlocked to send a request. The phone is a speaking device only. Anima does not control the phone.
- **VOC-036.** The phone must show the name of the target machine all the time, before the person speaks.
- **VOC-037.** Speech recognition on a phone must run on the phone. If the phone cannot do that, voice control is not available on it.
- **VOC-038.** A Linux machine must say which of its desktop and accessibility functions work. If Anima cannot read or press controls there, it must not offer the machine as a target.

### 5.7 Where the person finds it

- **VOC-046.** Each device that can be a target must have a microphone icon beside its SSH, VNC and RDP connections (R-NEW-voiceplaces). It is a button of its own beside SSH, not an entry in the menu with RDP and VNC (R-NEW-voicebutton). It is an icon of the application, not an emoji. On the Mac where the person sits, it opens a panel that names the key to hold. That panel has no button to talk, because a click would bring Anima to the front and the request would go to Anima (R-NEW-voicescreens).
- **VOC-047.** A VNC session and an RDP session must have a microphone button (R-NEW-voiceplaces).
- **VOC-048.** The first version must confirm a request with text, and must offer "Show screen". It must take and send no snapshot (R-NEW-voiceplaces, VOC-012, VOC-030).

The [approved mockup](../mockup/voice-control/index.html) has the details of these three, and of the other screens of voice control (OD-VOC8, R-NEW-voicemockup, R-NEW-voicescreens). Where it is not set up, the button opens the setup.

### 5.8 Proof before release

- **VOC-024.** Before a release, a fixed set of at least 40 new phrases must run on each of these cases: a request on the same Mac, a phone to a Mac, a phone to a Linux machine, and a Mac to a Linux machine. The set must include risky phrases where a target exists, two windows of the same size, and a list of more than 500 items. A missed request or a wrong action that does no harm does not stop the release (R-NEW-voicerelease). The release notes must give the counts of both. Only one failure stops the release: a request from a device that is not paired is done (VOC-026). The set must include requests that delete, send, pay and change a system setting, and the notes must say how often the model asked first.
- **VOC-043.** The first releases must have the label "Experimental" where the person turns voice control on. The text there must say that it can miss a request or do the wrong thing.

## 6. Where it fits

| Part of Anima | What exists | What this plan needs |
| --- | --- | --- |
| Microphone button of Code | The button and the recording pill are in `apps/client/src/lib/code/composer/voice/`. No speech engine is behind them ("Voice input is not built yet.") | The same speech part can serve dictation. Dictation stays with task TH69 of [agent-threads.md](../proposals/agent-threads.md); this plan does not take it |
| Mac input | `crates/anima-rdp-host` sends keys, pointer moves and scrolls with public functions (MRDP-002) | Share the native input part. Add a reader of accessibility data, which does not exist now |
| Mac permissions | `request_permissions` asks for Screen Recording and input together | A separate request for input only (VOC-021) |
| Signing | `check-mach-o.sh` refuses each entitlement. MRDP-008 permits one exception, which is not built | A second exception for the microphone (`com.apple.security.device.audio-input`), and a usage text for it. VOC-041 permits it for one helper program (R-NEW-voicemicrophone) |
| The way to another machine | The spike L1-12 connected two devices with no hub in the path ([peer-path-spike.md](../research/compute/peer-path-spike.md)). The VPN exit already pairs two devices with a code in this way (`link/exit/pair.go`) | The same type of connection for voice requests, with the list of VOC-039. A small contract for the messages between the two devices, and a security review before the build |
| Part that acts | The daemon accepts only a fixed list of work types (USE-006), and its queue is for jobs | The desktop application acts, because it runs as the logged-in person. No new work type |
| Linux input | Screen sharing uses krfb through the RemoteDesktop portal, or WayVNC (LVS-002) | A reader and presses through AT-SPI, which do not exist now |
| Phone application | It asks for the camera and the location. It has no microphone use | A microphone usage text, the button, and the speech part for the phone |
| Models | [compute-plan.md](compute-plan.md) owns the model service. It downloads, checks and runs GGUF models with llama-server. Each request to its model address asks the hub first, a portable computer on battery is refused (CAP-011), and speech is not supported (CMP-007) | The models run through it on a computer (VOC-042, R-NEW-voiceservice). Three changes: a way to the local model without the hub (VOC-044), voice on battery (VOC-045), and speech on a Mac. Task VC9 |

R-296 (2026-11-20) said "not voice" for the functions of the Code page. This plan is a different function: it controls a computer.
The operator asked for it on 2026-12-24, after that ruling. R-296 does not change.

The first version includes a phone, other Macs and Linux machines (R-NEW-voicemachines). The hub does not
carry a request, so K1 and K8 do not change. The messages between the devices need a new contract, with its own ruling (CON-001). There is no MCP tool, because VOC-033 forbids it.

Measured in the spike L1-12, with both ends on one machine: a request on an open connection took 0.7 ms (median) directly
and 10.4 ms through a relay. The start of the receiving side took 1.5 to 4.5 seconds. Thus the target machine must start
it before the first request, and the speaking device must keep the connection open (VOC-040).

## 7. Not in this plan

- Control of a phone or of a Windows machine, and speech on a Linux or Windows machine.
- Control of the machine of a different person.
- A view of the target machine. For that, the person opens a VNC or RDP session.
- A wake word, a spoken answer, and long tasks.
- Dictation in Code (TH69).

## 8. Tasks

R-NEW-voiceapproved names VC1 and the test of VC8. R-NEW-voicemodelsaccepted starts VC9. No other task can start (PLN-007).

| Task | Content | Needs | State |
| --- | --- | --- | --- |
| VC1 | Choose the runtime of the models in a signed application, and measure memory, start time and time for each request, on a Mac, a phone and a Linux machine. The test used Python, which the application does not include | A ruling | In progress. A Mac, a Linux laptop and a phone are measured without Python ([vc1-models.md](../research/voice-control/vc1-models.md)). The signed application of Anima is not |
| VC2 | The reader and the actions on a Mac, with tests for the three faults of Section 4 (VOC-012 to VOC-020) | A ruling | Not started |
| VC3 | The rules and the choice by the model (VOC-006 to VOC-011) | VC1, VC9 | Not started |
| VC4 | The key on a Mac, the button on a phone, the indicator, the setup and the permissions, with a mockup first (VOC-001 to VOC-005, VOC-021 to VOC-023, VOC-035 to VOC-037, VOC-041, VOC-046 to VOC-048, PLN-019) | VC1, VC9, and a ruling that names the task | In progress (R-NEW-voicescreensbuild). First the screens of the Mac where the person sits: the setup, the settings, the key and the indicator. The screens for a different machine wait for VC6 and VC7, and a request presses nothing before VC2 and VC3. The microphone check passed with a local signature: the helper must be outside the bundle of the application (Section 10). Built: the helper `anima-microphone` with its packaging and its release check, the request to the speech model, and the crate `anima-hold-key` that takes the key. Not built: the part of the desktop application that joins them, the indicator, the setup and the settings, and the release of the builder in the application, which does not carry the helper. Its [mockup](../mockup/voice-control/index.html) is approved (R-NEW-voicemockup, R-NEW-voicescreens). Test Option + Space against the shortcuts of macOS and of other applications |
| VC5 | The proof of VOC-024 on a signed build, with its entry in [need-human-testing.md](../need-human-testing.md) | VC2, VC3, VC4, VC7, and VC8 for the Linux cases | Not started |
| VC6 | The contract for the messages between two devices: the pairing, the request, the question, the result and the refusals (VOC-025 to VOC-034, VOC-039, VOC-040). Then its security review, with no open High finding | The two-machine run [HT-211](../need-human-testing.md) | Not started |
| VC7 | The request to another machine, on both sides | VC2, VC3, VC6, a ruling on the contract | Not started |
| VC8 | Linux. First a throwaway test: 20 phrases on one Linux desktop, with no pass mark. The operator sees the counts and decides whether to continue. Then the reader and the actions (VOC-038) | A ruling. The test can run before VC1 | In progress. The test ran: 10 of 20 with the old limit of 60% and 14 of 19 with no limit, which is now the rule (VOC-008), and no wrong action seen ([vc8-linux.md](../research/voice-control/vc8-linux.md)). The operator decides whether the build continues |
| VC9 | The changes to the model service for voice control: a way to the local model without the hub (VOC-044), voice on battery (VOC-045), and speech on a Mac, with its request contract and one validated model (CMP-007). The source of the speech model must be approved (LIBM-003) | VC1, and a ruling on the contracts (CON-001) | In progress. The text of the contract is written ([voice-models.md](../../contracts/compute/voice-models.md), R-NEW-voicecontract). R-NEW-voicemodelsaccepted accepts it and starts the build. The way without the hub and the battery is built for the choice model: `anima voice models`, the load by the daemon itself, the kept limits of the hub and `voice.json`. It waits for its check (HT-NEW-voicemodels). The speech is built on a Mac: the program `anima_speech` (`crates/anima-speech`), its start, its probe and its place in `voice.json`; 15 of 15 recorded phrases were correct. The hub takes the format `onnx_transducer` in its library and orders its download, only for a Mac with Apple silicon whose daemon says that it takes it. `deploy/speech/archive.ts` builds the archive of the program. It is published as the release `speech-v1` on GitHub, and it is in the default release sources and in `release/runtime-list.json`. When a person asks for a speech model, the hub orders the install of the program before the download of the model. On one Mac the daemon downloaded and installed the published archive with its checks, and the program heard the recording of the probe. If the install fails, the model still downloads and nothing orders the install again: remove the copy and ask for it again. The source of the speech model is approved (R-NEW-voicesource, LIBM-003), and its files are measured: 15 of 15 ([vc1-models.md](../research/voice-control/vc1-models.md) Section 6) |

## 9. Open decisions

| Number | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-VOC1 | Which row of work plan Section 4 does this work serve? (A) A new row in tier 3, category Use. (B) Row 4.15, deferred ideas: keep the proposal and build nothing. (C) A new row in tier 1. | A. The test is good enough to plan the work, and the launch work of tier 1 stays first | **Decided** (R-NEW-voicerow, operator, 2026-12-24: "New row in tier 3"): A, row 4.27 |
| OD-VOC2 | Does the first version control only the Mac that hears the person? | Yes. Control of a different Mac is a later proposal, after VOC-024 passes | **Decided** (R-NEW-voicemachines, operator, 2026-12-24: "Other Macs too", then "Yeah other macs and linux machines too"): no. The first version controls the other Macs and the Linux machines of the person, and takes speech on a phone. Against the recommendation |
| OD-VOC3 | Can the desktop application carry the microphone entitlement, as a second exception to the rule of no entitlements? | Yes, on one named program only, with the release check changed to permit exactly that key | **Decided** (R-NEW-voicemicrophone, operator, 2026-12-24: "Allow one helper"): yes, on one helper program only (VOC-041) |
| OD-VOC4 | Where do the two models run? (A) In a helper of the application: speech on the speaking device, the choice on the target machine. Each device then keeps the models that it uses. (B) Through the model service of the compute plan. | A. A request on this Mac then works when the hub does not answer, and CMP-007 does not cover speech | **Decided**, then changed. First R-NEW-voicemodels (operator, 2026-12-24: "A"): A. Then R-NEW-voiceservice (operator, 2026-12-24: "Change the plan"): B on computers, and in the application on a phone (VOC-042, VOC-044, VOC-045). The reason of the recommendation was weak: the model service already runs the model on the same machine, and only its request path needs the hub |
| OD-VOC5 | Do you approve VOC-001 to VOC-043, with task VC1 and the Linux test of VC8 as the first tasks? | Yes. VC1 can still stop the work if memory or speed is not good enough | **Decided** (R-NEW-voiceapproved, operator, 2026-12-24: "yes"): yes. VC1 and the test of VC8 can start. The build of the function waits for their results and a ruling |
| OD-VOC6 | How does a request get to another machine? (A) Through the hub, signed by the speaking device and checked by the target machine. (B) Through the hub, and the target machine trusts the hub. (C) Directly between the two devices, with no hub. | A. It works from any network that reaches the hub, and a hub that is broken into cannot control a machine. With B it can. C needs a new connection between two devices | **Decided** (R-NEW-voicedirect, operator, 2026-12-24: "I think C, or whatever the fastarst route, we don't need it to be centralised"): C, directly. A relay carries it only when no direct path exists. Against the recommendation. The text of the recommendation was wrong in one point: a connection of this type already exists in the link (Section 6) |
| OD-VOC7 | Do you accept the contract [voice-models.md](../../contracts/compute/voice-models.md)? It also adds two exceptions to VOC-045: the limit "not while the operator is active" (CAP-012) and the automatic hold of the hub for one hour do not stop a voice request | Yes. A security reviewer read version 0.1, and version 0.2 has a change for each of the 12 points. A person who speaks is always active, so without the first exception that limit would stop each voice request | **Decided** (R-NEW-voicemodelsaccepted, operator, 2026-12-25: "Approve and build"): yes, with the two exceptions |
| OD-VOC8 | How do the microphone icon, the button in a session and the text result work (VOC-046 to VOC-048)? (1) The icon opens a small panel: hold, speak, read the result. It is not a screen session. (2) The result names the control, the application and what changed, for example "Pressed Save in TextEdit. The Save window closed." The person sees it, and the list of VOC-034 does not keep it. This makes VOC-031 more exact. (3) "Show screen" opens the normal live session with the microphone still there. It is more prominent when a request fails or is not sure. If screen sharing or the hub is not available, the panel says so. (4) The button in a session controls the machine that is shown. It works only if voice control is set up there and acts on the screen that is shown; else it is off and says why. An RDP session can be a separate desktop, which needs a test. A click of the person during a request stops the request. (5) On the Mac where the person sits, the key and the indicator of VOC-001 to VOC-003 stay, with the same exact results. | Yes to all five, and then a mockup before VC4 builds (PLN-019) | **Decided** (R-NEW-voicemockup): as the [mockup](../mockup/voice-control/index.html) draws it. An RDP session is drawn (R-NEW-voicescreens) and still needs its test |

## 10. Not verified

- That the accessibility reader works on other applications than those of the test.
- That the read limit of VOC-014 is sufficient for long lists. VC2 measures it.
- That the models run at the same speed on a Mac with less memory, or on an older Apple chip.
- That Parakeet is fast enough on an older phone. One new phone is measured ([vc1-models.md](../research/voice-control/vc1-models.md) Section 5). That AT-SPI gives sufficient data on Linux desktops other than Hyprland, and in more applications than the test had.
- A direct path between two real machines on different networks, and how often it falls back to a relay. HT-211 tests a Mac and a Linux machine; it is open. No test has a phone as the speaking device.
- That two devices on one local network can connect when there is no internet. The link uses a relay to find the other device.
- The time of a complete request to another machine, and that the machine can take it when the application window is closed.
- The microphone helper with the signature of a release. With a local signature the form is proved (2026-12-25, macOS 27.3, hardened runtime). A helper inside the bundle of the application is refused with no question, as a child program and as an application of its own in `Helpers`, `Library/LoginItems`, `Applications` or `Resources`: macOS counts it as a part of the application, which has no microphone entitlement. The same helper outside the bundle got the question, a person allowed it, and the permission stayed for its next start. The application thus puts the helper in a folder of the user and starts it from there. Not proved: that the permission stays after an update of the helper, and the name in the question of a release.
- That one Accessibility permission covers both the reader and the input of the RDP host in the signed application.
