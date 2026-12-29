import { LEVELS, type Health, type Level, type Needs, type Part, type Parts } from './home';
import { valueOf } from './part';

/** `ok` needs each of these read now. */
const REQUIRED = ['readings', 'apps', 'drives', 'updates'] as const;

/** The level is worked out from the parts, never sent: `ok` only when nothing is wrong and each required part is known. */
export function health(parts: Parts, needs: Part<Needs>, now: number): Part<Health> {
  const lowering = valueOf(needs)?.items.filter((need) => need.severity !== 'info') ?? [];
  const reasons = lowering.map((need) => need.id);
  const worst: Level = lowering.some((need) => need.severity === 'problem') ? 'problem' : lowering.length > 0 ? 'attention' : 'ok';
  const missing = REQUIRED.filter((name) => parts[name].state !== 'known');
  const unsure = missing.length > 0 || valueOf(needs) === null || (valueOf(parts.apps)?.unknown ?? 0) > 0;
  const level = unsure ? worse(worst, 'unknown') : worst;
  return { state: 'known', at: now, value: { level, reasons, notChecked: [...missing, ...uncovered(parts)] } };
}

export function worse(a: Level, b: Level): Level {
  return LEVELS.indexOf(a) > LEVELS.indexOf(b) ? a : b;
}

function uncovered(parts: Parts): readonly string[] {
  const drives = valueOf(parts.drives);
  const apps = valueOf(parts.apps);
  const gaps: readonly (readonly [string, boolean])[] = [
    ['app-state', apps !== null && apps.unknown > 0],
    ['drive-health', drives !== null && (drives.disks.length === 0 || drives.disks.some((disk) => disk.health === 'unknown'))],
    ['data-volumes', drives !== null && (drives.volumes === null || drives.volumes.some((volume) => volume.state === 'unknown'))],
    ['backups', true],
  ];
  return gaps.flatMap(([name, open]) => (open ? [name] : []));
}
