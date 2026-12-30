import { describe, expect, test } from "bun:test";
import { stripVTControlCharacters } from "node:util";
import { inflateSync } from "node:zlib";
import { LOG_LINES, logPage } from "../../src/bench/client/builds/hub.ts";
import { pdfOf } from "../../src/bench/client/code/pdf.ts";
import { chunksOf } from "../../src/bench/client/code/stream.ts";
import { LONG, MENTION_STEPS, TYPICAL, worldOf } from "../../src/bench/client/code/world.ts";
import { FOLDER, PREVIEW, changesOf } from "../../src/bench/client/code/workspace.ts";
import { delaysOf } from "../../src/bench/client/delay.ts";
import { complete } from "../../src/bench/client/devices/atlas/drawn.ts";
import { pagesOf } from "../../src/bench/client/devices/more.ts";
import { returnOf } from "../../src/bench/client/devices/reconnect.ts";
import { frameCounts, lateMs } from "../../src/bench/client/frames.ts";
import { below, servedPages } from "../../src/bench/client/idle/minute.ts";
import { shortened } from "../../src/bench/client/launch/recent-copy.ts";
import { BOOKS, EXPORTED, exportOf, isbnOf } from "../../src/bench/client/library/books.ts";
import { barsOf } from "../../src/bench/client/library/photo.ts";
import { subscriptionAfter } from "../../src/bench/client/logs/live.ts";
import { LINES, TEXT_LIMIT, sourceText } from "../../src/bench/client/projects/file.ts";
import { COMMITS, pageOf, parentsOf } from "../../src/bench/client/projects/hub.ts";
import { logOf } from "../../src/bench/client/sessions/shell/shell.ts";
import { countsOf, operationOf } from "../../src/bench/client/traffic.ts";
import { split, usesOf } from "../../src/bench/client/usage/hub.ts";
import { Stalled, sampled } from "../../src/bench/client/watch.ts";
import { filesOf, routesOf } from "../../src/bench/client/weight/routes.ts";

describe("operationOf", () => {
  test("takes the operation name that the client sends", () => {
    expect(operationOf(JSON.stringify({ operationName: "Devices", query: "query Devices { devices { id } }" }))).toBe("Devices");
  });
  test("reads the name from the document when the request has no operationName", () => {
    expect(operationOf(JSON.stringify({ query: "query Me { me { id } }" }))).toBe("Me");
  });
  test("a body that is not GraphQL has no operation", () => {
    expect(operationOf("not json")).toBeNull();
    expect(operationOf(null)).toBeNull();
  });
});

describe("countsOf", () => {
  test("splits static files from GraphQL and counts each operation", () => {
    const counts = countsOf(
      [
        { url: "/_app/a.js", status: 200, operation: null, bytes: 1000 },
        { url: "/graphql", status: 200, operation: "Devices", bytes: 5000 },
        { url: "/graphql", status: 200, operation: "Devices", bytes: 3000 },
        { url: "/graphql", status: 200, operation: "Me", bytes: 200 },
      ],
      { framesIn: 4, bytesIn: 80, framesOut: 2, bytesOut: 30 },
    );
    expect(counts).toMatchObject({
      requests: 4, bytes: 9200, static_requests: 1, static_bytes: 1000, graphql_requests: 3, graphql_bytes: 8200,
      op_Devices_n: 2, op_Devices_bytes: 8000, op_Me_n: 1, socket_frames_in: 4, socket_bytes_out: 30,
    });
  });
});

describe("frameCounts", () => {
  test("counts frames that missed one and two budgets and the long tasks", () => {
    const counts = frameCounts({ deltas: [16.7, 16.7, 33.4, 60, 120], longTasks: [70, 130], longTaskSupport: true });
    expect(counts).toMatchObject({ frames: 5, frames_over_1_budget: 3, frames_over_2_budgets: 2, frames_over_50ms: 2, long_tasks: 2, long_task_ms_total: 200, long_task_ms_max: 130 });
  });
  test("a browser without long tasks says so", () => {
    expect(frameCounts({ deltas: [16.7], longTasks: [], longTaskSupport: false })["long_task_supported"]).toBe(0);
  });
});

