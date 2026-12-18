// The previous release of the version gates (U9; ROL-034, ROL-037): the newest stable hub tag. Pure.

/** A stable release version, MAJOR.MINOR.PATCH with no zero before a number (BLD-002, R-183). */
export type Version = readonly [number, number, number];

/** A tag of the form `hub-0.8.39`, with the commit it names. `deploy/bin/publish-hub-image` makes it. */
export interface Tag {
  name: string;
  commit: string;
}

export interface Release {
  tag: string;
  version: string;
  commit: string;
}

const PART = "(0|[1-9][0-9]{0,8})";
const RELEASE = new RegExp(`^${PART}\\.${PART}\\.${PART}$`);
const TAG_PREFIX = "hub-";

export function parseVersion(text: string): Version | undefined {
  const match = RELEASE.exec(text);
  if (match === null) return undefined;
  return [Number(match[1]), Number(match[2]), Number(match[3])];
}

export function compareVersions(left: Version, right: Version): number {
  for (const at of [0, 1, 2] as const) {
    if (left[at] !== right[at]) return left[at] - right[at];
  }
  return 0;
}

/**
 * The newest stable release that is not the candidate itself. A tag that does not name a stable
 * version (a nightly, an Android build, an archive) is not a release of the hub.
 */
export function previousRelease(tags: readonly Tag[], candidateCommit: string): Release | undefined {
  let best: { release: Release; version: Version } | undefined;
  for (const tag of tags) {
    if (!tag.name.startsWith(TAG_PREFIX) || tag.commit === candidateCommit) continue;
    const text = tag.name.slice(TAG_PREFIX.length);
    const version = parseVersion(text);
    if (version === undefined) continue;
    if (best === undefined || compareVersions(version, best.version) > 0) {
      best = { release: { tag: tag.name, version: text, commit: tag.commit }, version };
    }
  }
  return best?.release;
}

/**
 * The version that the candidate programs are built with: the next patch of the previous release.
 * It is a label of the gate only, so that the hub shows which daemon pushed (ROL-029, ROL-051).
 */
export function candidateVersion(previous: string): string {
  const version = parseVersion(previous);
  if (version === undefined) throw new Error(`not a release version: ${previous}`);
  return `${version[0]}.${version[1]}.${version[2] + 1}`;
}
