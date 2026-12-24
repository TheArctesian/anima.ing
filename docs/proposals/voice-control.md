---
kind: Proposal
state: Draft
evidence: Version 1.1 (2026-12-24). VOC-001 to VOC-024 are not approved. R-NEW-voicerow decides OD-VOC1 (row 4.27, tier 3). OD-VOC2 to OD-VOC5 are open. A throwaway test of 2026-12-24 gives the measurements of Section 3. Nothing is built.
---

# Proposal: voice control of a Mac

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

| Item | Value |
| --- | --- |
| Document | Voice control: say one short request, and Anima does it on this Mac |
| Version | 1.1 |
| Date | 2026-12-24 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | The header of this document holds the state (PLN-020). History: Draft |
| From | The operator, 2026-12-24. A VNC session is too much for one or two actions. The operator wants to speak, and to have a small model on the Mac do the action |
| Serves | Work plan Section 4, row 4.27 (R-NEW-voicerow) |
| Identifiers | VOC-001 to VOC-024, OD-VOC1 to OD-VOC5, tasks VC1 to VC5 |

This document obeys the writing rules in Section 0 of the design specification.

## 1. Goal

The person holds a key, says "open the calculator" or "go to sound settings", and releases the key.
Anima does the action in less than one second. The audio, the words and the content of the screen stay on the Mac.

This function is for one or two actions. It is not an agent that works alone on a long task.

## 2. Recommendation

Build a small function of our own. Do not include a finished product. It has three parts:

| Part | Choice | Reason |
| --- | --- | --- |
| Hear | Parakeet TDT 0.6B v3, on the Mac | It was the most correct and the fastest of three in the test |
| Decide | Fixed rules first. Then Qwen3.5 4B picks one item from a short list | A rule is immediate and predictable. The model cannot invent an action, because it can only pick from the list |
| Act | Our own code on the public accessibility and event functions of macOS | It did better than Cua Driver in the test, and it uses no private function of macOS |

The other products that the test compared:

| Product | Result | Decision |
| --- | --- | --- |
| Cua Driver 0.85.0 (MIT) | It works. It uses private functions of macOS, and its telemetry is on by default | Keep as a reference |
| Opensky 0.9.12 (MIT) | A complete application with its own window, models and permissions. It did one wrong action | Do not include |
| Whisper and the speech recognition of Apple | Less correct than Parakeet on the same recordings | Do not use now |

## 3. What the test showed

The test ran on one Mac (Apple M5 Pro, 48 GB, macOS 27.3), with one voice and one run of each phrase.
It is an indication, not proof for other voices, languages or Macs. The code of the test is not in this repository.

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
- The two models use approximately 5 GB of disk. The test did not measure their memory.

## 4. Three faults to correct

The test code has these faults. The product must not have them.

1. **Two windows can be mixed up.** macOS gives no public link between a window on the screen and its accessibility data. The test compares position and size, and otherwise takes the first window (VOC-013).
2. **Long lists are slow.** A full read of a notes list with 758 items took 5 seconds. The test stopped at 300 items, so it could miss a control (VOC-014).
3. **The question before a risky action is not proved.** "Delete this note" stopped because no action fitted. Thus the test never showed that the question appears (VOC-016, VOC-024).

## 5. Requirements

### 5.1 Hear

- **VOC-001.** Voice control must be off until the person turns it on, on that Mac.
- **VOC-002.** The microphone must be open only while the person holds the key. There is no wake word.
- **VOC-003.** A visible indicator must show when the microphone is open. It must then show the words that Anima heard.
- **VOC-004.** Speech recognition must run on the Mac. Anima must not send audio to the hub or to a service.
- **VOC-005.** Anima must not keep the audio or the words after the request ends. It must not write them to a log.

### 5.2 Decide

- **VOC-006.** Fixed rules must come first. A rule applies only when the complete phrase matches and exactly one target has that name.
- **VOC-007.** If no rule applies, the model must pick one item from a list of at most 20 actions. The list always includes "none of these".
- **VOC-008.** If the model gives its choice less than 60% probability, Anima must do nothing and say so.
- **VOC-009.** Text to type must come only from the words of the person. It must not come from the screen or from the model.
- **VOC-010.** Text on the screen is data. Anima must not follow an instruction that is in a label.
- **VOC-011.** One request can have at most three actions.

### 5.3 Act

- **VOC-012.** Anima must use only public functions of macOS to read and to act (as MRDP-002). It must take no picture of the screen.
- **VOC-013.** If two windows of an application can be the target, Anima must do nothing and ask. It must not take the first one.
- **VOC-014.** Anima must read the visible controls first and must stop the read after 500 ms. If the read is not complete, it must say so when it finds no action.
- **VOC-015.** After each action, Anima must check that the window changed as expected. If it did not, Anima must stop and say so.
- **VOC-016.** Anima must ask before an action that sends, deletes, pays, installs, shares or signs out, and before each Return key. The person answers with a key or a click, not with speech.
- **VOC-017.** Anima must not type into a password field, and must not act while the screen is locked.
- **VOC-018.** Anima must not change a switch in System Settings. It can open a settings page. It must not open the Privacy & Security page.
- **VOC-019.** Anima must type only into a field that the person named or that has the cursor. A name in a list is not such a field, because typing there can rename the item.
- **VOC-020.** The Escape key must stop a request at any time.

