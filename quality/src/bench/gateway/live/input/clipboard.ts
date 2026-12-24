// W13: copy and paste through a VNC desktop: 256 KiB, the longest text that the gateway takes from the hub, and a line of 80 letters.
// A paste is timed from the hub's first `clipboard` until the device has the whole text; a copy from the device's text to the hub's `end`.
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { BenchError } from "../../../hub/runs.ts";
import { sleep } from "../../../processes.ts";
import { grain } from "../../desktop.ts";
import { encoded } from "../../guacamole.ts";
import { withDesktop, type DesktopSession } from "../desktop-session.ts";
import { reportSteps, unevenGap } from "../steps.ts";

const LONG = 1 << 18;
const SHORT = 80;
/** As the client sends it: 6048 bytes are 8064 characters of base64, inside one instruction. */
const BLOB_BYTES = 6048;

/** Lines of 80 characters, each place with its own letter. */
export const textOf = (bytes: number): Buffer => Buffer.from(Array.from({ length: bytes }, (_, at) => at % 80 === 79 ? 10 : 97 + grain(at, bytes) % 26));

export function pasteOf(text: Buffer): string {
  const blobs = Array.from({ length: Math.ceil(text.length / BLOB_BYTES) }, (_, at) =>
    encoded("blob", 1, text.toString("base64", at * BLOB_BYTES, (at + 1) * BLOB_BYTES)));
  return [encoded("clipboard", 1, "text/plain"), ...blobs, encoded("end", 1)].join("");
}

export function check(got: Buffer, sent: Buffer): void {
  if (!got.equals(sent)) throw new BenchError(`${got.length} bytes of text came for ${sent.length}, or others`);
}

async function paste({ hub, onPasted, within }: DesktopSession, text: Buffer, instructions: string): Promise<number> {
  const pasted = new Promise<{ got: Buffer; at: number }>((resolve) => onPasted((got, at) => resolve({ got, at })));
  const from = performance.now();
  hub.send(instructions);
  const { got, at } = await within(pasted);
  check(got, text);
  return at - from;
}

async function copy(session: DesktopSession, text: Buffer): Promise<number> {
  const blobs: string[] = [];
  const copied = new Promise<number>((resolve) => {
    session.onInstruction(([opcode, stream, data = ""], at) => {
      if (stream !== "1") return;
      if (opcode === "blob") blobs.push(data);
      if (opcode === "end") resolve(at);
    });
  });
  const from = performance.now();
  session.copy(text);
  const at = await session.within(copied);
  check(Buffer.concat(blobs.map((blob) => Buffer.from(blob, "base64"))), text);
  return at - from;
}

export const clipboard: Command = async (root, args) => {
  const steps = numberOf(args, "--steps", 60);
  const texts = [LONG, SHORT].map(textOf).map((text) => ({ text, instructions: pasteOf(text), pastes: [] as number[], copies: [] as number[] }));
  await withDesktop(valueOf(args, "--tree") ?? root, async (session) => {
    // The first of each is not counted.
    for (let step = 0; step <= steps; step++) {
      for (const { text, instructions, pastes, copies } of texts) {
        const pasted = await paste(session, text, instructions);
        await sleep(unevenGap(step, 5, 30));
        const copied = await copy(session, text);
        await sleep(unevenGap(step, 5, 30));
        if (step === 0) continue;
        pastes.push(pasted);
        copies.push(copied);
      }
    }
  });
  const [long, short] = texts;
  reportSteps({
    tree: valueOf(args, "--tree") ?? root,
    metric: "w13-clipboard",
    clock: { start: "just before the hub's side writes `clipboard`, or the device its text", stop: "the device has the whole text, or the hub's side has read `end`" },
    times: { clipboard_paste: long?.pastes ?? [], clipboard_copy: long?.copies ?? [], clipboard_paste_short: short?.pastes ?? [], clipboard_copy_short: short?.copies ?? [] },
    counts: { long_bytes: LONG, short_bytes: SHORT },
  });
  return 0;
};
