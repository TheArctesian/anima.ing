// W29: copy and paste through an RDP desktop, with the texts of W13. The device is that of W3 with its clipboard on: it asks for each
// text as soon as the gateway offers one. A paste is timed from the hub's first `clipboard` until the device says that it has the
// whole text. A copy gives that same text back, so it also proves the paste; its clock starts when the device says that it offers one.
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { BenchError } from "../../../hub/runs.ts";
import { sleep } from "../../../processes.ts";
import { encoded } from "../../guacamole.ts";
import { withRdpDesktop, type RdpSession } from "../rdp-change.ts";
import { reportSteps, unevenGap } from "../steps.ts";
import { check, pasteOf, textOf } from "./clipboard.ts";

const LONG = 1 << 18;
const SHORT = 80;
const COPY_KEY = "d".charCodeAt(0);

async function paste({ hub, onLine, within }: RdpSession, text: Buffer, instructions: string): Promise<number> {
  const pasted = new Promise<{ line: string; at: number }>((resolve) => onLine((line, at) => resolve({ line, at })));
  const from = performance.now();
  hub.send(instructions);
  const { line, at } = await within(pasted);
  if (line !== `pasted ${text.length}`) throw new BenchError(`the device said "${line}" for a text of ${text.length} bytes`);
  return at - from;
}

async function copy({ hub, onInstruction, onLine, within }: RdpSession, text: Buffer): Promise<number> {
  const blobs: string[] = [];
  const offered = new Promise<number>((resolve) => onLine((line, at) => {
    if (line === "offered") resolve(at);
  }));
  const copied = new Promise<number>((resolve) => {
    onInstruction(([opcode, stream, data = ""], at) => {
      if (stream !== "1") return;
      if (opcode === "blob") blobs.push(data);
      if (opcode === "end") resolve(at);
    });
  });
  hub.send(encoded("key", COPY_KEY, 1) + encoded("key", COPY_KEY, 0));
  const [from, at] = await within(Promise.all([offered, copied]));
  check(Buffer.concat(blobs.map((blob) => Buffer.from(blob, "base64"))), text);
  return at - from;
}

export const rdpClipboard: Command = async (root, args) => {
  const steps = numberOf(args, "--steps", 60);
  const texts = [LONG, SHORT].map(textOf).map((text) => ({ text, instructions: pasteOf(text), pastes: [] as number[], copies: [] as number[] }));
  await withRdpDesktop(root, args, async (session) => {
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
  }, ["--clipboard"]);
  const [long, short] = texts;
  reportSteps({
    tree: valueOf(args, "--tree") ?? root,
    metric: "w29-rdp-clipboard",
    clock: { start: "just before the hub's side writes `clipboard`, or the device's line `offered` is read", stop: "the device's line `pasted` is read, or the hub's side has read `end`" },
    times: { rdp_clipboard_paste: long?.pastes ?? [], rdp_clipboard_copy: long?.copies ?? [], rdp_clipboard_paste_short: short?.pastes ?? [], rdp_clipboard_copy_short: short?.copies ?? [] },
    counts: { long_bytes: LONG, short_bytes: SHORT },
  });
  return 0;
};