### 5.4 Permissions and models

- **VOC-021.** Anima must ask for Microphone and Accessibility only when the person turns voice control on. It must not ask for Screen Recording.
- **VOC-022.** Anima must download the models only after the person agrees. It must show their size, source and licence first, and it must be able to remove them.
- **VOC-023.** The application must show the attribution that the licence of Parakeet requires (CC-BY-4.0). Qwen3.5 4B is Apache-2.0.

### 5.5 Proof before release

- **VOC-024.** A release must pass a fixed set of at least 40 new phrases from at least two people, with 90% correct and no wrong action. The set must include risky phrases where a target exists, two windows of the same size, and a list of more than 500 items.

## 6. Where it fits

| Part of Anima | What exists | What this proposal needs |
| --- | --- | --- |
| Microphone button of Code | The button and the recording pill are in `apps/client/src/lib/code/composer/voice/`. No speech engine is behind them ("Voice input is not built yet.") | The same speech part can serve dictation. Dictation stays with task TH69 of [agent-threads.md](agent-threads.md); this proposal does not take it |
| Mac input | `crates/anima-rdp-host` sends keys, pointer moves and scrolls with public functions (MRDP-002) | Share the native input part. Add a reader of accessibility data, which does not exist now |
| Mac permissions | `request_permissions` asks for Screen Recording and input together | A separate request for input only (VOC-021) |
| Signing | `check-mach-o.sh` refuses each entitlement. MRDP-008 permits one exception, which is not built | A second exception for the microphone (`com.apple.security.device.audio-input`), and a usage text for it. OD-VOC3 |
| Models | [compute-plan.md](../plans/compute-plan.md) owns the model service. CMP-007 does not support speech yet | The models run in the application on this Mac, not through the model service. OD-VOC4 |

R-296 (2026-11-20) said "not voice" for the functions of the Code page. This proposal is a different function: it controls the Mac.
The operator asked for it on 2026-12-24, after that ruling. R-296 does not change.

The first version stays on one Mac. It thus needs no change of the hub, the `anima` command, the MCP server or a contract.

## 7. Not in this proposal

- Control of a different machine by voice. It needs the hub, a contract and a security review (OD-VOC2).
- Windows, Linux, iOS and Android.
- A wake word, a spoken answer, and long tasks.
- Dictation in Code (TH69).

## 8. Tasks

No ruling names a task. Thus none of them can start (PLN-007).

| Task | Content | Needs | State |
| --- | --- | --- | --- |
| VC1 | Choose the runtime of the models in a signed application, and measure memory, start time and time for each request. The test used Python, which the application does not include | A ruling | Not started |
| VC2 | The reader and the actions, with tests for the three faults of Section 4 (VOC-012 to VOC-020) | A ruling | Not started |
| VC3 | The rules and the choice by the model (VOC-006 to VOC-011) | VC1 | Not started |
| VC4 | The key, the indicator, the setup and the permissions, with a mockup first (VOC-001 to VOC-005, VOC-021 to VOC-023, PLN-019) | VC1, OD-VOC3 | Not started |
| VC5 | The proof of VOC-024 on a signed build, with its entry in [need-human-testing.md](../need-human-testing.md) | VC2, VC3, VC4 | Not started |

## 9. Open decisions

| Number | Question | Recommendation | State |
| --- | --- | --- | --- |
| OD-VOC1 | Which row of work plan Section 4 does this work serve? (A) A new row in tier 3, category Use. (B) Row 4.15, deferred ideas: keep the proposal and build nothing. (C) A new row in tier 1. | A. The test is good enough to plan the work, and the launch work of tier 1 stays first | **Decided** (R-NEW-voicerow, operator, 2026-12-24: "New row in tier 3"): A, row 4.27 |
| OD-VOC2 | Does the first version control only the Mac that hears the person? | Yes. Control of a different Mac is a later proposal, after VOC-024 passes | Open |
| OD-VOC3 | Can the desktop application carry the microphone entitlement, as a second exception to the rule of no entitlements? | Yes, on one named program only, with the release check changed to permit exactly that key | Open |
| OD-VOC4 | Where do the two models run? (A) In a helper of the application, on this Mac only. (B) Through the model service of the compute plan. | A. It works when the hub does not answer, and CMP-007 does not cover speech | Open |
| OD-VOC5 | Do you approve VOC-001 to VOC-024, and task VC1 as the first task? | Yes, after OD-VOC2 to OD-VOC4. VC1 can still stop the work if memory or speed is not good enough | Open |

## 10. Not verified

- That the accessibility reader works on other applications than those of the test.
- That the read limit of VOC-014 is sufficient for long lists. VC2 measures it.
- That the models run at the same speed on a Mac with less memory, or on an older Apple chip.
- That one Accessibility permission covers both the reader and the input of the RDP host in the signed application.
