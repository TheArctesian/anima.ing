// One live session of the gateway, of any protocol, from its first whole picture on.
import { BenchError } from "../../hub/runs.ts";
import { joinSession, type Asked, type Frame, type HubSide } from "../hub-side.ts";
import { areasOf, drawn, pictureSize } from "../picture.ts";

const LONGEST_WAIT_MS = 10_000;
/** The first picture is complete, and the gateway has asked for the next update, when no frame came for this long. */
const QUIET_MS = 300;
/** Longer than the gateway's least time between two frames: a change is complete when no frame came for this long. */
const SETTLED_MS = 150;

export interface JoinedSession {
  hub: HubSide;
  /** Called with each frame of the gateway, instead of the call before. */
  onFrame: (listener: (frame: Frame) => void) => void;
  /** Called with each instruction between the frames as it comes, instead of the call before. */
  onInstruction: (listener: (instruction: string[], at: number) => void) => void;
  /** Waits for `answer`, and fails when the session ends first or gives none in 10 s. */
  within: <T>(answer: Promise<T>) => Promise<T>;
}

/** Joins a session, waits for its first whole picture and gives it to `use`. */
export async function withSession(asked: Asked, use: (session: JoinedSession) => Promise<void>): Promise<void> {
  let onFrame: (frame: Frame) => void = () => undefined;
  let onInstruction: (instruction: string[], at: number) => void = () => undefined;
  const ended = Promise.withResolvers<never>();
  ended.promise.catch(() => undefined);
  const hub = joinSession(asked, {
    onFrame: (frame) => onFrame(frame),
    onInstruction: (instruction, at) => onInstruction(instruction, at),
    onEnd: ended.reject,
  });
  const within = async <T>(answer: Promise<T>): Promise<T> => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const late = new Promise<never>((_, reject) => (timer = setTimeout(() => reject(new BenchError(`no answer in ${LONGEST_WAIT_MS} ms`)), LONGEST_WAIT_MS)));
    return Promise.race([answer, ended.promise, late]).finally(() => clearTimeout(timer));
  };
  try {
    await within(new Promise<void>((still) => {
      let quiet: ReturnType<typeof setTimeout> | undefined;
      const frames: string[][][] = [];
      onFrame = ({ instructions }) => {
        frames.push(instructions);
        clearTimeout(quiet);
        if (drawn(frames, pictureSize(frames)).covered === 1) quiet = setTimeout(still, QUIET_MS);
      };
    }));
    await use({ hub, onFrame: (listener) => (onFrame = listener), onInstruction: (listener) => (onInstruction = listener), within });
  } finally {
    hub.close();
  }
}

/** Does `act` and gives each frame that draws something, until the picture is still. */
export async function framesAfter({ onFrame, within }: JoinedSession, act: () => void): Promise<Frame[]> {
  const frames: Frame[] = [];
  const still = new Promise<void>((resolve) => {
    let quiet: ReturnType<typeof setTimeout> | undefined;
    onFrame((frame) => {
      if (areasOf(frame.instructions).length === 0) return;
      frames.push(frame);
      clearTimeout(quiet);
      quiet = setTimeout(resolve, SETTLED_MS);
    });
  });
  act();
  await within(still);
  return frames;
}
