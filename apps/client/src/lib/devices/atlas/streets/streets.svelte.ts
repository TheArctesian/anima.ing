/** The choice "Worldwide streets and 3D buildings" of one hub, kept on this device. The map and Settings share it. */
export class WorldwideStreets {
  on = $state(false);
  readonly #key: string;

  constructor(hubOrigin: string) {
    this.#key = `anima.device-placements.${hubOrigin}.online`;
    try { this.on = localStorage.getItem(this.#key) === 'true'; } catch { /* Off. */ }
  }

  set(on: boolean): void {
    this.on = on;
    try { localStorage.setItem(this.#key, String(on)); } catch { /* Session only. */ }
    // The kept tiles go also when no map is open to drop them.
    if (!on) void import('../map/vector').then(({ clearDetail }) => { clearDetail(); }).catch(() => undefined);
  }

  /** The map could not draw them: off until the next load, and the choice stays. */
  fail(): void {
    this.on = false;
  }
}

const known: Record<string, WorldwideStreets> = {};

export function worldwideStreets(hubOrigin: string): WorldwideStreets {
  return (known[hubOrigin] ??= new WorldwideStreets(hubOrigin));
}

export function streetsDisclosure(desktop: boolean): string {
  return `OpenFreeMap receives ${desktop ? 'your IP' : 'the hub’s IP'} and the areas viewed. Recent tiles stay on this device until evicted or switched off.`;
}
