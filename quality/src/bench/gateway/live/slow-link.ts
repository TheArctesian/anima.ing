// W11: see the newest picture over a slow link between the hub and the gateway, or between the gateway and the device. Letters are typed
// alone, and while a video of 640 by 360 plays. The times are from the hub's `key` to the `sync` of the letter's frame, less the round trip that the
// harness measures on the link alone.
import type { Command } from "../../command.ts";
import { numberOf, valueOf } from "../../arguments.ts";
import { sleep } from "../../processes.ts";
import { areasOf } from "../picture.ts";
import { withDesktop, type DesktopSession, type Place } from "./desktop-session.ts";
import { CAPPED, ROUND_TRIP_240_MS, roundTripOf, type Profile } from "./link.ts";
import { reportSteps, unevenGap } from "./steps.ts";
import { typeOne } from "./input/typing.ts";
import { play, videoOf } from "./video.ts";

const VIDEO = { x: 640, y: 640, width: 640, height: 360 };
const RATE_MS = 3000;

const CASES: Record<string, { at: keyof NonNullable<Place["links"]>; profile: Profile }> = {
  slow_hub_240ms: { at: "hub", profile: ROUND_TRIP_240_MS },
  slow_hub_4mbit: { at: "hub", profile: CAPPED },
  slow_device_240ms: { at: "device", profile: ROUND_TRIP_240_MS },
};

/** The frames each second of a video that plays. */
async function rateOf({ onFrame }: DesktopSession): Promise<number> {
  let frames = 0;
  onFrame(({ instructions }) => {
    if (areasOf(instructions).length > 0) frames++;
  });
  await sleep(RATE_MS);
  return frames * 1000 / RATE_MS;
}

export const slowLink: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const keys = numberOf(args, "--keys", 15);
  const video = videoOf(VIDEO);
  const [busy, alone]: Record<string, number[]>[] = [{}, {}];
  const [rates, roundTrips]: Record<string, string>[] = [{}, {}];
  for (const [name, { at, profile }] of Object.entries(CASES)) {
    const roundTrip = await roundTripOf(profile);
    const type = async (session: DesktopSession, from: number): Promise<number[]> => {
      const times: number[] = [];
      for (let key = from; key < from + keys; key++) {
        times.push(await typeOne(session, key) - roundTrip);
        await sleep(unevenGap(key, 20, 90));
      }
      return times;
    };
    await withDesktop(tree, async (session) => {
      const first = await type(session, 0);
      play(session, video);
      await sleep(1000);
      Object.assign(busy, { [`${name}_during_video`]: await type(session, keys) });
      Object.assign(alone, { [name]: first });
      Object.assign(rates, { [`${name}_video_rate`]: `${(await rateOf(session)).toFixed(2)} fps` });
    }, { links: { [at]: profile } });
    Object.assign(roundTrips, { [`${name}_round_trip`]: `${roundTrip.toFixed(3)} ms` });
  }
  reportSteps({
    tree,
    metric: "w11-slow-link",
    clock: { start: "just before the hub's side writes `key`", stop: "the `sync` of the first frame that draws the letter is read; the link's round trip is taken off" },
    times: { ...busy, ...alone },
    counts: { keys, video_update_bytes: video[0]?.length ?? 0 },
    others: { ...rates, ...roundTrips },
  });
  return 0;
};