describe("lateMs", () => {
  test("adds what each frame took over its budget, and a fast frame takes nothing off", () => {
    expect(lateMs([10, 1000 / 60, 1000 / 60 + 5, 1000 / 60 + 40])).toBe(45);
  });
});

describe("the processes of a page", () => {
  test("are below the harness, at any depth", () => {
    const [shell, browser, other] = [{ pid: 2, parent: 1, command: "sh" }, { pid: 3, parent: 2, command: "browser" }, { pid: 5, parent: 4, command: "browser" }];
    expect(below([other, browser, shell], 1)).toEqual([shell, browser]);
  });
  test("are the pages that launchd runs for the browser, not the name of the service and not its network", () => {
    const printed = "\t   26911      - \tcom.apple.WebKit.GPU.28105654\n\t       0      - \tcom.apple.WebKit.WebContent\n\t   37611      - \tcom.apple.WebKit.WebContent.4832FE6B\n";
    expect(servedPages(printed)).toEqual([37611]);
  });
});

describe("the scripts of a route", () => {
  test("are those of its page and its layouts", () => {
    const app = 'export const dictionary = {\n\t\t"/": [6],\n\t\t"/hosting/[section=copies]": [21,[2]],\n\t\t"/a/b": [9,[2,3]]\n\t};';
    expect([...routesOf(app)]).toEqual([["/", ["6"]], ["/hosting/[section=copies]", ["21", "2"]], ["/a/b", ["9", "2", "3"]]]);
  });
  test("hold what a module imports at any depth once, and stop at a module that the build does not have", () => {
    const manifest = { page: { file: "p.js", imports: ["one", "two"] }, one: { file: "1.js", imports: ["two"] }, two: { file: "2.js", imports: ["one"] }, other: { file: "o.js" } };
    expect([...filesOf(manifest, ["page"])].sort()).toEqual(["1.js", "2.js", "p.js"]);
    expect(() => filesOf(manifest, ["gone"])).toThrow("no gone");
  });
});

describe("pagesOf", () => {
  test("gives the rows after each click, and the last page holds the rest", () => {
    expect(pagesOf(950)).toEqual([400, 600, 800, 950]);
    expect(pagesOf(400)).toEqual([400]);
    expect(pagesOf(200)).toEqual([]);
  });
});

describe("complete", () => {
  test("is the first frame with as many draw calls as the settled map", () => {
    expect(complete([{ at: 10, calls: 6 }, { at: 20, calls: 26 }, { at: 30, calls: 26 }])).toEqual({ at: 20, calls: 26 });
    expect(complete([])).toBeUndefined();
  });
});

describe("delaysOf", () => {
  test("measures from the send, the DOM change and the acknowledgement", () => {
    expect(delaysOf({ sentAt: 1000, ackAt: 1008 }, { domAt: 1012, frameAt: 1020, shownAt: 1023 })).toEqual({ shown: 23, frame: 20, dom: 12, afterAck: 12 });
  });
});

describe("shortened", () => {
  const answer = (devices: number): string =>
    JSON.stringify({ data: { devices: { totalCount: devices, pageInfo: { hasNextPage: true }, edges: Array.from({ length: devices }, (_, at) => ({ node: { id: String(at).padStart(90, "0") } })) } } });
  test("leaves as many devices as the limit holds and says that the list is whole", () => {
    const { body, devices } = shortened(answer(100), 5000);
    const list = (JSON.parse(body) as { data: { devices: { totalCount: number; pageInfo: { hasNextPage: boolean }; edges: unknown[] } } }).data.devices;
    expect(body.length).toBeLessThanOrEqual(5000);
    expect(devices).toBeGreaterThan(30);
    expect(list).toMatchObject({ totalCount: devices, pageInfo: { hasNextPage: false } });
    expect(list.edges).toHaveLength(devices);
  });
  test("a short answer stays as the hub sent it", () => {
    expect(shortened(answer(3), 5000)).toEqual({ body: answer(3), devices: 3 });
  });
});

