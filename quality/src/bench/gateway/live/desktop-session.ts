// One live VNC session in the release gateway: the harness is the hub's side and the device, on loopback. As RFC 6143 Section 7.5.3 asks,
// the device sends what has changed only after a request, all of it in one update.
import { BenchError } from "../../hub/runs.ts";
import { update, wholeScreen } from "../desktop.ts";
import { joinSession, type Frame, type HubSide } from "../hub-side.ts";
import { gatewayBinary, startGateway } from "../program.ts";
import { ACCOUNT, startDevice, type OnMessage, type Served } from "../vnc-device.ts";

export const SCREEN = { width: 1920, height: 1080 };
const LONGEST_WAIT_MS = 10_000;
/** The first picture is complete, and the gateway has asked for the next update, when no frame came for this long. */
const QUIET_MS = 300;

export interface DesktopSession {
  hub: HubSide;
  /** Changes the desktop. The promise gives the time when the last byte of the update left the device. */
  change: (...rectangles: Buffer[]) => Promise<number>;
  /** Called with each frame of the gateway, instead of the call before. */
  onFrame: (listener: (frame: Frame) => void) => void;
  /** Called with each `key` (4) and pointer (5) message that reaches the device. */
  onInput: (listener: (at: number) => void) => void;
  /** Called when the gateway asks for the next change and the device has none. */
  onAsked: (listener: () => void) => void;
  /** Waits for `answer`, and fails when the session ends first or gives none in 10 s. */
  within: <T>(answer: Promise<T>) => Promise<T>;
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

/** Opens a desktop in the gateway of `tree`, waits for its first picture and gives the session to `use`. */
export async function withDesktop(tree: string, use: (session: DesktopSession) => Promise<void>): Promise<void> {
  let onFrame: (frame: Frame) => void = () => undefined;
  let onInput: (at: number) => void = () => undefined;
  const onMessage: OnMessage = (type, body) => {
    if (type === 3 && body[0] === 1) changes.request();
    if (type === 4 || type === 5) onInput(performance.now());
  };
  const device = await startDevice({ method: "password" }, SCREEN, wholeScreen(SCREEN), onMessage);
  const changes = new Changes(() => {
    const served = device.sessions.at(-1);
    if (served === undefined) throw new BenchError("the gateway did not reach the device");
    return served;
  });
  const gateway = await startGateway(gatewayBinary(tree));
  let hub: HubSide | undefined;
  try {
    const ended = Promise.withResolvers<never>();
    ended.promise.catch(() => undefined);
    const values = { hostname: "127.0.0.1", port: device.port, password: ACCOUNT.password };
    hub = joinSession({ port: gateway.port, protocol: "vnc", values, view: SCREEN }, { onFrame: (frame) => onFrame(frame), onEnd: ended.reject });
    const within = async <T>(answer: Promise<T>): Promise<T> => {
      let timer: ReturnType<typeof setTimeout> | undefined;
      const late = new Promise<never>((_, reject) => (timer = setTimeout(() => reject(new BenchError(`no answer in ${LONGEST_WAIT_MS} ms`)), LONGEST_WAIT_MS)));
      return Promise.race([answer, ended.promise, late]).finally(() => clearTimeout(timer));
    };
    await within(new Promise<void>((still) => {
      let quiet: ReturnType<typeof setTimeout> | undefined;
      onFrame = () => {
        clearTimeout(quiet);
        quiet = setTimeout(still, QUIET_MS);
      };
    }));
    await use({
      hub,
      change: (...rectangles) => changes.add(rectangles),
      onFrame: (listener) => (onFrame = listener),
      onInput: (listener) => (onInput = listener),
      onAsked: (listener) => (changes.onAsked = listener),
      within,
    });
  } finally {
    hub?.close();
    device.stop();
    await gateway.stop();
  }
}
