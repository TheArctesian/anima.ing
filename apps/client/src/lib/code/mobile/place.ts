/**
 * Where a thread runs, in the words of a row (R-NEW-botruns): the name of its node, "Connected computer" for a node
 * whose name the phone does not know yet, or "On the hub" for a run of a bot on the runner of the hub.
 */
export const ON_HUB = 'On the hub';

export function threadPlace(
  thread: { readonly deviceId?: string | null; readonly onHub: boolean },
  machines: ReadonlyMap<string, string>,
): string {
  if (thread.onHub || thread.deviceId == null) return ON_HUB;
  return machines.get(thread.deviceId) ?? 'Connected computer';
}
