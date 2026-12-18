import type { DeviceDetail } from '$lib/devices/api';

/** What the card About reads to tell the daemon's build and how its program is replaced (R-897, ROL-051). */
export type DaemonDevice = Pick<DeviceDetail, 'metricsSource' | 'daemonBuild'>;

interface Fact {
  readonly label: string;
  readonly text: string;
}

/** The words of K8 Section 8.4 for each way a program is replaced; a daemon older than R-897 has no update function (ROL-044). */
const UPDATES: Readonly<Record<NonNullable<DeviceDetail['daemonBuild']>['updater'], string>> = {
  UNIT: 'Can update itself',
  NONE: 'Needs a manual installation',
  ANIMA_OS: 'Updated with Anima OS',
};

/** The digits of a commit that the card shows; the whole commit is in `anima device get`. */
const SHORT_COMMIT = 7;

/** The build and the updates of a device's daemon, or nothing for a device with no daemon. */
export function daemonFacts(device: DaemonDevice): readonly Fact[] {
  if (device.metricsSource !== 'DAEMON') return [];
  const build = device.daemonBuild;
  const updates = { label: 'Updates', text: UPDATES[build?.updater ?? 'NONE'] };
  if (build == null) return [updates];
  const commit = build.commit == null ? 'commit not known' : `commit ${build.commit.slice(0, SHORT_COMMIT)}`;
  return [{ label: 'Build', text: `${build.architecture} · ${commit}` }, updates];
}

/** The version as the daemon's last batch gave it: a build with no release version says that its version is unknown, never 0.1.0. */
export function daemonVersionText(device: Pick<DeviceDetail, 'daemonVersion' | 'daemonBuild'>): string {
  if (device.daemonVersion != null) return device.daemonVersion;
  return device.daemonBuild?.versionKnown === false ? 'Version unknown, not a release build' : 'Version not known';
}
