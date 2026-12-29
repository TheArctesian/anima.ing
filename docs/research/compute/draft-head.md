# Draft head of a GGUF model on Metal

[C3-MTP](../../plans/compute-plan.md) uses the draft head (multi-token prediction) that some models keep in their own
GGUF file. These checks ran on December 24, 2026, on an M5 Pro with 48 GB, with the pinned llama.cpp b13146 build.
The model was Swift-Qwen4-35B-A3B Q4_K_M (`qwen4exp`, one head layer). The model with no head was Qwen3-4B Q4_K_M.

## What the router does

These runs used router mode and a preset file, with a context of 16,384 tokens for the large model.

| Case | Result |
| --- | --- |
| `spec-type = draft-mtp`, the model has a head | The copy loads and drafts. `/metrics` has the two counters that the daemon reads. |
| `spec-type = draft-mtp`, the model has no head | The load fails with exit code 1. The daemon must read the header first. |
| No `spec-type` | Both models load. llama.cpp ignores the head. |

With temperature zero, three of four answers had the same text with and without the draft. The fourth had its first
difference at character 1,224 of 1,257. The cause of that difference was not examined.

## Memory

The draft context added a cache of 40 MiB, compute buffers of 137 MiB and 7 MiB of recurrent state. The daemon reserves
the size of the files and a quarter more, so the reservation has no new term.

## Speed

The draft was faster in two of three comparisons. The size of the gain is not established: other work used the machine in
all of them. Compare again on an idle machine before a claim of a number.

| Run | With the draft | With no draft |
| --- | --- | --- |
| One server for each mode, no router, median of 3 | 46.5 tokens/s | 30.8 tokens/s |
| Router, one mode after the other, median of 4 | 14.6 tokens/s | 17.1 tokens/s |
| Router, loads in the order on, off, off, on, median of 18 | 38.9 tokens/s (18.2 to 55.0) | 30.1 tokens/s (17.0 to 37.1) |

In the second comparison the load average was above 40 on 18 cores, and swap was in use. A control in the same conditions sent equal requests in pairs, with the draft on in both. The two speeds of a pair
differed by as much as 20%, so that comparison cannot show a gain or a loss. In the third
comparison the load average was 22 to 42.

The count of accepted tokens does not depend on the load of the machine. For three prompts of 128 tokens, the model
accepted 86 of 120, 77 of 150 and 89 of 114 drafted tokens.

Two copies of the large model on this machine at one time ended with a Metal out-of-memory error.

## Not checked

CUDA, Vulkan, CPU, split loads, a copy with a projector and more than one request at a time. The daemon does not draft
for the first five.
