// The files tunnel as the client uses it (K4 Section 9): list a folder, download a file, upload a file with the client's own pump.
import { join } from "node:path";
import { BenchError } from "../hub/runs.ts";
import { graphql, type HubSession } from "../hub/session.ts";
import { answerBody } from "./device-setup.ts";

const LIMIT_MS = 120_000;
/** The hub ends a tunnel whose client is silent for 15 seconds (K4 Section 8.5). */
const PING_MS = 5000;

export interface Entry {
  name: string;
  kind: string;
  size: number | null;
}
interface Said {
  type: string;
  reason?: string;
  size?: number;
  entries?: Entry[];
}
interface Port {
  send: (frame: ArrayBuffer) => boolean;
  buffered: () => number;
  wait: (ms: number) => Promise<void>;
}
type Pump = (source: Blob, port: Port, progress: () => void, unreadable: () => void) => unknown;

/** The upload of the measured tree's client, so that its frames and its waits are in the time. */
async function clientPump(tree: string): Promise<Pump> {
  const module = (await import(join(tree, "apps/client/src/lib/sessions/files/link/upload.ts"))) as { pumpUpload: Pump };
  return module.pumpUpload;
}

export class FilesLink {
  private readonly frames: Uint8Array[] = [];
  private heard: (said: Said) => void = () => undefined;
  private failed: (error: Error) => void = () => undefined;
  private constructor(private readonly socket: WebSocket, private readonly pump: Pump) {
    socket.binaryType = "arraybuffer";
    const ping = setInterval(() => socket.send('{"type":"ping"}'), PING_MS);
    socket.onclose = (event) => {
      clearInterval(ping);
      this.failed(new BenchError(`the files tunnel closed with ${event.code}`));
    };
    socket.onmessage = (event: MessageEvent) => {
      if (typeof event.data !== "string") {
        this.frames.push(new Uint8Array(event.data as ArrayBuffer));
        return;
      }
      const said = JSON.parse(event.data) as Said;
      if (said.type !== "ping") this.heard(said);
    };
  }
  static async open(hub: HubSession, sessionId: string, tree: string): Promise<FilesLink> {
    const answer = await graphql(hub, "mutation($id: ID!) { openFiles(sessionId: $id) { token tunnelPath } }", { id: sessionId });
    const { openFiles } = answerBody<{ openFiles: { token: string; tunnelPath: string } }>("openFiles", answer);
    const pump = await clientPump(tree);
    const socket = new WebSocket(`${hub.origin.replace("http", "ws")}${openFiles.tunnelPath}?token=${openFiles.token}`, ["anima-files"]);
    await new Promise<void>((resolve, reject) => {
      socket.onopen = () => resolve();
      socket.onerror = () => reject(new BenchError("the files tunnel did not open"));
    });
    return new FilesLink(socket, pump);
  }
  /** The next message of the type `wanted`; a refusal, a closed tunnel or a long silence is a failure. */
  private next(wanted: string): Promise<Said> {
    return new Promise((resolve, reject) => {
      const limit = setTimeout(() => reject(new BenchError(`no \`${wanted}\` from the files tunnel in ${LIMIT_MS} ms`)), LIMIT_MS);
      this.failed = (error) => { clearTimeout(limit); reject(error); };
      this.heard = (said) => {
        if (said.type !== wanted && said.type !== "refused") return;
        clearTimeout(limit);
        if (said.type === wanted) resolve(said);
        else reject(new BenchError(`the files tunnel refused: ${said.reason ?? ""}`));
      };
    });
  }
  private ask(message: Record<string, string | number>): void {
    this.socket.send(JSON.stringify(message));
  }
  async list(path: string): Promise<Entry[]> {
    const listed = this.next("entries");
    this.ask({ type: "list", path });
    return (await listed).entries ?? [];
  }
  async download(path: string): Promise<Uint8Array[]> {
    this.frames.length = 0;
    const done = this.next("done");
    this.ask({ type: "download", path });
    await done;
    return this.frames.splice(0);
  }
  async upload(path: string, file: Blob): Promise<void> {
    const done = this.next("done");
    this.ask({ type: "upload", path, size: file.size });
    this.pump(file, {
      send: (frame) => { this.socket.send(frame); return true; },
      buffered: () => this.socket.bufferedAmount,
      wait: (ms) => Bun.sleep(ms),
    }, () => undefined, () => this.failed(new BenchError("the file to upload cannot be read")));
    await done;
  }
  close(): void {
    this.socket.close();
  }
}
