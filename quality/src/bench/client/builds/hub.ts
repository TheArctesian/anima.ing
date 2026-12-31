// The releases of the hub and the log of a build: generated, the same at each run (pure).
import type { Answers } from "../detail/answers.ts";

type Row = Record<string, unknown>;

/** `RELEASES_SHOWN` of the client (`lib/builds/view/api.ts`). */
export const RELEASES = 50;
export const LOG_LINES = 20_000;
const TARGETS = ["LINUX_X86_64", "DARWIN_UNIVERSAL", "WINDOWS_X86_64"];
const CRATES = ["serde", "tokio", "sqlx", "async-graphql", "tauri", "hyper"];

const ago = (hours: number): string => new Date(Date.now() - hours * 3_600_000).toISOString();
export const versionOf = (at: number): string => `1.${RELEASES - at}.0`;

const jobOf = (release: number, target: string, at: number): Row => ({
  id: `job-${release}-${at}`, releaseId: `release-${release}`, target, state: "PUBLISHED", failureReason: null, attempts: 1, builderName: `builder-${at}`, stateChangedAt: ago(release * 20 + 1),
  queuedAt: ago(release * 20 + 2), claimedAt: ago(release * 20 + 2), buildingAt: ago(release * 20 + 2), uploadingAt: ago(release * 20 + 1), publishedAt: ago(release * 20 + 1), failedAt: null, cancelledAt: null,
});

const releaseOf = (at: number): Row => ({
  id: `release-${at}`, version: versionOf(at), commit: (at + 1).toString(16).padStart(8, "0").repeat(5), createdAt: ago(at * 20 + 2), createdBy: "ann", jobs: TARGETS.map((target, each) => jobOf(at, target, each)),
});

/** What cargo and the tests write; one line in 200 is an error of a test that must fail. */
export function lineOf(sequence: number): Row {
  const crate = CRATES[sequence % CRATES.length] ?? "";
  const text = sequence % 200 === 0 ? `error[E0308]: mismatched types in ${crate}-${sequence}`
    : sequence % 3 === 0 ? `test ${crate}::store::tests::reads_the_rows_of_one_device_${sequence} ... ok`
    : `   Compiling ${crate}-part-${sequence} v0.${sequence % 40}.1 (/Users/builder/work/anima/crates/${crate}-part-${sequence})`;
  return { sequence, text };
}

/** The lines after `after`, oldest first, as the hub pages them. */
export function logPage(after: unknown, first: number): Row[] {
  const start = typeof after === "number" ? after : 0;
  return Array.from({ length: Math.min(first, LOG_LINES - start) }, (_, at) => lineOf(start + at + 1));
}

export function buildAnswers(): Answers {
  return {
    ReleasePublishing: () => ({ releasePublishing: true }),
    Releases: () => ({ releases: { edges: Array.from({ length: RELEASES }, (_, at) => ({ node: releaseOf(at) })) } }),
    NextReleaseVersion: () => ({ nextReleaseVersion: "1.51.0" }),
    Builders: () => ({ builders: TARGETS.map((_, at) => ({ id: `builder-${at}`, name: `builder-${at}`, platform: { os: "LINUX", arch: "X86_64" }, online: true })) }),
    BuildJobLog: ({ after, first }) => ({ buildJobLog: logPage(after, Number(first)) }),
  };
}
