import { RegistryError } from "./registry.ts";

export const LARGEST = 2_000_000;
const WAIT_MS = 30_000;

async function bytesOf(answer: Response): Promise<Uint8Array> {
  const parts: Uint8Array[] = [];
  let size = 0;
  for await (const part of answer.body ?? []) {
    size += part.byteLength;
    if (size > LARGEST) throw new RegistryError(["the registry is larger than expected"]);
    parts.push(part);
  }
  return Buffer.concat(parts);
}

/** The registry at `address`. No error repeats a word of the answer, because a terminal shows it. */
export async function readRegistry(address: string): Promise<unknown> {
  try {
    const answer = await fetch(address, { redirect: "error", signal: AbortSignal.timeout(WAIT_MS) });
    if (!answer.ok) throw new RegistryError([`the registry answered ${String(answer.status)}`]);
    return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(await bytesOf(answer))) as unknown;
  } catch (error) {
    if (error instanceof RegistryError) throw error;
    throw new RegistryError(["the registry was not read, or it is not JSON"]);
  }
}
