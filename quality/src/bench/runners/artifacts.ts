// Research-only launch plans. Caller supervises one process, checks the
// loopback listener and removes its private scratch directory in finally.
import { exl3 } from "./artifacts/exl3.ts";
import { ninfer } from "./artifacts/ninfer.ts";
import { type Pilot, validate } from "./artifacts/input.ts";

export async function specialty(input: Pilot) {
  validate(input);
  const plan = input.engine === "ninfer" ? await ninfer(input) : await exl3(input);
  return { ...plan, modelId: "qwen3.6-35b-a3b", authenticated: true };
}
