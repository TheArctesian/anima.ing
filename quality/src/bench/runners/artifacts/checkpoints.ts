// C3-RUNNERS. The pinned Hugging Face revisions are separate quantizations.
// These names and hashes describe the complete model inputs, in byte order.
import { createHash } from "node:crypto";
import type { Pin } from "./files.ts";

export const ninferRevision = "neroued/Qwen3.6-35B-A3B-NInfer@f52a5a9984e29879c4af39b096325f93a1aff8d3";
export const exlRevision = "yeasah/Qwen3.6-35B-A3B-exl3@d63c90b9cf3c3d6a2eac7d61781a6082a0bfdc66";

export const ninferFiles = [
  ["artifact-manifest.json", 1895, "7bb161f941046609b7125a734c12cbb4b1905f914de8a0f8c8d6bc14ea511fbc"],
  ["qwen3_6_35b_a3b.ninfer", 22790484480, "3e33297645dc33557751be1a3c407a74ed7c00f34909b5d4e8cfdce91b3dbe84"],
] as const satisfies readonly Pin[];

export const exlFiles = [
  ["chat_template.jinja", 7764, "e84f32a23fdda27689f868aa4a1a5621f41133e51a48d7f3efcbea2839574259"],
  ["config.json", 3996, "429a62710274e60bfbe7bfbcf61023c0e9f00ba3ded0e6d5cc935a1c276211ff"],
  ["configuration.json", 58, "c1b09db419119513247e9b8b912c4b9897106c9b20c6cada7e107d993c5435eb"],
  ["generation_config.json", 202, "e70c136c1b78ddc1fb0905bac8e733a4dc448d4f852a5dd75143fffc70be550e"],
  ["merges.txt", 3353259, "a9d356d7bdf1ef4949e3e748e95b8e10ad9d4e2e838eddc38a0a7b6b94d1db8d"],
  ["model-00001-of-00003.safetensors", 8408496323, "98686bffbd26f33d621aebf15e1815e9e0e7ba33a29876d5d765ad9703eb2b4e"],
  ["model-00002-of-00003.safetensors", 8258297614, "dede6d198d43546cd805b383eba0dac0c93324cd2573fd8a9d35d070d51e294f"],
  ["model-00003-of-00003.safetensors", 3443272156, "cba795ecbf92f6e2dc2dd0bec744dd648b8979fae5688c43dbce04953d86c826"],
  ["model.safetensors.index.json", 13712344, "fbef23a6958e81240796d590a420b3d23a093cfc6f56c5612cb1318fe725210c"],
  ["preprocessor_config.json", 390, "27225450ac9c6529872ee1924fcb0962ff5634834f817040f444118116f4e516"],
  ["quantization_config.json", 40377342, "7d639f1770fc797b07fe70d45b4a13a6c5d2332f09699085506fcaad58208d8f"],
  ["tokenizer.json", 12807982, "5f9e4d4901a92b997e463c1f46055088b6cca5ca61a6522d1b9f64c4bb81cb42"],
  ["tokenizer_config.json", 16718, "5186f0defcd7f232382c7f0aebcd2252d073bb921ab240e407b7ae8745d2b29b"],
  ["video_preprocessor_config.json", 385, "7768af27c1fafa9cc9011c1dc20067e03f8915e03b63504550e11d5066986d13"],
  ["vocab.json", 6722759, "ce99b4cb2983d118806ce0a8b777a35b093e2000a503ebde25853284c9dfa003"],
] as const satisfies readonly Pin[];

// One weight file has a direct checksum. The EXL3 identity binds all three
// shards, index, tokenizer and configuration to a single SHA-256.
export const ninferDigest = ninferFiles[1][2];
export const exlDigest = createHash("sha256").update(JSON.stringify(exlFiles)).digest("hex");
