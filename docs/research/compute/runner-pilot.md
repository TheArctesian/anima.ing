# Additional local runners on one CUDA device

[C3-RUNNERS](../../plans/compute-plan.md) is a research pilot for the Qwen3.6 35B A3B family.
The commands read trusted local inputs. They do not install a runtime, replace a model,
change the compute policy or send traffic through the user's model address.
The production baseline stays in place. See [the automatic planner](model-pool.md).

Uses RustingStrata by Vasyl Trefilov. The [upstream license](https://github.com/RustingStudio/RustingStrata/blob/v1.8.5/LICENSE.md)
and attribution apply to the upstream worker. No worker binary is in this repository.
Review the terms of each runtime, dependency and model before distribution.

## Prepare the machine

Use Linux x86-64 with one Ampere or Ada NVIDIA card, a driver for the chosen CUDA build,
`nvidia-smi`, cgroup v2, a user systemd session, Bun and an idle machine. Use a private
folder on local storage for inputs and reports. Use normal files. Do not use links to
model caches. Do not copy files into a running installation. The example variables
below name absolute paths in the private folder. Use the artifact that matches the
requested runner. A benchmark of another quantization does not establish answer quality
or speed for an installed copy.

- For both GGUF engines, set `GGUF` to `Qwen3.6-35B-A3B-UD-Q4_K_XL.gguf` from
  [Unsloth revision 5bc3e238](https://huggingface.co/unsloth/Qwen3.6-35B-A3B-MTP-GGUF/tree/5bc3e238d916f48a861bac2f8a1990a0e9b7e98d).
  This single file includes the MTP head. The check covers all 22,853,663,008 bytes.
- Set `RUSTING` to the executable `rustingstrata-linux-x86_64` from
  [RustingStudio v1.8.5](https://github.com/RustingStudio/RustingStrata/releases/tag/v1.8.5).
  Set `NVRTC` to `nvidia/cuda_nvrtc/lib/libnvrtc.so.12` from
  `nvidia-cuda-nvrtc-cu12==12.8.93`. Keep the matching `libnvrtc-builtins.so.12.8` beside it.
  The pilot checks the digest of each file. Two speculative tokens are the default here.
- Set `LLAMA` to the executable `llama-server` in a verified
  [llama.cpp b13146](https://github.com/ggml-org/llama.cpp/releases/tag/b13146) CUDA 12.8
  bundle. To reproduce the Anima bundle, unpack both Linux x64 CUDA archives in separate
  folders. Copy the files in `llama-b13146` into an empty directory with `cp -L`.
  Copy `libcudart.so.12`, `libcublas.so.12` and `libcublasLt.so.12` from the cudart archive
  into that directory. The pilot checks the combined digest from the Anima release catalog.
- For [NInfer-all 2026-12-16.3](https://github.com/iamwavecut/ninfer-all/releases/tag/2026-12-16.3),
  use the unmodified Linux CUDA 12.9 sm60 through sm89 bundle at 7c4ef41.
  Set `NINFER` to its `ninfer-serve`. Set `NINFER_MODEL` to a directory with
  `artifact-manifest.json` and `qwen3_6_35b_a3b.ninfer` from
  [neroued revision f52a5a99](https://huggingface.co/neroued/Qwen3.6-35B-A3B-NInfer/tree/f52a5a9984e29879c4af39b096325f93a1aff8d3).
  The host option caps the expert cache at 7,168 MiB. Omit it for device mode.
- For [ExLlamaV3 1.7.4](https://github.com/turboderp-org/exllamav3/releases/tag/v1.7.4),
  set `EXL_PYTHON` to the `bin/python` of a trusted virtual environment created with
  `/usr/bin/python3.12 -m venv`. Use the upstream CPython 3.12 Linux x64 wheel for
  CUDA 12.8 and Torch 2.10.0, `torch==2.10.0+cu128` and `tokenizers==0.22.2`.
  The adapter checks the ExLlamaV3 package and native extension. Other dependencies
  are part of the trusted environment. Set `EXL_MODEL` to all checkpoint and tokenizer
  files at [yeasah revision d63c90b9](https://huggingface.co/yeasah/Qwen3.6-35B-A3B-exl3/tree/d63c90b9cf3c3d6a2eac7d61781a6082a0bfdc66).
  This small adapter supports one text message. It rejects tool calls.

## Run a trial

Run one command at a time from the repository root. Choose the same limits for each
comparison. These examples use a 48 GiB host ceiling and a 21,100 MiB device budget.
Change them for the machine. The scope limits host memory including charged file cache,
with swap disabled for this worker. GPU memory is sampled for the processes of the
scope. This is a stop condition, not a hard GPU quota. Short peaks can escape sampling.
The pilot reserves at least 1,024 MiB of free GPU memory at admission. It stops above
the device budget or below 512 MiB free. Check headroom before a run.

```sh
run=quality/src/bench/runners/run.ts
bun "$run" --engine llama.cpp --executable "$LLAMA" --model "$GGUF" --gpu-mib 21100 --out local.json
bun "$run" --engine rustingstrata --executable "$RUSTING" --nvrtc "$NVRTC" --model "$GGUF" --gpu-mib 21100 --out draft.json
bun "$run" --engine ninfer --executable "$NINFER" --model "$NINFER_MODEL" --host --gpu-mib 21100 --out host.json
bun "$run" --engine exl3 --executable "$EXL_PYTHON" --model "$EXL_MODEL" --gpu-mib 21100 --out exl.json
bun quality/src/bench/runners/score.ts 10 local.json draft.json
```

Use `--drafts 0` to measure the same RustingStrata or NInfer artifact without MTP.
Use `--warm 8 --tokens 128` for the default eight warm requests. Use `--sessions 3`
for three worker starts with separate cache directories. This writes numbered files
such as `draft.json.1.json`. To test the cost of compilation, add `--reuse-kernels`
to both GGUF commands with `--sessions 4`. Only the compiled kernel directory
survives a worker restart inside that run. The first report uses the fresh profile.
Compare files 2 through 4 separately. Their profile records permission to reuse
kernels. The pilot cannot guarantee a cache hit. The temporary cache is removed
at the end. For comparison, alternate the engines between trials.
Delete only temporary inputs and test environments after the trial.

The time of a cold request starts at process launch after artifact verification.
It includes compilation and a full first generation. The OS file cache can be warm.
The pilot checks the listening socket, authenticated API and real streamed text.
It records the first visible text, total time and decode rate for fixed prompts,
then checks arithmetic, a tool call, stream interruption with recovery, and two
overlapping requests. A successful client interruption cannot prove that GPU work
stopped immediately. The report contains no request or response text.

The score command takes a request count followed by report paths. It uses one
cold request plus the remaining warm requests. It checks for identical artifacts,
device, workload, limits and output lengths. A recommendation also requires
three distinct cold trials and at least 20 warm observations, a gain above 10%,
and a warm p95 first-text regression of at most 10%. Review the individual checks.
The rank is evidence for a pilot. It cannot approve automatic routing, prove
independent cold starts or establish answer quality. Repeat [HT-NEW-localrunners](../../need-human-testing.md)
before a rollout.
