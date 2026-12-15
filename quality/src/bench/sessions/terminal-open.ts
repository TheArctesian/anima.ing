// One "open session": the SessionStart mutation, then the terminal WebSocket with its single-use ticket, to the first terminal byte.
import { graphql, type HubSession } from "../hub/session.ts";
import { answerBody } from "./device-setup.ts";
import { READY } from "./sshd.ts";

export interface Opening {
  /** From just before `SessionStart` to the first message that holds the stand-in's first output. */
  totalMs: number;
  mutationMs: number;
  /** From the answer of the mutation to the WebSocket `open` event (the hub's upgrade). */
  upgradeMs: number;
  /** From the `open` event to the first output. */
  firstByteMs: number;
  /** How the first messages came, for example `text`, `binary`: the harness cannot know the hub's frame types in advance. */
  firstKinds: string[];
}

export class OpeningFailed extends Error {
  constructor(detail: string) {
    super(`bench: open session: ${detail}`);
    this.name = "OpeningFailed";
  }
}

const START = `mutation($input: StartSessionInput!) { startSession(input: $input) { sessionId token tunnelPath } }`;

function textOf(data: unknown): string {
  if (typeof data === "string") return data;
  return Buffer.from(data as ArrayBuffer).toString("utf8");
}

function waitForOutput(url: string, started: number): Promise<{ openedAt: number; firstAt: number; kinds: string[] }> {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(url, ["anima-terminal"]);
    socket.binaryType = "arraybuffer";
    const kinds: string[] = [];
    const shown: string[] = [];
    let openedAt = 0;
    const timer = setTimeout(() => { socket.close(); reject(new OpeningFailed(`no output in 20 s; messages: ${shown.join(" | ")}`)); }, 20_000);
    // the hub waits for the size as the first message of the client (K4 Section 8.4) before it asks the device for a shell
    socket.onopen = () => {
      openedAt = performance.now();
      socket.send(JSON.stringify({ type: "resize", cols: 120, rows: 30 }));
    };
    socket.onerror = () => { clearTimeout(timer); reject(new OpeningFailed(`the WebSocket failed after ${(performance.now() - started).toFixed(0)} ms`)); };
    socket.onmessage = (event: MessageEvent) => {
      kinds.push(typeof event.data === "string" ? "text" : "binary");
      shown.push(`${kinds.at(-1) ?? ""}: ${textOf(event.data).slice(0, 160)}`);
      if (!textOf(event.data).includes(READY)) return;
      clearTimeout(timer);
      const firstAt = performance.now();
      socket.close();
      resolve({ openedAt: openedAt === 0 ? firstAt : openedAt, firstAt, kinds });
    };
  });
}

export async function openSession(hub: HubSession, deviceId: string): Promise<Opening> {
  const started = performance.now();
  const answer = await graphql(hub, START, { input: { deviceId, protocol: "SSH", display: { widthPx: 1280, heightPx: 800 } } });
  const mutatedAt = performance.now();
  const { startSession } = answerBody<{ startSession: { sessionId: string; token: string; tunnelPath: string } }>("startSession", answer);
  const ws = `${hub.origin.replace("http", "ws")}${startSession.tunnelPath}?token=${startSession.token}`;
  const output = await waitForOutput(ws, started);
  await graphql(hub, "mutation($id: ID!) { endSession(id: $id) { id } }", { id: startSession.sessionId });
  return {
    totalMs: output.firstAt - started,
    mutationMs: mutatedAt - started,
    upgradeMs: output.openedAt - mutatedAt,
    firstByteMs: output.firstAt - output.openedAt,
    firstKinds: output.kinds.slice(0, 3),
  };
}
