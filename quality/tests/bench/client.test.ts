import { describe, expect, test } from "bun:test";
import { delaysOf } from "../../src/bench/client/delay.ts";
import { frameCounts } from "../../src/bench/client/frames.ts";
import { countsOf, operationOf } from "../../src/bench/client/traffic.ts";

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

describe("delaysOf", () => {
  test("measures from the send, the DOM change and the acknowledgement", () => {
    expect(delaysOf({ sentAt: 1000, ackAt: 1008 }, { domAt: 1012, frameAt: 1020 })).toEqual({ frame: 20, dom: 12, afterAck: 12 });
  });
});
