// One live VNC session in the release gateway: the harness is the hub's side and the device, on loopback. As RFC 6143 Section 7.5.3 asks,
// the device sends what has changed only after a request, all of it in one update.
import { BenchError } from "../../hub/runs.ts";
import { update, wholeScreen, type Size } from "../desktop.ts";
import { gatewayBinary, startGateway } from "../program.ts";
import { ACCOUNT, startDevice, type OnMessage, type Served } from "../vnc-device.ts";
import { withSession, type JoinedSession } from "./joined.ts";
import { startLink, type Profile } from "./link.ts";

export const SCREEN = { width: 1920, height: 1080 };

type OnInput = (at: number, presses: boolean) => void;

export interface DesktopSession extends JoinedSession {
  /** Changes the desktop. The promise gives the time when the last byte of the update left the device. */
  change: (...rectangles: Buffer[]) => Promise<number>;
  /** Called with each `key` (4) and pointer (5) message that reaches the device, and whether it presses a key. */
  onInput: (listener: OnInput) => void;
  /** Copies `text` (Latin-1) on the device: a `ServerCutText`. */
  copy: (text: Buffer) => void;
  /** Called with each text that the gateway has put on the device's clipboard. */
  onPasted: (listener: (text: Buffer, at: number) => void) => void;
  /** Called when the gateway asks for the next change and the device has none. */
  onAsked: (listener: () => void) => void;
  /** The gateway's process of this session. */
  workers: () => number[];
}

export interface Place {
  /** The device's screen. */
  size?: Size;
  /** The client's view; the device's screen when it is not given. */
  view?: Size;
  /** A slow link on the hub's side of the gateway, or on the device's. */
  links?: { hub?: Profile; device?: Profile };
}

/** The changes that wait for a request of the gateway. */
class Changes {
  private waiting: { rectangles: Buffer[]; sent: (at: number) => void }[] = [];
  private asked = false;
  onAsked: () => void = () => undefined;

  constructor(private readonly device: () => Served) {}

  add(rectangles: Buffer[]): Promise<number> {
    return new Promise((sent) => {
      this.waiting.push({ rectangles, sent });
      if (this.asked) this.send();
    });
  }

  request(): void {
    this.asked = true;
    if (this.waiting.length > 0) this.send();
    else this.onAsked();
  }

  private send(): void {
    const changes = this.waiting;
    this.waiting = [];
    this.asked = false;
    this.device().write(update(changes.flatMap(({ rectangles }) => rectangles)), () => {
      const at = performance.now();
      for (const { sent } of changes) sent(at);
    });
  }
}

/** A `ServerCutText` (RFC 6143 Section 7.6.4). */
function cutText(text: Buffer): Buffer {
  const head = Buffer.from([3, 0, 0, 0, 0, 0, 0, 0]);
  head.writeUInt32BE(text.length, 4);
  return Buffer.concat([head, text]);
}

/** Opens a desktop in the gateway of `tree`, waits for its first picture and gives the session to `use`. */
export async function withDesktop(tree: string, use: (session: DesktopSession) => Promise<void>, { size = SCREEN, view = size, links = {} }: Place = {}): Promise<void> {
  let onInput: OnInput = () => undefined;
  let onPasted: (text: Buffer, at: number) => void = () => undefined;
  const onMessage: OnMessage = (type, body, _, text) => {
    if (type === 3 && body[0] === 1) changes.request();
    if (type === 4 || type === 5) onInput(performance.now(), type === 4 && body[0] === 1);
    if (type === 6) onPasted(text, performance.now());
  };
  const device = await startDevice({ method: "password" }, size, wholeScreen(size), onMessage);
  const served = (): Served => {
    const session = device.sessions.at(-1);
    if (session === undefined) throw new BenchError("the gateway did not reach the device");
    return session;
  };
  const changes = new Changes(served);
  const gateway = await startGateway(gatewayBinary(tree));
  const toDevice = await startLink(device.port, links.device);
  const toGateway = await startLink(gateway.port, links.hub);
  try {
    const values = { hostname: "127.0.0.1", port: toDevice.port, password: ACCOUNT.password };
    await withSession({ port: toGateway.port, protocol: "vnc", values, view }, (session) => use({
      ...session,
      change: (...rectangles) => changes.add(rectangles),
      onInput: (listener) => (onInput = listener),
      copy: (text) => served().write(cutText(text)),
      onPasted: (listener) => (onPasted = listener),
      onAsked: (listener) => (changes.onAsked = listener),
      workers: gateway.workers,
    }));
  } finally {
    toGateway.stop();
    toDevice.stop();
    device.stop();
    await gateway.stop();
  }
}