describe("sampled", () => {
  test("counts and repeats a visit that stalled, and passes any other failure on", async () => {
    let visits = 0;
    const visit = (): Promise<number> => (++visits === 2 ? Promise.reject(new Stalled("no rows")) : Promise.resolve(visits));
    expect(await sampled(3, visit)).toEqual({ all: [1, 3, 4], stalls: 1 });
    expect(sampled(1, () => Promise.reject(new Error("other")))).rejects.toThrow("other");
    expect(sampled(1, () => Promise.reject(new Stalled("always")))).rejects.toThrow("always");
  });
});

describe("subscriptionAfter", () => {
  const listen = JSON.stringify({ id: "7", type: "subscribe", payload: { query: "subscription EventAdded { eventAdded { id } }" } });
  test("holds the id of the subscription to new events until the page ends that one", () => {
    expect(subscriptionAfter(null, listen)).toBe("7");
    expect(subscriptionAfter("7", JSON.stringify({ id: "8", type: "subscribe", payload: { query: "subscription Status { status }" } }))).toBe("7");
    expect(subscriptionAfter("7", JSON.stringify({ id: "8", type: "complete" }))).toBe("7");
    expect(subscriptionAfter("7", JSON.stringify({ id: "7", type: "complete" }))).toBeNull();
  });
});

describe("the threads of the page Code", () => {
  const world = worldOf([LONG, TYPICAL]);
  test("the long thread has the 2,000 entries that the page keeps", () => {
    const entries = world.updates.filter((update) => update["thread"] === LONG.id && (update["event"] as { kind: string } | undefined)?.kind !== "tool_output");
    expect(entries.length).toBe(2000);
  });
  test("each letter of a name leaves the number of files that the metric waits for", () => {
    const left = MENTION_STEPS.map((_, at) => MENTION_STEPS.slice(1, at + 1).map((step) => step.key).join("")).map((query) => world.files.filter((file) => file.path.includes(query)).length);
    expect(left).toEqual(MENTION_STEPS.map((step) => step.rows));
  });
  test("a reply comes in at most the given chunks and ends with its last words", () => {
    const chunks = chunksOf(400);
    expect(chunks.length).toBeLessThanOrEqual(400);
    expect(chunks.join("")).toEndWith("End of the reply.");
  });
});

describe("the worktree of a thread", () => {
  test("the changes stay in the limits of the runner, so that no patch is left out", () => {
    const { files } = changesOf();
    expect(files).toHaveLength(50);
    expect(Math.max(...files.map((file) => file.patch.split("\n").length - 1))).toBeLessThanOrEqual(1500);
    expect(files.reduce((sum, file) => sum + file.patch.length, 0)).toBeLessThanOrEqual(256 * 1024);
  });
  test("the file and the folder are as long as the page takes them", () => {
    expect(PREVIEW.length).toBeLessThanOrEqual(65_536);
    expect(PREVIEW.split("\n")).toHaveLength(2000);
    expect(FOLDER).toHaveLength(200);
  });
});

describe("the PDF of the chat", () => {
  test("200 pages stay in the limits of the page: 200 pages and 120,000 characters", () => {
    const text = pdfOf(200).toString("latin1");
    const streams = [...text.matchAll(/\/Length (\d+) \/Filter \/FlateDecode >>\nstream\n/g)].map((found) => Buffer.from(text.slice(found.index + found[0].length, found.index + found[0].length + Number(found[1])), "latin1"));
    expect(streams).toHaveLength(200);
    const characters = streams.flatMap((stream) => [...inflateSync(stream).toString().matchAll(/\((.*)\) Tj/g)]).reduce((sum, line) => sum + (line[1]?.length ?? 0) + 1, 0);
    expect(characters).toBeGreaterThan(100_000);
    expect(characters).toBeLessThan(120_000);
  });
});

