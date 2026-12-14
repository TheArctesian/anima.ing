// Older runners omit the list and only support a single active recipe.
interface State { active: string; running?: readonly string[] | null; paused: boolean }

export function runningApps(status?: State) {
  return status?.running ?? (status?.active ? [status.active] : []);
}

export function canStart(status?: State) {
  return !!status && !status.paused && (status.running != null || !status.active);
}
