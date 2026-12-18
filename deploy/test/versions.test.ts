// The pure parts of the version gates (U9; ROL-034, ROL-037, ROL-069, ROL-070, FND-016, R-897).
// The gates themselves run in the job `versions` of .github/workflows/gates.yml.
import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { createConnection, createServer, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { counted, NO_ANSWERS, probe, refusal } from "../versions/answers.ts";
import { CHECKS, summary, type Verdict } from "../versions/gates.ts";
import { HEADER_LENGTH, linkHeader, startLink } from "../versions/link.ts";
import { until, type Clock } from "../versions/processes.ts";
import { candidateVersion, previousRelease } from "../versions/release.ts";
import { base32, nextStep, STEP_MS, totpCode } from "../versions/totp.ts";

/** A clock that moves only when the code under test sleeps (CQ-021); a sleep yields to the timers once. */
function fakeClock(): Clock {
  let now = 0;
  return {
    now: () => now,
    sleep: async (ms) => {
      now += ms;
      await Bun.sleep(0);
    },
  };
}

describe("R-897: the previous release is the newest hub tag that is not the candidate", () => {
  const tags = [
    { name: "hub-0.8.9", commit: "a" },
    { name: "hub-0.8.39", commit: "b" },
    { name: "hub-0.8.37", commit: "c" },
    { name: "hub-0.9.0-nightly.1", commit: "d" },
    { name: "android-0.10.0", commit: "e" },
    { name: "hub-0.08.40", commit: "f" },
  ];

  test("versions compare as numbers, and a tag that is not a stable hub release is not one", () => {
    expect(previousRelease(tags, "z")).toEqual({ tag: "hub-0.8.39", version: "0.8.39", commit: "b" });
  });

  test("on the commit of a release, the release before it is the previous one", () => {
    expect(previousRelease(tags, "b")?.tag).toBe("hub-0.8.37");
  });

  test("no tag gives no previous release", () => {
    expect(previousRelease([], "z")).toBeUndefined();
  });

  test("the candidate is labelled with the next patch, and only a release version is accepted", () => {
    expect(candidateVersion("0.8.39")).toBe("0.8.40");
    expect(() => candidateVersion("0.8")).toThrow("not a release version");
  });
});

describe("ROL-037: the header of the stand-in link names a link device", () => {
  test("each device and port give 52 bytes: the start, the link address and the port", () => {
    for (let round = 0; round < 2000; round += 1) {
      const device = 1 + Math.floor(Math.random() * 0xffff);
      const port = 1 + Math.floor(Math.random() * 0xffff);
      const header = linkHeader(device, port);
      expect(header.length).toBe(HEADER_LENGTH);
      expect([...header.subarray(0, 16)]).toEqual([0x0d, 0x0a, 0x0d, 0x0a, 0x00, 0x0d, 0x0a, 0x51, 0x55, 0x49, 0x54, 0x0a, 0x21, 0x21, 0x00, 0x24]);
      expect([...header.subarray(16, 22)]).toEqual([0xfd, 0x41, 0x4e, 0x49, 0x4d, 0x41]);
      expect((header[30] ?? 0) * 256 + (header[31] ?? 0)).toBe(device);
      expect((header[48] ?? 0) * 256 + (header[49] ?? 0)).toBe(port);
      expect([...header.subarray(32, 48), ...header.subarray(50)].every((byte) => byte === 0)).toBe(true);
    }
  });

  test.each([0, 65536, 1.5, -1, Number.NaN])("device %p is refused", (device) => {
    expect(() => linkHeader(device, 1)).toThrow("no device number");
  });

  test.each([0, 65536, 2.5])("port %p is refused", (port) => {
    expect(() => linkHeader(1, port)).toThrow("no port");
  });

  test("the link puts the header before the bytes of the daemon and passes the answer back", async () => {
    const folder = mkdtempSync(join(tmpdir(), "u9-link-"));
    const received: Buffer[] = [];
    const hub = createServer((socket: Socket) => {
      socket.on("data", (chunk: Buffer) => {
        received.push(chunk);
        if (Buffer.concat(received).length >= HEADER_LENGTH + 5) socket.end("world");
      });
    });
    await new Promise<void>((resolve) => hub.listen(join(folder, "hub.sock"), resolve));
    const link = await startLink(join(folder, "link.sock"), 7, () => join(folder, "hub.sock"));
    try {
      const answer = await new Promise<string>((resolve, reject) => {
        const daemon = createConnection(join(folder, "link.sock"), () => daemon.write("hello"));
        let text = "";
        daemon.on("data", (chunk) => (text += chunk.toString()));
        daemon.on("end", () => resolve(text));
        daemon.on("error", reject);
      });
      const bytes = Buffer.concat(received);
      expect(answer).toBe("world");
      expect(bytes[31]).toBe(7);
      expect(bytes.subarray(HEADER_LENGTH).toString()).toBe("hello");
    } finally {
      await link.stop();
      await new Promise<void>((resolve) => hub.close(() => resolve()));
      rmSync(folder, { recursive: true, force: true });
    }
  });
});

test("ROL-037: with no hub, the link closes the connection of the daemon and stays up", async () => {
  const folder = mkdtempSync(join(tmpdir(), "u9-link-"));
  const link = await startLink(join(folder, "link.sock"), 9, () => undefined);
  try {
    const closed = await new Promise<boolean>((resolve) => {
      const daemon = createConnection(join(folder, "link.sock"));
      daemon.on("close", () => resolve(true));
      daemon.on("error", () => resolve(true));
    });
    expect(closed).toBe(true);
  } finally {
    await link.stop();
    rmSync(folder, { recursive: true, force: true });
  }
});

describe("ROL-069: an answer of the previous hub waits at most 1 s while the candidate migrates", () => {
  test("answers within the limit pass", () => {
    expect(refusal(counted(counted(NO_ANSWERS, 20), 1000))).toBeUndefined();
  });

  test("a slow answer, a failed answer or no answer fails with its reason", () => {
    expect(refusal(counted(NO_ANSWERS, 1001))).toContain("waited 1001 ms");
    expect(refusal(counted(counted(NO_ANSWERS, 5, "connection refused"), 5, "later"))).toContain("the first: connection refused");
    expect(refusal(NO_ANSWERS)).toContain("no answer");
  });

  test("the probe times each answer with its clock", async () => {
    const clock = fakeClock();
    let asked = 0;
    const answers = probe(async () => {
      asked += 1;
      await clock.sleep(asked === 3 ? 1500 : 10);
      if (asked === 3) throw new Error("timeout");
    }, 20, clock);
    while (asked < 5) await Bun.sleep(0);
    const result = await answers.stop();
    expect(result.slowestMs).toBe(1500);
    expect(result.failed).toBe(1);
    expect(result.firstFailure).toBe("timeout");
  });
});

describe("U9: the verdict of the gate names each requirement", () => {
  const passed = (verdicts: Verdict[]): Verdict[] => Object.values(CHECKS).map((check) => verdicts.find((verdict) => verdict.check.id === check.id) ?? { check });

  test("all checks pass: the gate passes", () => {
    const result = summary(passed([]), new Map());
    expect(result.exitCode).toBe(0);
    expect(result.lines.at(-1)).toBe("versions: 7 of 7 required checks pass");
  });

  test("a failed check fails the gate with its requirement first", () => {
    const result = summary(passed([{ check: CHECKS.previousStarts, failure: "no health" }]), new Map());
    expect(result.exitCode).toBe(1);
    expect(result.lines).toContain(`FAIL ROL-034: ${CHECKS.previousStarts.title}: no health`);
  });

  test("a check that did not run is a failure", () => {
    const result = summary([{ check: CHECKS.migration }], new Map());
    expect(result.exitCode).toBe(1);
    expect(result.lines).toContain(`FAIL ROL-037: ${CHECKS.previousHub.title}: the check did not run`);
  });

  test("a waiting check reports its failure and does not fail the gate", () => {
    const waiting = new Map([[CHECKS.previousAgain.id, "not built"]]);
    const result = summary(passed([{ check: CHECKS.previousAgain, failure: "held" }]), waiting);
    expect(result.exitCode).toBe(0);
    expect(result.lines).toContain(`FAIL, NOT REQUIRED ROL-070: ${CHECKS.previousAgain.title}: held (not built)`);
  });

  test("a waiting check that passes says that it can be required", () => {
    const waiting = new Map([[CHECKS.previousAgain.id, "not built"]]);
    expect(summary(passed([]), waiting).lines.join("\n")).toContain("remove rol-070 from WAITING");
  });
});

describe("CQ-021: a wait takes its clock", () => {
  test("a value ends the wait", async () => {
    let calls = 0;
    expect(await until("x", 1000, () => Promise.resolve(++calls === 3 ? "done" : undefined), fakeClock())).toBe("done");
  });

  test("the limit fails the wait with what it waited for", async () => {
    await expect(until("the hub answers", 1000, () => Promise.resolve(undefined), fakeClock())).rejects.toThrow("the hub answers: not within 1 s");
  });
});

describe("SEC-002: the second factor of the operator of the gate", () => {
  const rfc = new TextEncoder().encode("12345678901234567890");

  test("the codes of RFC 6238 Appendix B (SHA-1), cut to six digits", () => {
    expect(totpCode(rfc, Math.floor(59 / 30))).toBe("287082");
    expect(totpCode(rfc, Math.floor(1111111109 / 30))).toBe("081804");
    expect(totpCode(rfc, Math.floor(2000000000 / 30))).toBe("279037");
  });

  test("base32 gives the bytes of the secret back, with or without padding", () => {
    expect(new TextDecoder().decode(base32("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"))).toBe("12345678901234567890");
    expect(new TextDecoder().decode(base32("MZXW6==="))).toBe("foo");
    expect(() => base32("not base32!")).toThrow("not base32");
  });

  test("a step is never used twice, and at most one step ahead", () => {
    expect(nextStep(10 * STEP_MS + 5, undefined)).toBe(10);
    expect(nextStep(10 * STEP_MS + 5, 9)).toBe(10);
    expect(nextStep(10 * STEP_MS + 5, 10)).toBe(11);
    expect(nextStep(10 * STEP_MS + 5, 11)).toBeUndefined();
  });
});
