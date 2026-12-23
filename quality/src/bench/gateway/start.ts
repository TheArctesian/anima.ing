// W1: the start of the gateway, from the start of the process to its line `listening on`. `--fresh-copy` starts a new copy of the
// program each time, which macOS checks as it does after an update; the file cache stays warm.
import { copyFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Command } from "../command.ts";
import { numberOf, valueOf } from "../arguments.ts";
import { commitOf } from "../count/tree.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { gatewayBinary, startGateway } from "./program.ts";

export const gatewayStart: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const starts = numberOf(args, "--starts", 5);
  const fresh = args.includes("--fresh-copy");
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-gateway-"));
  const samples: number[] = [];
  try {
    for (let at = 0; at < starts; at++) {
      let binary = gatewayBinary(tree);
      if (fresh) {
        const copy = join(folder, `anima-gateway-${at}`);
        copyFileSync(binary, copy);
        binary = copy;
      }
      const gateway = await startGateway(binary);
      samples.push(gateway.startMs);
      await gateway.stop();
    }
  } finally {
    rmSync(folder, { recursive: true });
  }
  const metric = fresh ? "w1-gateway-start-fresh-copy" : "w1-gateway-start";
  const path = record({
    metric,
    commit: commitOf(tree, "HEAD"),
    unit: "ms",
    clock: { start: "just before the process starts", stop: "its line `listening on` is read", where: "harness process" },
    samples,
  });
  console.log(`${metric}: ${starts} starts -> ${path}`);
  console.log(`METRIC gateway_start ${summarise(samples).median.toFixed(3)} ms`);
  return 0;
};