describe("the log of the stand-in shell", () => {
  test("each line has 100 cells without its colours, so that the last line of a run is the only longer one", () => {
    const lines = logOf(200_000).split("\r\n").slice(0, -1).map((line) => stripVTControlCharacters(line));
    expect(lines.length).toBeGreaterThan(1000);
    expect(new Set(lines.map((line) => line.length))).toEqual(new Set([100]));
  });
});

describe("the projects of the harness", () => {
  test("each parent of a commit is older than it, and a third of the commits are merges", () => {
    const all = Array.from({ length: COMMITS }, (_, at) => parentsOf(at));
    expect(all.every((parents, at) => parents.every((parent) => parent > at && parent < COMMITS))).toBe(true);
    expect(all.filter((parents) => parents.length === 2).length).toBeGreaterThan(COMMITS / 3 - 2);
  });
  test("the pages of a list hold each row once and then end", () => {
    const pages = [undefined, "30", "60", "90"].map((after) => pageOf(100, 30, after, (at) => ({ at })));
    expect(pages.flatMap((page) => page.edges.map(({ node }) => node["at"]))).toEqual(Array.from({ length: 100 }, (_, at) => at));
    expect(pages.map((page) => page.pageInfo["hasNextPage"])).toEqual([true, true, true, false]);
  });
  test("the source file is as long as the metric says and short enough that the page shows it", () => {
    expect(sourceText().split("\n")).toHaveLength(LINES);
    expect(sourceText().length).toBeLessThan(TEXT_LIMIT);
  });
});

describe("the log of a build", () => {
  test("its pages hold each line once and end with an empty one", () => {
    const pages = Array.from({ length: LOG_LINES / 500 + 1 }, (_, at) => logPage(at === 0 ? null : at * 500, 500));
    expect(pages.flat().map((line) => line["sequence"])).toEqual(Array.from({ length: LOG_LINES }, (_, at) => at + 1));
    expect(pages.at(-1)).toEqual([]);
  });
});

describe("the use of the agent programs", () => {
  test("each split keeps the sum of the sessions, and 90 days hold the 30 days before today", () => {
    const uses = usesOf("2026-12-23", 90);
    const sum = uses.reduce((all, use) => all + use.sessions, 0);
    for (const by of [["model"], ["device"], ["repository"], ["day", "model"]] as const) expect(split(uses, by).reduce((all, group) => all + group.sessions, 0)).toBe(sum);
    expect(uses.slice(0, usesOf("2026-12-23", 30).length)).toEqual(usesOf("2026-12-23", 30));
    expect(uses.at(-1)?.day).toBe("2026-09-25");
  });
});

describe("the books of the library", () => {
  test("an ISBN has the check digit of its book", () => {
    const sums = [0, 1, 1234, 1999].map((at) => [...isbnOf(at)].reduce((all, digit, place) => all + Number(digit) * (place % 2 === 0 ? 1 : 3), 0) % 10);
    expect(sums).toEqual([0, 0, 0, 0]);
  });
  test("the last 1,000 rows of the export are books of the library, the others are not", () => {
    const rows = exportOf().split("\n").slice(1);
    expect(rows).toHaveLength(EXPORTED);
    const known = new Set(Array.from({ length: BOOKS }, (_, at) => isbnOf(at)));
    expect(rows.map((row) => known.has(/=""(\d{13})""/.exec(row)?.[1] ?? "")).lastIndexOf(false)).toBe(EXPORTED - 1001);
  });
});

describe("the barcode of a photo", () => {
  test("has the printed modules of a known ISBN", () => {
    const left = ["0111011", "0001001", "0100111", "0111101", "0100111", "0101111"];
    const right = ["1011100", "1110010", "1010000", "1100110", "1001110", "1000100"];
    expect(barsOf("9780306406157")).toBe(`101${left.join("")}01010${right.join("")}101`);
  });
});

describe("returnOf", () => {
  test("splits the return at the try that the hub answered, not at one it refused before", () => {
    const seen = { tries: [100, 1100, 3100], ackAt: 3140, shownAt: 3300 };
    expect(returnOf(2000, seen)).toEqual({ shown: 1300, timerWait: 1100, connect: 40, afterAck: 160, tries: 3 });
  });
});
