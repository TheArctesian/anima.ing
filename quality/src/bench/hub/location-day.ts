// One day of positions of the operator's phone, recorded through the hub, because only the hub can seal them with its own key.
const SAMPLES = 1000;
/** The most that the hub takes in one call (`locations.rs`, `MAX_BATCH`). */
const BATCH = 500;
/** The key of the newest sample: a read that holds it has the whole day. */
export const LAST_SAMPLE = `bench-fix-${SAMPLES - 1}`;

/** 1,000 samples from 23 hours and 53 minutes before `nowMs` on, 86 seconds apart (pure). */
export function daySamples(nowMs: number): Record<string, unknown>[] {
  return Array.from({ length: SAMPLES }, (_, i) => ({
    key: `bench-fix-${i}`, observedAt: new Date(nowMs - (SAMPLES - i) * 86_000).toISOString(),
    latitude: 52 + i / 10_000, longitude: 4 + i / 10_000, accuracyM: 12.5, altitudeM: 3, speedMps: 1.4,
  }));
}
export async function recordDay(send: (query: string, variables: unknown) => Promise<void>): Promise<void> {
  const samples = daySamples(Date.now());
  for (let from = 0; from < SAMPLES; from += BATCH) {
    await send("mutation($samples:[LocationSampleInput!]!){recordLocationSamples(samples:$samples)}", { samples: samples.slice(from, from + BATCH) });
  }
}
