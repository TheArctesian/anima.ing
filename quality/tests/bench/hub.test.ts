import { describe, expect, test } from "bun:test";
import { allBut } from "../../src/bench/hub/checks/one-address.ts";
import { documentOf } from "../../src/bench/hub/documents/frozen.ts";
import { fits, MACHINE, pushBody, startCursor } from "../../src/bench/hub/ingest.ts";
import { daySamples, LAST_SAMPLE } from "../../src/bench/hub/location-day.ts";
import { parseMemory } from "../../src/bench/hub/memory.ts";
import { OPERATIONS, VARIANTS } from "../../src/bench/hub/operations.ts";
import { encrypt } from "../../src/bench/hub/routes/sealed-key.ts";
import { firstPaintFonts, linkedFiles, routeFiles } from "../../src/bench/hub/web-client/first-visit.ts";
import { cpuTimeMs } from "../../src/bench/processes.ts";
import { classify, readingsOf } from "../../src/bench/hub/socket.ts";
import { parseRow, perRequest } from "../../src/bench/hub/statements.ts";

describe("perRequest", () => {
  const rows = [
    { calls: 100, rows: 100, ms: 10, query: "SELECT token" },
    { calls: 50, rows: 5000, ms: 25, query: "SELECT devices" },
    { calls: 7, rows: 7, ms: 900, query: "SELECT background tick" },
    { calls: 50, rows: 50, ms: 1, query: "SELECT * FROM pg_stat_statements" },
  ];
  test("keeps the statements whose calls are a multiple of the requests", () => {
    const per = perRequest(rows, 50);
    expect(per.statements).toBe(3);
    expect(per.rows).toBe(102);
    expect(per.ms).toBe(0.7);
    expect(per.shapes).toBe(2);
    expect(per.top[0]).toBe("2x SELECT token");
  });
  test("an empty window has no statements", () => {
    expect(perRequest([], 50)).toEqual({ statements: 0, rows: 0, ms: 0, shapes: 0, top: [] });
  });
  test("reads a line of psql with the unit separator", () => {
    expect(parseRow("3\u001f12\u001f0.25\u001fSELECT a | b")).toEqual({ calls: 3, rows: 12, ms: 0.25, query: "SELECT a | b" });
  });
});
describe("the frozen documents", () => {
  test("each operation supplies each required variable of its document", () => {
    for (const operation of [...OPERATIONS, ...VARIANTS]) {
      const required = [...documentOf(operation.document).matchAll(/\$(\w+): [\w[\]!]+!(?! =|\])/g)].map((match) => match[1]);
      const given = Object.keys(operation.variables({ deviceId: "d", checkId: "c" }) ?? {});
      expect(given, operation.id).toEqual(expect.arrayContaining(required as string[]));
    }
  });
  test("a document with fragments carries them", () => {
    expect(documentOf("Devices")).toContain("fragment ");
  });
});
describe("push body", () => {
  test("points are ten seconds apart on multiples of ten and the cursor moves past them", () => {
    const cursor = startCursor(1_700_000_005_000);
    const body = JSON.parse(pushBody("dev", cursor, 3)) as { points: { at: string }[] };
    expect(body.points.map((point) => point.at)).toEqual(["2023-11-14T21:15:00Z", "2023-11-14T21:15:10Z", "2023-11-14T21:15:20Z"]);
    expect(JSON.parse(pushBody("dev", cursor, 1)).points[0].at).toBe("2023-11-14T21:15:30Z");
  });
  test("a machine sends 30 different series, each with a value in each point", () => {
    const body = JSON.parse(pushBody("dev", startCursor(1_700_000_005_000), 1, MACHINE)) as { series: unknown[]; points: { mean: number[] }[] };
    expect(new Set(body.series.map((series) => JSON.stringify(series))).size).toBe(30);
    expect(body.points[0]?.mean.length).toBe(30);
  });
});
describe("push window", () => {
  test("a device has about 360 slots: three batches of 100 fit, a fourth does not", () => {
    const now = 1_700_000_005_000;
    const cursor = startCursor(now);
    for (let i = 0; i < 3; i++) {
      expect(fits(cursor, 100, now)).toBe(true);
      pushBody("d", cursor, 100);
    }
    expect(fits(cursor, 100, now)).toBe(false);
    expect(fits(cursor, 1, now)).toBe(true);
  });
});
describe("the day of positions", () => {
  test("ends with the sample that the read must hold, and lies in the last 24 hours", () => {
    const now = 1_700_000_005_000;
    const samples = daySamples(now) as { key: string; observedAt: string }[];
    expect(samples.at(-1)?.key).toBe(LAST_SAMPLE);
    const times = samples.map((sample) => Date.parse(sample.observedAt));
    expect(Math.min(...times)).toBeGreaterThan(now - 86_400_000);
    expect(Math.max(...times)).toBeLessThan(now);
  });
});
describe("memory and socket parsing", () => {
  test("reads VmRSS and VmHWM", () => {
    expect(parseMemory("Name:\tx\nVmHWM:\t  2048 kB\nVmRSS:\t  1024 kB\n")).toEqual({ vmRssKiB: 1024, vmHwmKiB: 2048 });
    expect(() => parseMemory("Name:\tx\n")).toThrow();
  });
  test("tells an event of the device from other messages and faults", () => {
    const ofA = readingsOf("a");
    const next = (deviceId: string): string => JSON.stringify({ type: "next", payload: { data: { metricsAdded: { deviceId } } } });
    expect(classify(next("a"), ofA)).toBe("event");
    expect(classify(next("b"), ofA)).toBe("other");
    expect(classify('{"type":"connection_ack"}', ofA)).toBe("ack");
    expect(classify('{"type":"ping"}', ofA)).toBe("other");
    expect(classify('{"type":"error","payload":[]}', ofA)).toEqual({ fault: '{"type":"error","payload":[]}' });
  });
});
describe("the first visit of a browser", () => {
  test("the page links its files, and the entry names those of the routes", () => {
    expect(linkedFiles('<link rel="icon" href="/favicon.png" /><link href="/_app/immutable/entry/app.a.js" rel="modulepreload">')).toEqual(["/favicon.png", "/_app/immutable/entry/app.a.js"]);
    const app = 'm=(m.f||(m.f=["../nodes/6.a.js","../chunks/x.js","../assets/y.css"])));()=>T(()=>import(`../nodes/6.a.js`),__vite__mapDeps([0]),u),'
      + '()=>T(()=>import(`../nodes/17.b.js`),__vite__mapDeps([1,2]),u)],N={"/":[6],"/devices":[17],"/devices/[id]":[18]}';
    expect(routeFiles(app)).toEqual(["/_app/immutable/nodes/6.a.js", "/_app/immutable/nodes/6.a.js", "/_app/immutable/nodes/17.b.js", "/_app/immutable/chunks/x.js", "/_app/immutable/assets/y.css"]);
  });
  test("only the faces of the first paint count as fonts", () => {
    expect(firstPaintFonts("url(./IBMPlexSans-Regular.a-1.woff2)url(./OpenDyslexicNerdFontPropo-Bold.b.otf)")).toEqual(["/_app/immutable/assets/IBMPlexSans-Regular.a-1.woff2"]);
  });
});
describe("processor time", () => {
  test("reads the forms of ps on macOS and Linux", () => {
    expect(["0:00.21", "42:29.45", "01:02:03", "1-00:00:01"].map(cpuTimeMs)).toEqual([210, 2_549_450, 3_723_000, 86_401_000]);
  });
});
describe("the deny list of all but one address", () => {
  const value = (address: string): number => address.split(".").reduce((total, byte) => total * 256 + Number(byte), 0);
  const denied = (list: string, address: string): boolean => list.split(",").filter((network) => !network.includes(":")).some((network) => {
    const [start = "", bits = "0"] = network.split("/");
    const size = 2 ** (32 - Number(bits));
    return Math.floor(value(start) / size) === Math.floor(value(address) / size);
  });
  test("holds each address but the one, and all of IPv6", () => {
    const list = allBut("192.168.64.1");
    expect(denied(list, "192.168.64.1")).toBe(false);
    for (const other of ["192.168.64.0", "192.168.64.2", "192.168.65.1", "127.0.0.1", "8.8.8.8", "0.0.0.0", "255.255.255.255"]) expect(denied(list, other), other).toBe(true);
    expect(list.endsWith(",::/0")).toBe(true);
    expect(() => allBut("localhost")).toThrow();
  });
});
describe("the sealed keys", () => {
  test("agree with the vector of draft-irtf-cfrg-xchacha, A.3.1", () => {
    const from = (first: number, count: number): Buffer => Buffer.from(Array.from({ length: count }, (_, i) => first + i));
    const text = Buffer.from("Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.");
    const sealed = encrypt(from(0x80, 32), from(0x40, 24), { text, associated: Buffer.from("50515253c0c1c2c3c4c5c6c7", "hex") });
    expect(sealed.subarray(0, 16).toString("hex")).toBe("bd6d179d3e83d43b9576579493c0e939");
    expect(sealed.subarray(-16).toString("hex")).toBe("c0875924c1c7987947deafd8780acf49");
  });
});
